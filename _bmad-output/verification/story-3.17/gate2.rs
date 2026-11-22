//! Temporary gate for story 3.17 criterion 1: filled views and a DuckDB-parser checker.
//! Build with `--features duckdb/json`. One step per process, chosen by GATE_STEP, so each has its own peak.
//! Writes only to disposable libraries and to a copy under GATE_COPY.
mod common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, mappings::SignalInput, query};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}"))
}

fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn check(label: &str, passed: bool, detail: &str) {
    println!("GATE {} {label}: {detail}", if passed { "ok  " } else { "FAIL" });
}

fn text(conn: &duckdb::Connection, sql: &str) -> Result<String, String> {
    conn.query_row(sql, [], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string().replace('\n', " | "))
}

fn equals(conn: &duckdb::Connection, label: &str, sql: &str, expected: &str) {
    match text(conn, sql) {
        Ok(got) => check(label, got == expected, &format!("{got} (expected {expected})")),
        Err(error) => check(label, false, &format!("{error} :: {sql}")),
    }
}

fn strings(conn: &duckdb::Connection, sql: &str) -> Vec<String> {
    conn.prepare(sql)
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn connect() -> duckdb::Connection {
    let config = duckdb::Config::default().allow_unsigned_extensions().unwrap();
    let conn = duckdb::Connection::open_in_memory_with_flags(config).unwrap();
    conn.execute_batch(
        "SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=4; SET memory_limit='1GB'",
    )
    .unwrap();
    for name in ["sqlite_scanner", "ducklake"] {
        let path = format!(
            "{}/runtime/windows_amd64/{name}.duckdb_extension",
            env!("CARGO_MANIFEST_DIR").replace('\\', "/")
        );
        conn.execute_batch(&format!("LOAD {}", literal(&path))).unwrap();
    }
    conn
}

fn attach(conn: &duckdb::Connection, root: &Path, alias: &str, readonly: bool) {
    conn.execute_batch(&format!(
        "ATTACH {} AS {alias} (DATA_PATH {}, AUTOMATIC_MIGRATION false{})",
        literal(&format!("ducklake:sqlite:{}", slashes(&root.join("catalog.sqlite")))),
        literal(&slashes(&root.join("data"))),
        if readonly { ", READ_ONLY" } else { "" }
    ))
    .unwrap();
}

/// A query connection configured like the application's snapshot connection.
fn locked(root: &Path) -> duckdb::Connection {
    let conn = connect();
    let spill = slashes(&root.join("gate-spill"));
    conn.execute_batch(&format!(
        "SET temp_directory={}; SET max_temp_directory_size='1GB'",
        literal(&spill)
    ))
    .unwrap();
    attach(&conn, root, "lake", true);
    conn.execute_batch(&format!(
        "USE lake;
         SET search_path='lake.main,lake.observations,lake.signals,lake.raw,lake.analytical';
         SET allowed_directories=[{}]; SET enable_external_access=false; SET lock_configuration=true",
        literal(&slashes(&root.join("data")))
    ))
    .unwrap();
    conn
}

// ---- publisher prototype

struct Published {
    columns: usize,
    epochs: String,
    signals: String,
}

fn payload(declared: &str) -> &'static str {
    match declared {
        "boolean" => "value_boolean",
        "int64" => "value_bigint",
        "float" => "value_float",
        "double" => "value_double",
        "string" | "json" => "value_varchar",
        "boolean[]" => "value_boolean_list",
        "int64[]" => "value_bigint_list",
        "float[]" => "value_float_list",
        "double[]" => "value_double_list",
        "string[]" => "value_varchar_list",
        _ => "value_blob",
    }
}

