//! Temporary gate for story 3.17 criterion 1, on the app's bundled DuckDB and DuckLake.
//! Prints every result instead of stopping at the first failure. Disposable libraries only.
mod common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, query};
use std::path::Path;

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

fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn library(root: &Path, files: &Path, base: i64) -> (Library, String) {
    let library = Library::open(root).unwrap();
    let robot = library
        .create_robot("148", 2026, None, &fixture::control())
        .unwrap();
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

fn connect() -> duckdb::Connection {
    let config = duckdb::Config::default().allow_unsigned_extensions().unwrap();
    let conn = duckdb::Connection::open_in_memory_with_flags(config).unwrap();
    conn.execute_batch(
        "SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=2; SET memory_limit='512MB'",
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

fn report(conn: &duckdb::Connection, label: &str, sql: &str) {
    match conn.query_row(sql, [], |r| r.get::<_, String>(0)) {
        Ok(value) => println!("GATE ok   {label}: {value}"),
        Err(error) => println!("GATE FAIL {label}: {} :: {sql}", error.to_string().replace('\n', " | ")),
    }
}

fn plan(conn: &duckdb::Connection, label: &str, sql: &str) {
    let text: String = conn
        .prepare(&format!("EXPLAIN (FORMAT JSON) {sql}"))
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    println!(
        "GATE plan {label}: arg_max={} last_value={}",
        text.matches("arg_max(").count(),
        text.matches("last_value(").count()
    );
}

fn publish(root: &Path, robot: &str) {
    let conn = connect();
    attach(&conn, root, "lake", false);
    conn.execute_batch("USE lake").unwrap();
    let window = "OVER (PARTITION BY session_key, source_key ORDER BY source_time_us ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)";
    let (mut pivot, mut filled) = (String::new(), String::new());
    for name in NAMES {
        let (column, value) = (quote(name), literal(name));
        pivot.push_str(&format!(
            ",arg_max(t.value_bigint, CASE WHEN f.name={value} THEN t.source_sequence END) AS {column}"
        ));
        let origin = quote(&format!("{name}_origin_time_us"));
        filled.push_str(&format!(
            ",last_value({column} IGNORE NULLS) {window} AS {column},last_value(CASE WHEN {column} IS NOT NULL THEN source_time_us END IGNORE NULLS) {window} AS {origin}"
        ));
    }
    conn.execute_batch(&format!(
        "BEGIN;
         CREATE SCHEMA epochs;
         CREATE SCHEMA gate;
         CREATE VIEW epochs.\"148\" AS SELECT r.session_id AS session_key, t.source_id AS source_key, t.source_time_us{pivot}
           FROM telemetry.robot_{robot} t JOIN catalog.fields f ON f.id=t.field_id
           JOIN catalog.sources s ON s.id=t.source_id JOIN catalog.recordings r ON r.id=s.recording_id
           GROUP BY r.session_id, t.source_id, t.source_time_us;
         CREATE VIEW gate.\"148\" AS SELECT session_key, source_key, source_time_us{filled} FROM epochs.\"148\";
         CREATE MACRO gate.fill(wanted) AS TABLE SELECT session_key, source_key, source_time_us,
           last_value(COLUMNS(wanted) IGNORE NULLS) {window} FROM epochs.\"148\";
         COMMIT"
    ))
    .unwrap();
    println!("GATE ok   one transaction published epochs view, filled view and macro");
}

#[test]
fn epoch_runtime_gate() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (dir.path().join("one"), dir.path().join("two"));
    let (one, robot) = library(&first, dir.path(), 1);
    let (_two, other) = library(&second, dir.path(), 5000);
    publish(&first, &robot);
    publish(&second, &other);

    let view = |alias: &str| format!("SELECT CAST(min(\"/Drive/Speed\") AS VARCHAR) FROM {alias}gate.\"148\"");
    let fill = |alias: &str| format!("SELECT CAST(min(\"/Drive/Speed\") AS VARCHAR) FROM {alias}gate.fill(['/Drive/Speed'])");

    let conn = connect();
    report(&conn, "engine", "SELECT version()");
    report(
        &conn,
        "extensions",
        "SELECT string_agg(extension_name || ' ' || extension_version, ', ') FROM duckdb_extensions() WHERE loaded AND extension_name IN ('ducklake','sqlite_scanner')",
    );
    attach(&conn, &first, "one", true);
    attach(&conn, &second, "two", true);
    report(&conn, "view two, no USE, expect 5000", &view("two."));
    report(&conn, "macro two, no USE, expect 5000", &fill("two."));
    conn.execute_batch("USE one").unwrap();
    report(&conn, "view two, USE one, expect 5000", &view("two."));
    report(&conn, "macro two, USE one, expect 5000", &fill("two."));
    plan(&conn, "view 1 of 10", "SELECT \"/Drive/Speed\" FROM gate.\"148\"");
    plan(&conn, "view 1 of 10 + origin", "SELECT \"/Drive/Speed\", \"/Drive/Speed_origin_time_us\" FROM gate.\"148\"");
    plan(&conn, "view count", "SELECT count(*) FROM gate.\"148\"");
    for name in NAMES {
        report(&conn, &format!("name {name}"), &format!("SELECT CAST(min({}) AS VARCHAR) FROM gate.\"148\"", quote(name)));
    }
    drop(conn);

    let conn = connect();
    attach(&conn, &first, "lake", true);
    conn.execute_batch(&format!(
        "USE lake; BEGIN;
         SET search_path='lake.main,lake.observations,lake.signals,lake.raw,lake.analytical';
         SET allowed_directories=[{}]; SET enable_external_access=false; SET lock_configuration=true",
        literal(&slashes(&first.join("data")))
    ))
    .unwrap();
    report(&conn, "locked view", &view(""));
    report(&conn, "locked macro", &fill(""));
    drop(conn);

    for (label, sql) in [
        ("app view", "SELECT min(\"/Drive/Speed\") FROM gate.\"148\""),
        ("app macro", "SELECT min(\"/Drive/Speed\") FROM gate.fill(['/Drive/Speed'])"),
    ] {
        match one.query(sql, Default::default(), &fixture::control()) {
            Ok(result) => println!("GATE ok   {label}: {:?}", result.rows),
            Err(error) => println!("GATE FAIL {label}: {} {} :: {sql}", error.code, error.message),
        }
    }

    let engine = connect();
    for (label, sql) in [
        ("list argument", "SELECT * FROM signals.\"148\"(['a','b'])"),
        ("IGNORE NULLS", "SELECT last_value(x IGNORE NULLS) OVER () FROM t"),
        ("plain column select", "SELECT \"Drive/Speed\" FROM signals.\"148\" WHERE session_key='S'"),
        ("ASOF JOIN ON over macro", "SELECT * FROM g ASOF JOIN signals.\"148\"(['a']) f ON g.t >= f.source_time_us"),
        ("ASOF JOIN ON over view", "SELECT * FROM g ASOF JOIN signals.\"148\" f ON g.t >= f.source_time_us"),
        ("ASOF LEFT JOIN ON", "SELECT * FROM g ASOF LEFT JOIN f ON g.t >= f.t"),
        ("ASOF JOIN USING", "SELECT * FROM g ASOF JOIN f USING (s, t)"),
    ] {
        match query::validate(sql) {
            Ok(()) => println!("GATE ok   checker {label}"),
            Err(error) => println!("GATE FAIL checker {label}: {} {} :: {sql}", error.code, error.message),
        }
        report(
            &engine,
            &format!("engine parser {label}"),
            &format!("SELECT CAST(json_serialize_sql({})->>'error' AS VARCHAR)", literal(sql)),
        );
    }
    drop(engine);

    let (archive, restored) = (dir.path().join("library.hawk"), dir.path().join("restored"));
    match one.backup(&archive, &fixture::control()) {
        Err(error) => println!("GATE FAIL backup: {} {}", error.code, error.message),
        Ok(_) => match Library::restore(&archive, &restored, &fixture::control()) {
            Err(error) => println!("GATE FAIL restore: {} {}", error.code, error.message),
            Ok(_) => {
                let conn = connect();
                attach(&conn, &restored, "moved", true);
                report(&conn, "gate objects stored by restore", "SELECT CAST((SELECT count(*) FROM duckdb_views() WHERE database_name='moved' AND schema_name IN ('gate','epochs')) + (SELECT count(*) FROM duckdb_functions() WHERE database_name='moved' AND schema_name='gate') AS VARCHAR)");
                drop(conn);
                publish(&restored, &robot);
                let conn = connect();
                attach(&conn, &restored, "moved", true);
                report(&conn, "republished view after restore", &view("moved."));
                conn.execute_batch("USE moved").unwrap();
                report(&conn, "republished macro after restore, with USE", &fill("moved."));
            }
        },
    }
}