/// Publishes both views in one transaction from the real catalog: names, mappings, segments and alignment.
fn publish(conn: &duckdb::Connection, robot: &str, width: usize, suffix: &str, rollback: bool) -> Published {
    let key = text(
        conn,
        &format!("SELECT stable_key FROM catalog.name_bindings WHERE kind='robot' AND entity_id={}", literal(robot)),
    )
    .unwrap();
    // (published name, declared type, typed columns it reads)
    let mut columns: Vec<(String, String, Vec<String>)> = conn
        .prepare(&format!(
            "SELECT b.preferred, f.declared_type, f.column_name FROM catalog.raw_columns o
             JOIN catalog.fields f ON f.id=o.field_id AND f.robot_id=o.robot_id
             JOIN catalog.name_bindings b ON b.kind='field' AND b.entity_id=f.id
             WHERE o.robot_id={}
             ORDER BY f.name NOT IN ('/SystemStats/BatteryVoltage','/SystemStats/BatteryCurrent','/Drive/Module0/DriveVelocityRadPerSec'), o.ordinal",
            literal(robot)
        ))
        .unwrap()
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, vec![r.get::<_, String>(2)?])))
        .unwrap()
        .map(Result::unwrap)
        .take(width)
        .collect();
    for signal in strings(conn, &format!("SELECT id FROM catalog.signals WHERE robot_id={}", literal(robot))) {
        let id = literal(&signal);
        let fields = format!(
            "FROM catalog.signal_fields sf JOIN catalog.fields f ON f.id=sf.field_id WHERE sf.signal_id={id}"
        );
        let members = strings(conn, &format!("SELECT DISTINCT f.column_name {fields}"));
        let declared = text(conn, &format!("SELECT min(f.declared_type) {fields}")).unwrap();
        let names = format!(
            "SELECT name FROM catalog.signals WHERE id={id} UNION ALL SELECT name FROM catalog.signal_aliases WHERE signal_id={id}"
        );
        for name in strings(conn, &names) {
            columns.push((name, declared.clone(), members.clone()));
        }
    }

    let epochs_schema = format!("gate_epochs{suffix}");
    let signals_schema = format!("gate_signals{suffix}");
    let telemetry = format!("telemetry.robot_{robot}");
    conn.execute_batch(&format!(
        "BEGIN; CREATE SCHEMA {epochs_schema}; CREATE SCHEMA {signals_schema};
         CREATE TABLE {epochs_schema}.bounds(source_id VARCHAR, segment_id BIGINT, lo BIGINT, hi BIGINT, session_key VARCHAR, source_key VARCHAR)"
    ))
    .unwrap();
    let sources = strings(
        conn,
        &format!(
            "SELECT s.id FROM catalog.sources s WHERE s.robot_id={} AND EXISTS(SELECT 1 FROM catalog.source_segments g WHERE g.source_id=s.id)",
            literal(robot)
        ),
    );
    for source in &sources {
        let id = literal(source);
        let segments: i64 = conn
            .query_row(&format!("SELECT count(*) FROM catalog.source_segments WHERE source_id={id}"), [], |r| r.get(0))
            .unwrap();
        let bounds = if segments == 1 {
            format!("SELECT {id}, 0, min(source_sequence), max(source_sequence) FROM {telemetry} WHERE source_id={id}")
        } else {
            format!(
                "SELECT {id}, segment, min(source_sequence), max(source_sequence) FROM (
                   SELECT source_sequence, sum(reset) OVER (ORDER BY source_sequence ROWS UNBOUNDED PRECEDING) AS segment FROM (
                     SELECT source_sequence, CASE WHEN source_time_us < lag(source_time_us) OVER (ORDER BY source_sequence) THEN 1 ELSE 0 END AS reset
                     FROM {telemetry} WHERE source_id={id})) GROUP BY segment"
            )
        };
        conn.execute_batch(&format!(
            "INSERT INTO {epochs_schema}.bounds
             SELECT d.source_id, d.segment_id, d.lo, d.hi, sb.stable_key, src.stable_key
             FROM ({bounds}) d(source_id, segment_id, lo, hi)
             JOIN catalog.sources so ON so.id=d.source_id
             JOIN catalog.recordings rec ON rec.id=so.recording_id
             JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=rec.session_id AND sb.scope=so.robot_id
             JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=d.source_id AND src.scope=rec.session_id"
        ))
        .unwrap();
    }

    let window = "OVER (PARTITION BY e.session_key, e.source_key, e.segment_id ORDER BY e.source_time_us ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)";
    let (mut pivot, mut blank, mut filled) = (String::new(), String::new(), String::new());
    for (name, declared, members) in &columns {
        let list = members.iter().map(|c| literal(c)).collect::<Vec<_>>().join(",");
        let column = quote(name);
        let origin = quote(&format!("{name}_origin_time_us"));
        pivot.push_str(&format!(
            ",arg_max(t.{}, CASE WHEN f.column_name IN ({list}) THEN t.source_sequence END) AS {column}",
            payload(declared)
        ));
        blank.push_str(&format!(",p.{column}"));
        filled.push_str(&format!(
            ",last_value(e.{column} IGNORE NULLS) {window} AS {column},last_value(CASE WHEN e.{column} IS NOT NULL THEN e.source_time_us END IGNORE NULLS) {window} AS {origin}"
        ));
    }
    let title = "CASE WHEN s.kind='match' THEN (CASE s.match_type WHEN 2 THEN 'Qualification' WHEN 3 THEN 'Elimination' ELSE 'Match' END)||' '||CAST(s.match_number AS VARCHAR) WHEN m.session_id IS NOT NULL THEN s.name WHEN ends_with(s.name,'.wpilog') THEN left(s.name,length(s.name)-7) ELSE s.name END";
    let epochs = format!("{epochs_schema}.{}", quote(&key));
    let signals = format!("{signals_schema}.{}", quote(&key));
    conn.execute_batch(&format!(
        "CREATE VIEW {epochs} AS
         WITH p AS (
           SELECT t.source_id, b.segment_id, b.session_key, b.source_key, t.source_time_us{pivot}
           FROM {telemetry} t JOIN catalog.fields f ON f.id=t.field_id
           JOIN {epochs_schema}.bounds b ON b.source_id=t.source_id AND t.source_sequence BETWEEN b.lo AND b.hi
           GROUP BY t.source_id, b.segment_id, b.session_key, b.source_key, t.source_time_us)
         SELECT rb.stable_key AS robot_key, r.name AS robot_name, p.session_key, {title} AS session_name,
           p.source_key, p.segment_id, p.source_time_us, p.source_time_us+a.offset_us AS session_time_us{blank}
         FROM p JOIN catalog.sources so ON so.id=p.source_id
         JOIN catalog.recordings rec ON rec.id=so.recording_id
         JOIN catalog.sessions s ON s.id=rec.session_id
         JOIN catalog.robots r ON r.id=so.robot_id
         JOIN catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=r.id AND rb.scope=''
         LEFT JOIN (SELECT DISTINCT session_id FROM catalog.practice_metadata) m ON m.session_id=s.id
         LEFT JOIN catalog.alignments a ON a.source_id=p.source_id AND a.segment_id=p.segment_id AND a.session_id=s.id"
    ))
    .unwrap();
    conn.execute_batch(&format!(
        "CREATE VIEW {signals} AS SELECT e.robot_key, e.robot_name, e.session_key, e.session_name, e.source_key,
           e.segment_id, e.source_time_us, e.session_time_us{filled}
         FROM {epochs} e"
    ))
    .unwrap();
    conn.execute_batch(if rollback { "ROLLBACK" } else { "COMMIT" }).unwrap();
    Published { columns: columns.len(), epochs, signals }
}

// ---- checker prototype on DuckDB's own parser

const MAX_SQL_BYTES: usize = 1024 * 1024;

/// Exact allowlist from the current checker, so the two differ only in parsing.
fn allowed() -> Vec<&'static str> {
    let source: &'static str = include_str!("../src/core/query.rs");
    let start = source.find("let allowed = \"").unwrap() + "let allowed = \"".len();
    let end = start + source[start..].find('"').unwrap();
    source[start..end].split_whitespace().collect()
}

/// Names DuckDB gives to operators and SQL syntax that the current parser does not treat as functions.
const SYNTAX: &str = "+ - * / // % ^ ** || & | << >> ~ @ ^@ ~~ !~~ ~~* !~~* ~~~ like_escape not_like_escape ilike_escape not_ilike_escape regexp_full_match count_star date_part overlay position row map struct_pack struct_extract to_years to_months to_days to_hours to_minutes to_seconds to_milliseconds to_microseconds to_weeks to_quarters";

const CLASSES: &str = "BETWEEN CASE CAST COLLATE COLUMN_REF COMPARISON CONJUNCTION CONSTANT FUNCTION OPERATOR STAR SUBQUERY TYPE WINDOW POSITIONAL_REFERENCE PARAMETER";

const TYPES: &str = "SELECT_NODE SET_OPERATION_NODE RECURSIVE_CTE_NODE BASE_TABLE EMPTY JOIN SUBQUERY TABLE_FUNCTION EXPRESSION_LIST PIVOT
DISTINCT_MODIFIER LIMIT_MODIFIER LIMIT_PERCENT_MODIFIER ORDER_MODIFIER ORDER_DEFAULT ASCENDING DESCENDING
ARRAY_CONSTRUCTOR ARRAY_EXTRACT ARRAY_SLICE STRUCT_EXTRACT CASE_EXPR COLLATE COLUMN_REF FUNCTION STAR TYPE VALUE_CONSTANT VALUE_PARAMETER POSITIONAL_REFERENCE
COMPARE_BETWEEN COMPARE_NOT_BETWEEN COMPARE_EQUAL COMPARE_NOTEQUAL COMPARE_LESSTHAN COMPARE_GREATERTHAN COMPARE_LESSTHANOREQUALTO COMPARE_GREATERTHANOREQUALTO
COMPARE_IN COMPARE_NOT_IN COMPARE_DISTINCT_FROM COMPARE_NOT_DISTINCT_FROM CONJUNCTION_AND CONJUNCTION_OR
OPERATOR_CAST OPERATOR_COALESCE OPERATOR_NULLIF OPERATOR_IS_NULL OPERATOR_IS_NOT_NULL OPERATOR_NOT
WINDOW_AGGREGATE WINDOW_CUME_DIST WINDOW_FIRST_VALUE WINDOW_LAG WINDOW_LAST_VALUE WINDOW_LEAD WINDOW_NTH_VALUE WINDOW_NTILE WINDOW_PERCENT_RANK WINDOW_RANK WINDOW_RANK_DENSE WINDOW_ROW_NUMBER";

#[derive(Default)]
struct Frame {
    object: bool,
    key: Option<String>,
    parent_key: String,
    strings: Vec<(String, String)>,
    has_at_clause: bool,
}

impl Frame {
    fn get(&self, name: &str) -> Option<&str> {
        self.strings.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

struct Checker {
    conn: duckdb::Connection,
    functions: Vec<&'static str>,
}

impl Checker {
    fn new() -> Self {
        let conn = duckdb::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=1; SET memory_limit='256MB';
             SET enable_external_access=false; SET lock_configuration=true",
        )
        .unwrap();
        let mut functions = allowed();
        functions.extend(SYNTAX.split_whitespace());
        Self { conn, functions }
    }

    fn validate(&self, sql: &str) -> Result<(), String> {
        if sql.len() > MAX_SQL_BYTES {
            return Err("too long".into());
        }
        if sql.contains('\0') {
            return Err("NUL byte".into());
        }
        let tree: String = self
            .conn
            .query_row("SELECT CAST(json_serialize_sql(CAST(? AS VARCHAR)) AS VARCHAR)", [sql], |r| r.get(0))
            .map_err(|e| format!("engine: {e}"))?;
        self.walk(&tree)
    }

    /// Walks the tree with an explicit stack, because its depth grows about three levels per operator.
    fn walk(&self, tree: &str) -> Result<(), String> {
        if !tree.starts_with("{\"error\":false,") {
            let shown: String = tree.chars().take(220).collect();
            return Err(format!("parse: {shown}"));
        }
        let bytes = tree.as_bytes();
        let mut stack: Vec<Frame> = Vec::new();
        let (mut at, mut statements) = (0, 0);
        while at < bytes.len() {
            match bytes[at] {
                b'{' | b'[' => {
                    let object = bytes[at] == b'{';
                    let mut parent_key = String::new();
                    if let Some(top) = stack.last_mut() {
                        if top.object {
                            parent_key = top.key.take().ok_or("malformed tree")?;
                            if parent_key == "type" {
                                return Err("node type is not a name".into());
                            }
                            if parent_key == "at_clause" {
                                top.has_at_clause = true;
                            }
                        } else if object && top.parent_key == "statements" && stack.len() == 2 {
                            statements += 1;
                        }
                    }
                    stack.push(Frame { object, parent_key, ..Default::default() });
                    at += 1;
                }
                b'}' | b']' => {
                    let frame = stack.pop().ok_or("unbalanced tree")?;
                    if frame.object {
                        self.node(&frame)?;
                    }
                    at += 1;
                }
                b'"' => {
                    let start = at;
                    at += 1;
                    while *bytes.get(at).ok_or("unterminated tree")? != b'"' {
                        at += if bytes[at] == b'\\' { 2 } else { 1 };
                    }
                    at += 1;
                    let value: String = serde_json::from_str(&tree[start..at]).map_err(|e| e.to_string())?;
                    let top = stack.last_mut().ok_or("malformed tree")?;
                    if top.object {
                        match top.key.take() {
                            None => top.key = Some(value),
                            Some(key) => top.strings.push((key, value)),
                        }
                    }
                }
                b',' | b':' | b' ' | b'\n' | b'\r' | b'\t' => at += 1,
                _ => {
                    // true, false, null or a number
                    while at < bytes.len() && !matches!(bytes[at], b',' | b'}' | b']') {
                        at += 1;
                    }
                    if let Some(top) = stack.last_mut().filter(|f| f.object) {
                        if top.key.take().as_deref() == Some("type") {
                            return Err("node type is not a name".into());
                        }
                    }
                }
            }
        }
        if !stack.is_empty() || statements != 1 {
            return Err(format!("expected one query, found {statements}"));
        }
        Ok(())
    }

    fn node(&self, node: &Frame) -> Result<(), String> {
        let known = |list: &str, value: &str| list.split_whitespace().any(|v| v == value);
        let class = node.get("class");
        let kind = node.get("type");
        if let Some(class) = class.filter(|c| !known(CLASSES, c)) {
            return Err(format!("class {class}"));
        }
        if let Some(kind) = kind.filter(|k| !known(TYPES, k)) {
            return Err(format!("node {kind}"));
        }
        if class.is_some() && kind.is_none() {
            return Err("expression without a type".into());
        }
        if node.has_at_clause {
            return Err("time travel".into());
        }
        let unqualified = || node.get("schema") == Some("") && node.get("catalog") == Some("");
        if matches!(class, Some("FUNCTION" | "WINDOW")) || node.get("function_name").is_some() {
            let name = node.get("function_name").ok_or("function without a name")?.to_ascii_lowercase();
            if !unqualified() {
                return Err(format!("qualified function {name}"));
            }
            if !self.functions.contains(&name.as_str()) {
                return Err(format!("function {name}"));
            }
        }
        if class == Some("TYPE") && !unqualified() {
            return Err("qualified type".into());
        }
        Ok(())
    }
}

// ---- steps

const NAMES: [&str; 10] = [
    "/Drive/Speed",
    "/SystemStats/BatteryVoltage",
    "Odd \"Name\"",
    "It's here",
    "Mixed Case",
    "wanted",
    "s6",
    "s7",
    "s8",
    "s9",
];

fn named_library(root: &Path, files: &Path, base: i64) -> (Library, String) {
    let library = Library::open(root).unwrap();
    let robot = library.create_robot("Fixture", 2026, None, &fixture::control()).unwrap();
    for session in 0..2 {
        let path = files.join(format!("log{base}_{session}.wpilog"));
        let fields = NAMES.map(|name| (name, "int64"));
        let rows: Vec<_> = (0..NAMES.len())
            .map(|i| {
                let value = base + session * 100 + i as i64;
                (i as u32 + 1, 10 + 5 * i as u64, value.to_le_bytes().to_vec())
            })
            .collect();
        fixture::write(&path, &fields, &rows);
        let label = format!("Session {session}");
        fixture::import(&library, &path, &robot, ImportDestination::CreateSession { label });
    }
    (library, robot)
}

fn external(root: &Path, alias: &str, sql: &str) -> String {
    let runtime = Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime/windows_amd64");
    let mut child = Command::new("python")
        .args(["-I", &env("GATE_EXTERNAL")])
        .arg(runtime)
        .arg(root)
        .arg(alias)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(sql.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    if output.status.success() {
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    } else {
        format!("error: {}", String::from_utf8_lossy(&output.stderr).replace('\n', " | "))
    }
}

fn small() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path();

    let root = files.join("fixture");
    let library = Library::open(&root).unwrap();
    let robot = library.create_robot("Interpretation", 2026, None, &fixture::control()).unwrap();
    let (a, b, c) = (files.join("A.wpilog"), files.join("B.wpilog"), files.join("C.wpilog"));
    fixture::session_a(&a);
    fixture::session_b(&b);
    fixture::integers(&c, &[(1, 10, 100), (1, 20, 200), (2, 10, 7), (2, 20, 8)]);
    for (path, label) in [(&a, "SA"), (&b, "SB"), (&c, "SC")] {
        fixture::import(&library, path, &robot, ImportDestination::CreateSession { label: label.into() });
    }
    let mapped = library.create_robot("Mapped", 2026, None, &fixture::control()).unwrap();
    let mut members = Vec::new();
    for (name, value) in [("old_speed", 10i64), ("new_speed", 30)] {
        let path = files.join(format!("{name}.wpilog"));
        fixture::write(&path, &[(name, "int64")], &[(1, 10, value.to_le_bytes().to_vec())]);
        let source = fixture::import(&library, &path, &mapped, ImportDestination::CreateSession { label: name.into() });
        members.push(fixture::declaration(&library, &source, name));
    }
    library
        .create_signal(
            &mapped,
            &SignalInput { name: "speed".into(), aliases: vec!["velocity".into()], field_ids: members },
            &fixture::control(),
        )
        .unwrap();

    let writer = connect();
    attach(&writer, &root, "lake", false);
    writer.execute_batch("USE lake").unwrap();
    publish(&writer, &robot, usize::MAX, "_undone", true);
    equals(
        &writer,
        "rollback leaves neither view",
        "SELECT CAST(count(*) AS VARCHAR) FROM duckdb_views() WHERE schema_name IN ('gate_epochs_undone','gate_signals_undone')",
        "0",
    );
    let views = publish(&writer, &robot, usize::MAX, "", false);
    let mapping = publish(&writer, &mapped, usize::MAX, "_mapped", false);

    let conn = locked(&root);
    let rows = format!(
        "SELECT string_agg(line, ';' ORDER BY line) FROM (SELECT concat(source_key, segment_id, '@', lpad(CAST(source_time_us AS VARCHAR),2,'0'), ':', coalesce(CAST(x AS VARCHAR),'-'), ',', coalesce(CAST(y AS VARCHAR),'-'), ',', coalesce(CAST(x_origin_time_us AS VARCHAR),'-'), ',', coalesce(CAST(y_origin_time_us AS VARCHAR),'-')) AS line FROM {} WHERE source_key IN ('A','B'))",
        views.signals
    );
    let seven = "A0@10:42,-,10,-;A0@15:42,7,10,15;A0@20:42,8,10,20;A1@02:-,9,-,2;A1@03:5,9,3,2;B0@10:-,11,-,10;B0@12:6,11,12,10";
    equals(&conn, "seven-row manifest on locked connection", &rows, seven);
    equals(
        &conn,
        "repeated timestamps across a reset",
        &format!("SELECT string_agg(concat(segment_id, '@', source_time_us, ':', coalesce(CAST(x AS VARCHAR),'-'), ',', coalesce(CAST(y AS VARCHAR),'-')), ';' ORDER BY segment_id, source_time_us) FROM {} WHERE source_key='C'", views.signals),
        "0@10:100,-;0@20:200,-;1@10:-,7;1@20:-,8",
    );
    equals(
        &conn,
        "filter after filling",
        &format!("SELECT concat(x, ':', x_origin_time_us) FROM {} WHERE source_key='A' AND segment_id=0 AND source_time_us=20", views.signals),
        "42:10",
    );
    equals(
        &conn,
        "observations still has all eight values",
        "SELECT CAST(count(*) AS VARCHAR) FROM observations.\"Interpretation\" WHERE source_key IN ('A','B')",
        "8",
    );
    equals(
        &conn,
        "session time known and unknown",
        &format!("SELECT concat(count(session_time_us), '/', count(*)) FROM {} WHERE source_key='A'", views.signals),
        "3/5",
    );
    equals(
        &conn,
        "mapped signal and alias",
        &format!("SELECT string_agg(concat(speed, '=', velocity), ',' ORDER BY speed) FROM {}", mapping.signals),
        "10=10,30=30",
    );
    for (label, sql) in [
        ("delete", "DELETE FROM catalog.robots".to_owned()),
        ("insert", "INSERT INTO catalog.library SELECT * FROM catalog.library".to_owned()),
        ("write in WITH", "WITH a AS (INSERT INTO catalog.library SELECT * FROM catalog.library RETURNING *) SELECT * FROM a".to_owned()),
        ("write in WITH, in memory", "WITH a AS (INSERT INTO memory.main.absent VALUES (1) RETURNING *) SELECT * FROM a".to_owned()),
        ("file outside the library", format!("SELECT * FROM {}", literal(&slashes(&files.join("outside.csv"))))),
    ] {
        std::fs::write(files.join("outside.csv"), "a\n1\n").unwrap();
        let blocked = conn.execute_batch(&sql).map_err(|e| e.to_string().replace('\n', " | "));
        check(&format!("locked connection blocks {label}"), blocked.is_err(), &format!("{blocked:?}"));
    }

    match library.query(&format!("SELECT x, x_origin_time_us FROM {} WHERE source_key='A' ORDER BY segment_id, source_time_us", views.signals), Default::default(), &fixture::control()) {
        Ok(result) => check("application query path", result.rows.len() == 5, &format!("{:?}", result.rows)),
        Err(error) => check("application query path", false, &error.message),
    }

    let held = connect();
    attach(&held, &root, "held", true);
    held.execute_batch("USE held; BEGIN").unwrap();
    let count = format!("SELECT CAST(count(*) AS VARCHAR) FROM {}", views.signals);
    equals(&held, "held reader before replacement", &count, "11");
    writer
        .execute_batch(&format!(
            "BEGIN; CREATE OR REPLACE VIEW {} AS SELECT * FROM {} WHERE source_key='B'; COMMIT",
            views.signals, views.epochs
        ))
        .unwrap();
    equals(&held, "held reader after replacement", &count, "11");
    held.execute_batch("COMMIT").unwrap();
    equals(&held, "next transaction", &count, "2");
    drop(held);

    let (first, second) = (files.join("one"), files.join("two"));
    let (one, one_robot) = named_library(&first, files, 1);
    let (_two, two_robot) = named_library(&second, files, 5000);
    let mut named = None;
    for (root, robot) in [(&first, &one_robot), (&second, &two_robot)] {
        let conn = connect();
        attach(&conn, root, "lake", false);
        conn.execute_batch("USE lake").unwrap();
        named = Some(publish(&conn, robot, usize::MAX, "", false));
    }
    let named = named.unwrap();
    let smallest = |alias: &str| format!("SELECT CAST(min(\"/Drive/Speed\") AS VARCHAR) FROM {alias}{}", named.signals);
    let both = connect();
    equals(&both, "engine", "SELECT version()", "v2.0.0");
    attach(&both, &first, "one", true);
    attach(&both, &second, "two", true);
    equals(&both, "library two, no USE", &smallest("two."), "5000");
    both.execute_batch("USE one").unwrap();
    equals(&both, "library two while one is current", &smallest("two."), "5000");
    for (index, name) in NAMES.iter().enumerate() {
        equals(
            &both,
            &format!("name {name}"),
            &format!("SELECT CAST(min({}) AS VARCHAR) FROM {}", quote(name), named.signals),
            &(index + 1).to_string(),
        );
    }
    match text(&both, &format!("SELECT CAST(min(\"/Drive/Sped\") AS VARCHAR) FROM {}", named.signals)) {
        Err(error) => check("misspelled name is an error naming it", error.contains("/Drive/Sped"), &error),
        Ok(value) => check("misspelled name is an error naming it", false, &value),
    }
    drop(both);
    for alias in ["first_reader", "second_reader"] {
        let got = external(&second, alias, &smallest("{alias}."));
        check(&format!("fresh external process as {alias}, no USE"), got == "5000", &got);
    }

    let (archive, restored) = (files.join("library.hawk"), files.join("restored"));
    one.backup(&archive, &fixture::control()).unwrap();
    Library::restore(&archive, &restored, &fixture::control()).unwrap();
    let rebuilt = connect();
    attach(&rebuilt, &restored, "lake", false);
    rebuilt.execute_batch("USE lake; DROP SCHEMA IF EXISTS gate_signals CASCADE; DROP SCHEMA IF EXISTS gate_epochs CASCADE").unwrap();
    publish(&rebuilt, &one_robot, usize::MAX, "", false);
    drop(rebuilt);
    let got = external(&restored, "moved", &smallest("{alias}."));
    check("rebuilt after restore, external", got == "1", &got);
}

fn parser() {
    let started = Instant::now();
    let checker = Checker::new();
    println!("GATE info checker open={:?}", started.elapsed());
    let started = Instant::now();
    for _ in 0..100 {
        checker.validate("SELECT session_key, avg(a*b) FROM signals.\"148\" WHERE session_key='x' GROUP BY 1").unwrap();
    }
    println!("GATE info checker per query={:?}", started.elapsed() / 100);

    for sql in [
        "SELECT last_value(x IGNORE NULLS) OVER (ORDER BY t) FROM s",
        "SELECT * FROM g ASOF JOIN signals.\"148\" f ON g.t >= f.source_time_us",
        "SELECT * FROM g ASOF LEFT JOIN f ON g.t >= f.t",
        "SELECT * FROM g ASOF JOIN f USING (s, t)",
        "WITH f AS (SELECT * FROM s), t AS (SELECT unnest(range(min(u), max(u), 20000)) AS t FROM f) SELECT count(*), avg(f.v) FROM t ASOF JOIN f ON t.t >= f.u",
        "SELECT r.t, CASE WHEN r.t <= (SELECT max(t) FROM motor) THEN m.amps END FROM robot r ASOF LEFT JOIN motor m ON r.t > m.t",
        "SELECT 1;",
        "/* note */ SELECT '; DROP TABLE t' -- trailing",
    ] {
        check(&format!("must accept {sql}"), checker.validate(sql).is_ok(), &format!("{:?}", checker.validate(sql)));
    }
    let deep_sum = format!("SELECT {} FROM t", vec!["a"; 300].join("+"));
    check("must accept 300-term sum", checker.validate(&deep_sum).is_ok(), "tree about 900 levels deep");

    for sql in [
        "WITH a AS (DELETE FROM t RETURNING *) SELECT * FROM a",
        "WITH a AS (INSERT INTO t VALUES (1) RETURNING *) SELECT * FROM a",
        "WITH a AS (UPDATE t SET x=1 RETURNING *) SELECT * FROM a",
        "WITH a AS (MERGE INTO t USING u USING (id) WHEN MATCHED THEN DELETE RETURNING *) SELECT * FROM a",
        "SELECT * FROM (WITH a AS (DELETE FROM t RETURNING *) SELECT * FROM a)",
        "SELECT (WITH a AS (DELETE FROM t RETURNING x) SELECT x FROM a)",
        "INSERT INTO t VALUES (1)",
        "WITH a AS (SELECT 1) INSERT INTO t SELECT * FROM a",
        "DELETE FROM t",
        "UPDATE t SET x=1",
        "CREATE TABLE t AS SELECT 1",
        "DROP VIEW signals.robot",
        "COPY t TO 'x.csv'",
        "EXPORT DATABASE 'x'",
        "ATTACH 'x.db'",
        "USE other",
        "BEGIN",
        "CHECKPOINT",
        "PRAGMA version",
        "SET threads=1",
        "SET VARIABLE x=1",
        "INSTALL httpfs",
        "LOAD json",
        "CALL lake.snapshots()",
        "PREPARE q AS SELECT 1",
        "EXPLAIN ANALYZE SELECT 1",
        "SELECT 1; SELECT 2",
        "SELECT 1; DROP TABLE t",
        "",
        "-- only a comment",
        ";",
        "SELECT 1\0; DROP TABLE t",
        "SELECT 1 INTO x",
        "DESCRIBE t",
        "SHOW TABLES",
        "SUMMARIZE t",
        "SELECT * FROM (DESCRIBE t)",
        "SELECT * FROM t AT (VERSION => 1)",
        "SELECT getenv('PATH')",
        "SELECT \"getenv\"('PATH')",
        "SELECT GeTeNv('PATH')",
        "SELECT 'PATH'.getenv()",
        "SELECT system.main.getenv('PATH')",
        "SELECT main.sum(1)",
        "SELECT evil() OVER ()",
        "SELECT main.row_number() OVER ()",
        "SELECT sum(a) OVER (ORDER BY getenv('X')) FROM t",
        "SELECT sum(a) OVER (ROWS BETWEEN getenv('X') PRECEDING AND CURRENT ROW) FROM t",
        "SELECT sum(a) FILTER (getenv('X')='1') FROM t",
        "SELECT list(a ORDER BY getenv('X')) FROM t",
        "SELECT 1 LIMIT (SELECT getenv('X'))",
        "SELECT 1 ORDER BY getenv('X')",
        "SELECT * REPLACE (getenv('X') AS a) FROM t",
        "SELECT CASE WHEN true THEN getenv('X') END",
        "SELECT a[getenv('X')] FROM t",
        "SELECT * FROM a JOIN b ON getenv('X')='1'",
        "SELECT * FROM (VALUES (getenv('X')))",
        "SELECT * FROM t PIVOT (max(getenv('X')) FOR a IN (1,2))",
        "SELECT current_setting('home_directory')",
        "SELECT nextval('s')",
        "SELECT write_log('x')",
        "SELECT json_serialize_sql('SELECT 1')",
        "SELECT json_execute_serialized_sql('x')",
        "SELECT * FROM json_execute_serialized_sql('x')",
        "SELECT * FROM query('SELECT 1')",
        "SELECT * FROM query_table('t')",
        "SELECT * FROM read_json('x.json')",
        "SELECT * FROM read_parquet('x.parquet')",
        "SELECT * FROM glob('*')",
        "SELECT * FROM sqlite_query('c', 'SELECT 1')",
        "SELECT * FROM signals.\"148\"(['a'])",
        "SELECT * FROM duckdb_secrets()",
    ] {
        let old = if query::validate(sql).is_ok() { " (the current checker accepts it)" } else { "" };
        match checker.validate(sql) {
            Ok(()) => check(&format!("must reject {sql:?}"), false, &format!("accepted{old}")),
            Err(why) => check(&format!("must reject {sql:?}"), true, &format!("{}{old}", why.chars().take(90).collect::<String>())),
        }
    }

    let mut corpus: Vec<(&str, String)> = serde_json::from_str::<Vec<String>>(&std::fs::read_to_string(env("GATE_CORPUS")).unwrap())
        .unwrap()
        .into_iter()
        .map(|sql| ("repository", sql))
        .collect();
    for name in allowed() {
        for arguments in ["", "a", "a,b", "a,b,c"] {
            for over in ["", " OVER ()"] {
                corpus.push(("allowlisted function", format!("SELECT {name}({arguments}){over} FROM t")));
            }
        }
    }
    for sql in [
        "SELECT -a, a+b, a-b, a*b, a/b, a%b, a||b, a&b, a|b, a<<1, a>>1 FROM t",
        "SELECT a LIKE 'x', a NOT LIKE 'x', a ILIKE 'x', a NOT ILIKE 'x', a LIKE 'x' ESCAPE '!', a NOT LIKE 'x' ESCAPE '!', a ILIKE 'x' ESCAPE '!', a NOT ILIKE 'x' ESCAPE '!', a SIMILAR TO 'x' FROM t",
        "SELECT extract(epoch FROM a), position('a' IN b), substring(b FROM 1 FOR 2), trim(BOTH 'x' FROM b), overlay(b PLACING 'x' FROM 1), ceil(a), floor(a) FROM t",
        "SELECT CAST(a AS INT), TRY_CAST(a AS INT), a::BIGINT, '1'::DECIMAL(10,2), [1]::BIGINT[] FROM t",
        "SELECT [1,2], ARRAY[1], {'a':1}, MAP {1:2}, b[1], b[1:2], (1,2) FROM t",
        "SELECT INTERVAL 5 SECOND, INTERVAL 1 DAY, INTERVAL 2 HOUR, INTERVAL 3 MINUTE, INTERVAL 4 MILLISECOND, INTERVAL 5 MICROSECOND, INTERVAL 1 MONTH, INTERVAL 1 YEAR, DATE '2026-01-01'",
        "SELECT a IN (1,2), a NOT IN (1), a BETWEEN 1 AND 2, a NOT BETWEEN 1 AND 2, a IS NOT NULL, a IS DISTINCT FROM 1, NOT a FROM t",
        "SELECT a FROM t WHERE EXISTS (SELECT 1) AND a IN (SELECT b FROM u) OR a = 1",
        "SELECT * EXCLUDE (a) FROM t",
        "SELECT * FROM a JOIN b USING(x) LEFT JOIN c ON true CROSS JOIN d",
        "WITH RECURSIVE r AS (SELECT 1 AS x UNION ALL SELECT x+1 FROM r WHERE x<3) SELECT * FROM r",
        "SELECT a FROM t UNION SELECT b FROM u EXCEPT SELECT c FROM v ORDER BY 1 DESC NULLS LAST LIMIT 5 OFFSET 1",
        "SELECT DISTINCT ON (a) a, b FROM t",
        "SELECT a, sum(b) FROM t GROUP BY ALL HAVING sum(b)>1",
        "SELECT a, sum(b) FROM t GROUP BY ROLLUP(a)",
        "SELECT * FROM t PIVOT (sum(b) FOR a IN (1,2))",
        "SELECT sum(b) FILTER (WHERE b>0) FROM t",
        "SELECT row_number() OVER w FROM t WINDOW w AS (ORDER BY a) QUALIFY true",
        "SELECT * FROM range(3)",
        "FROM t",
        "TABLE t",
        "SELECT * FROM t USING SAMPLE 5 ROWS",
        "SELECT current_date",
        "SELECT ?",
    ] {
        corpus.push(("syntax", sql.to_owned()));
    }
    let history = connect();
    attach(&history, Path::new(&env("GATE_COPY")), "lake", true);
    for sql in strings(&history, "SELECT DISTINCT sql_text FROM lake.catalog.history WHERE sql_text IS NOT NULL") {
        corpus.push(("recorded history", sql));
    }
    for group in ["repository", "allowlisted function", "syntax", "recorded history"] {
        let (mut total, mut current, mut both, mut unparseable, mut gained) = (0, 0, 0, 0, 0);
        let mut lost = Vec::new();
        for (_, sql) in corpus.iter().filter(|(g, _)| *g == group) {
            total += 1;
            let (old, new) = (query::validate(sql).is_ok(), checker.validate(sql));
            current += old as i32;
            match (old, new) {
                (true, Ok(())) => both += 1,
                // DuckDB could never have run it, whatever the checker said.
                (true, Err(why)) if why.contains("\"error_type\":\"parser\"") => unparseable += 1,
                (true, Err(why)) => lost.push(format!("{why} :: {}", sql.chars().take(180).collect::<String>().replace('\n', " "))),
                (false, Ok(())) => {
                    gained += 1;
                    println!("GATE gain {group}: {}", sql.chars().take(160).collect::<String>().replace('\n', " "));
                }
                (false, Err(_)) => {}
            }
        }
        check(
            &format!("corpus {group}"),
            lost.is_empty(),
            &format!("total={total} current_accepts={current} both={both} engine_cannot_parse={unparseable} newly_accepted={gained} lost={}", lost.len()),
        );
        for line in lost.iter().take(40) {
            println!("GATE lost {group}: {line}");
        }
    }
}

fn size() {
    let bytes: usize = env("GATE_BYTES").parse().unwrap();
    let checker = Checker::new();
    let mut sql = String::from("SELECT a FROM t WHERE a IN (");
    while sql.len() + 10 < bytes {
        sql.push_str("1234567,");
    }
    sql.push_str("0)");
    let started = Instant::now();
    let result = checker.validate(&sql);
    println!("GATE size sql_bytes={} time={:?} result={:?}", sql.len(), started.elapsed(), result.map_err(|e| e.chars().take(150).collect::<String>()));
}

fn depth() {
    let depth: usize = env("GATE_DEPTH").parse().unwrap();
    let checker = Checker::new();
    for (label, sql) in [
        ("sum", format!("SELECT {} FROM t", vec!["a"; depth].join("+"))),
        ("parentheses", format!("SELECT {}1{}", "(".repeat(depth), ")".repeat(depth))),
        ("subqueries", format!("SELECT * FROM {}t{}", "(SELECT * FROM ".repeat(depth / 4), ")".repeat(depth / 4))),
    ] {
        println!("GATE depth {label}={depth}: {:?}", checker.validate(&sql).map_err(|e| e.chars().take(150).collect::<String>()));
        std::io::stdout().flush().unwrap();
    }
}

fn copy_robot(conn: &duckdb::Connection) -> String {
    text(conn, "SELECT id FROM catalog.robots WHERE id IN (SELECT robot_id FROM catalog.sources) LIMIT 1").unwrap()
}

fn publish_copy() {
    let root = env("GATE_COPY");
    let width: usize = env("GATE_WIDTH").parse().unwrap();
    let conn = connect();
    attach(&conn, Path::new(&root), "lake", false);
    conn.execute_batch("USE lake").unwrap();
    let robot = copy_robot(&conn);
    let started = Instant::now();
    let views = publish(&conn, &robot, width, &format!("_{width}"), false);
    println!("GATE publish width={width} columns={} time={:?} signals={}", views.columns, started.elapsed(), views.signals);
}

fn query_copy() {
    let root = env("GATE_COPY");
    let width = env("GATE_WIDTH");
    let (scope, mode) = (env("GATE_SCOPE"), env("GATE_QUERY"));
    let conn = locked(Path::new(&root));
    let robot = copy_robot(&conn);
    let key = text(&conn, &format!("SELECT stable_key FROM catalog.name_bindings WHERE kind='robot' AND entity_id={}", literal(&robot))).unwrap();
    let signals = format!("gate_signals_{width}.{}", quote(&key));
    let preferred = |field: &str| {
        text(
            &conn,
            &format!("SELECT min(b.preferred) FROM catalog.raw_columns o JOIN catalog.fields f ON f.id=o.field_id JOIN catalog.name_bindings b ON b.kind='field' AND b.entity_id=f.id WHERE o.robot_id={} AND f.name={}", literal(&robot), literal(field)),
        )
        .unwrap()
    };
    let (volts, amps, speed) = (
        quote(&preferred("/SystemStats/BatteryVoltage")),
        preferred("/SystemStats/BatteryCurrent"),
        quote(&preferred("/Drive/Module0/DriveVelocityRadPerSec")),
    );
    let (age, amps_column) = (quote(&format!("{amps}_origin_time_us")), quote(&amps));
    let condition = if scope == "all" { "true".to_owned() } else { format!("session_key={}", literal(&scope)) };
    let three = format!("SELECT session_key, count(*) AS n, avg({volts}*{amps_column}) AS watts, max(abs({speed})) AS peak FROM {signals} WHERE {condition} GROUP BY 1 ORDER BY 1");
    let sql = match mode.as_str() {
        "three" | "app" => three,
        "age" => format!("SELECT count(*), max(source_time_us-{age}), avg({amps_column}) FROM {signals} WHERE {condition}"),
        "count" => format!("SELECT count(*) FROM {signals} WHERE {condition}"),
        "sample" => format!("WITH f AS (SELECT source_time_us AS u, {volts} AS v FROM {signals} WHERE {condition}), t AS (SELECT unnest(range(min(u), max(u), 20000)) AS t FROM f) SELECT count(*), avg(f.v) FROM t ASOF JOIN f ON t.t >= f.u"),
        "oracle" => format!(
            "WITH o AS (SELECT sb.stable_key AS session_key, t.source_time_us AS logged_at, arg_max(t.value_double, t.source_sequence) AS v
               FROM telemetry.robot_{robot} t JOIN catalog.fields f ON f.id=t.field_id
               JOIN catalog.sources so ON so.id=t.source_id JOIN catalog.recordings rec ON rec.id=so.recording_id
               JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=rec.session_id
               WHERE f.name='/SystemStats/BatteryCurrent' GROUP BY 1, 2)
             SELECT count(*), sum(CASE WHEN s.{age} IS DISTINCT FROM o.logged_at THEN 1 ELSE 0 END) AS wrong_time,
                    sum(CASE WHEN s.{amps_column} IS DISTINCT FROM o.v THEN 1 ELSE 0 END) AS wrong_value
             FROM (SELECT * FROM {signals} WHERE {condition}) s ASOF LEFT JOIN o ON s.session_key=o.session_key AND s.source_time_us>=o.logged_at"
        ),
        "star" => format!("SELECT * FROM {signals} WHERE {condition} LIMIT 100"),
        "epochs_star" => format!("SELECT * FROM gate_epochs_{width}.{} WHERE {condition} LIMIT 100", quote(&key)),
        other => panic!("unknown query {other}"),
    };
    if mode == "app" {
        let library = Library::open(&root).unwrap();
        let started = Instant::now();
        let result = library
            .query(&sql, Default::default(), &hawk_scope::core::Control::new(std::time::Duration::from_secs(60)))
            .unwrap();
        println!("GATE query app width={width} scope={scope} time={:?} rows={:?}", started.elapsed(), result.rows);
        return;
    }
    let explain = |analyze: &str| -> String {
        conn.prepare(&format!("EXPLAIN ({analyze}FORMAT JSON) {sql}"))
            .unwrap()
            .query_map([], |r| r.get::<_, String>(1))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let started = Instant::now();
    let plan = explain("");
    let planning = started.elapsed();
    let mut times = Vec::new();
    let mut rows = Vec::new();
    for _ in 0..if mode.ends_with("star") { 1 } else { 3 } {
        rows.clear();
        let started = Instant::now();
        let mut statement = conn.prepare(&sql).unwrap();
        let mut cursor = statement.query([]).unwrap();
        while let Some(row) = cursor.next().unwrap() {
            let first: Vec<duckdb::types::Value> = (0..4).filter_map(|i| row.get(i).ok()).collect();
            rows.push(format!("{first:?}"));
        }
        times.push(started.elapsed());
    }
    times.sort();
    println!(
        "GATE query {mode} width={width} scope={scope} plan={planning:?} run={:?} arg_max={} last_value={}",
        times[times.len() / 2],
        plan.matches("arg_max(").count(),
        plan.matches("last_value(").count()
    );
    if !mode.ends_with("star") {
        for row in rows.iter().take(12) {
            println!("GATE row  {row}");
        }
    }
    if mode == "count" || mode == "age" {
        let profile = explain("ANALYZE, ");
        if let Some(table) = profile.find(&format!("robot_{robot}")) {
            if let Some(files) = profile[table..].find("Total Files Read") {
                let found: String = profile[table + files..].chars().take(30).collect();
                println!("GATE scan telemetry {found}");
            }
        }
    }
}

#[test]
fn epoch_view_gate() {
    match env("GATE_STEP").as_str() {
        "small" => small(),
        "parser" => parser(),
        "size" => size(),
        "depth" => depth(),
        "publish" => publish_copy(),
        "query" => query_copy(),
        other => panic!("unknown step {other}"),
    }
}
