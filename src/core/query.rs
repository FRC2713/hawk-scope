use super::storage::payload_column;
use super::*;
use base64::Engine;
use duckdb::{Connection, types::Value};
use serde_json::{Value as Json, json};
use sqlparser::{
    ast::{Expr, ObjectName, Select, Statement, TableFactor, Visit, Visitor},
    dialect::DuckDbDialect,
    parser::Parser,
};
use std::{cell::RefCell, collections::HashSet, ops::ControlFlow};
/// Stable attribution and interpretation columns shared by discovery adapters.
pub const ANALYTICAL_COLUMNS: &[(&str, &str)] = &[
    ("_hs_robot_id", "VARCHAR"),
    ("_hs_session_id", "VARCHAR"),
    ("_hs_recording_id", "VARCHAR"),
    ("_hs_source_id", "VARCHAR"),
    ("_hs_source_sequence", "BIGINT"),
    ("_hs_source_time_us", "BIGINT"),
    ("_hs_segment_id", "BIGINT"),
    ("_hs_session_time_us", "BIGINT"),
    ("_hs_offset_us", "BIGINT"),
    ("_hs_alignment_method", "VARCHAR"),
    ("_hs_uncertainty_us", "BIGINT"),
    ("_hs_residual_us", "BIGINT"),
];
pub const MAX_SQL_BYTES: usize = 1024 * 1024;
#[derive(Debug, Clone, Copy, Serialize, serde::Deserialize, PartialEq)]
pub struct Limits {
    pub rows: usize,
    pub bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            rows: 10000,
            bytes: 16 * 1024 * 1024,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Column {
    pub name: String,
    pub logical_type: String,
    pub encoding: &'static str,
}
#[derive(Debug, Clone, Serialize)]
pub struct QueryResult {
    #[serde(skip_serializing)]
    pub history_save: Option<super::history::SaveStatus>,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Json>>,
    pub complete: bool,
    pub snapshot_id: String,
    pub run_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_reason: Option<Json>,
}
struct ReadOnly;
fn check_function(name: &ObjectName) -> ControlFlow<Error> {
    let name = name.to_string().to_ascii_lowercase().replace('"', "");
    // Closed capability list: no extension mutation helpers or dynamic SQL evaluators.
    let allowed = "count sum avg min max first last any_value arg_min arg_max median quantile quantile_cont quantile_disc stddev stddev_pop stddev_samp variance var_pop var_samp corr covar_pop covar_samp bool_and bool_or bit_and bit_or string_agg list array_agg row_number rank dense_rank percent_rank cume_dist ntile lag lead first_value last_value nth_value abs sign round floor ceil ceiling trunc sqrt cbrt pow power exp ln log log10 sin cos tan asin acos atan atan2 pi degrees radians greatest least coalesce ifnull nullif if concat concat_ws lower upper length char_length octet_length substring substr left right trim ltrim rtrim replace starts_with ends_with contains split_part string_split regexp_matches regexp_replace regexp_extract list_value list_extract list_length array_length list_sum list_avg list_min list_max list_sort list_reverse list_distinct list_contains list_concat list_slice list_position list_append list_prepend array_to_string range generate_series unnest encode decode hex unhex to_base64 from_base64 typeof isfinite isinf isnan";
    if allowed.split_whitespace().any(|v| v == name) {
        ControlFlow::Continue(())
    } else {
        ControlFlow::Break(Error::new(
            "read_only_violation",
            format!("Function {name} is outside the supported analytical capabilities"),
        ))
    }
}
impl Visitor for ReadOnly {
    type Break = Error;
    fn pre_visit_statement(&mut self, s: &Statement) -> ControlFlow<Error> {
        if matches!(s, Statement::Query(_)) {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(Error::new(
                "read_only_violation",
                "Only one analytical SELECT/WITH query is accepted",
            ))
        }
    }
    fn pre_visit_select(&mut self, s: &Select) -> ControlFlow<Error> {
        if s.into.is_some() {
            ControlFlow::Break(Error::new(
                "read_only_violation",
                "SELECT INTO is not allowed",
            ))
        } else {
            ControlFlow::Continue(())
        }
    }
    fn pre_visit_expr(&mut self, e: &Expr) -> ControlFlow<Error> {
        if let Expr::Function(f) = e {
            check_function(&f.name)
        } else {
            ControlFlow::Continue(())
        }
    }
    fn pre_visit_table_factor(&mut self, t: &TableFactor) -> ControlFlow<Error> {
        match t {
            TableFactor::Table {
                name,
                args: Some(_),
                ..
            }
            | TableFactor::Function { name, .. } => check_function(name),
            _ => ControlFlow::Continue(()),
        }
    }
}
pub fn validate(sql: &str) -> Result<()> {
    validated_statements(sql).map(|_| ())
}
fn validated_statements(sql: &str) -> Result<Vec<Statement>> {
    if sql.len() > MAX_SQL_BYTES {
        return Err(Error::new(
            "invalid_sql",
            "SQL exceeds the 1 MiB input limit",
        ));
    }
    let statements =
        Parser::parse_sql(&DuckDbDialect {}, sql).map_err(|e| Error::new("invalid_sql", e))?;
    if statements.len() != 1 {
        return Err(Error::new(
            "read_only_violation",
            "Exactly one analytical query is required",
        ));
    }
    if let ControlFlow::Break(e) = statements.visit(&mut ReadOnly) {
        return Err(e);
    }
    Ok(statements)
}
pub fn encode(value: Value) -> Result<Json> {
    Ok(match value {
        Value::Null => Json::Null,
        Value::Boolean(x) => json!(x),
        Value::TinyInt(x) => json!(x),
        Value::SmallInt(x) => json!(x),
        Value::Int(x) => json!(x),
        Value::UTinyInt(x) => json!(x),
        Value::USmallInt(x) => json!(x),
        Value::UInt(x) => json!(x),
        Value::BigInt(x) => json!(x.to_string()),
        Value::UBigInt(x) => json!(x.to_string()),
        Value::HugeInt(x) => json!(x.to_string()),
        Value::UHugeInt(x) => json!(x.to_string()),
        Value::Decimal(x) => json!(x.to_string()),
        Value::Text(x) => json!(x),
        Value::Blob(x) => json!(base64::engine::general_purpose::STANDARD.encode(x)),
        Value::Float(x) => float_json(x as f64),
        Value::Double(x) => float_json(x),
        Value::List(x) | Value::Array(x) => {
            Json::Array(x.into_iter().map(encode).collect::<Result<_>>()?)
        }
        _ => {
            return Err(Error::new(
                "unsupported_result_type",
                "Cast this output to a supported scalar or list type",
            ));
        }
    })
}
fn float_json(x: f64) -> Json {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Infinity")
    } else if x == f64::NEG_INFINITY {
        json!("-Infinity")
    } else {
        json!(x)
    }
}
pub struct Snapshot {
    pub(crate) conn: Connection,
    // Fields drop in declaration order: close DuckDB before deleting its spill files.
    _spill: tempfile::TempDir,
    _lifecycle: locking::Lock,
    pub snapshot_id: String,
    raw_views: RefCell<HashSet<String>>,
    analytical_views: RefCell<HashSet<String>>,
    readable_views: RefCell<HashSet<String>>,
    signal_views: RefCell<HashSet<String>>,
}

/// Direct observation scans avoid constructing the wide compatibility view.
#[derive(Default)]
pub struct ObservationFilter<'a> {
    pub source_id: Option<&'a str>,
    pub field_id: Option<&'a str>,
    /// Inclusive lower bound and exclusive upper bound, in original microseconds.
    pub time_range: Option<(i64, i64)>,
}

#[derive(Default)]
struct RawRelations(
    HashSet<String>,
    HashSet<String>,
    HashSet<String>,
    HashSet<String>,
);
impl Visitor for RawRelations {
    type Break = ();
    fn pre_visit_table_factor(&mut self, table: &TableFactor) -> ControlFlow<()> {
        if let TableFactor::Table {
            name, args: None, ..
        } = table
        {
            let parts: Option<Vec<_>> = name
                .0
                .iter()
                .map(|part| {
                    part.as_ident()
                        .map(|ident| ident.value.to_ascii_lowercase())
                })
                .collect();
            if let Some(parts) = parts {
                let relation = match parts.as_slice() {
                    [schema, relation]
                        if schema == "raw"
                            || schema == "analytical"
                            || schema == "signals"
                            || schema == "observations" =>
                    {
                        Some((schema, relation))
                    }
                    [catalog, schema, relation]
                        if catalog == "memory"
                            && (schema == "raw"
                                || schema == "analytical"
                                || schema == "signals"
                                || schema == "observations") =>
                    {
                        Some((schema, relation))
                    }
                    _ => None,
                };
                if let Some((schema, relation)) = relation {
                    if schema == "signals" {
                        self.3.insert(relation.clone());
                        return ControlFlow::Continue(());
                    }
                    if schema == "observations" {
                        self.2.insert(relation.clone());
                        return ControlFlow::Continue(());
                    }
                    if let Some(robot) = relation.strip_prefix("robot_") {
                        if schema == "analytical" {
                            self.1.insert(robot.to_owned());
                        } else {
                            self.0.insert(robot.to_owned());
                        }
                    }
                }
            }
        }
        ControlFlow::Continue(())
    }
}

fn generated_id(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}
impl Library {
    pub fn snapshot(&self, c: &Control) -> Result<Snapshot> {
        self.snapshot_with_memory(c, "2GB")
    }

    fn snapshot_with_memory(&self, c: &Control, memory_limit: &str) -> Result<Snapshot> {
        c.check()?;
        let lifecycle = self.lifecycle(c)?;
        // Declare before conn so initialization failures also close DuckDB first.
        let spill = tempfile::Builder::new()
            .prefix("hawk-scope-query-")
            .tempdir()?;
        let conn = self.connect_query(c, spill.path(), memory_limit)?;
        let watchdog = InterruptGuard::start(&conn, c)?;
        let result = (|| -> Result<String> {
            conn.execute_batch("BEGIN")?;
            c.check()?;
            let snapshot_id: String = conn.query_row(
                "SELECT CAST(modified_sequence AS VARCHAR) FROM catalog.library",
                [],
                |r| r.get(0),
            )?;
            c.check()?;
            conn.execute_batch("CREATE SCHEMA memory.raw; CREATE SCHEMA memory.analytical; CREATE SCHEMA memory.observations; CREATE SCHEMA memory.signals; SET search_path='lake.main,memory.observations,memory.signals,memory.raw,memory.analytical'")?;
            c.check()?;
            conn.execute_batch(&format!("SET allowed_directories=[{}]; SET enable_external_access=false; SET lock_configuration=true;",path_sql(&self.root.join("data"))))?;
            Ok(snapshot_id)
        })();
        drop(watchdog);
        let snapshot_id = c.check().and(result)?;
        Ok(Snapshot {
            raw_views: RefCell::new(HashSet::new()),
            analytical_views: RefCell::new(HashSet::new()),
            readable_views: RefCell::new(HashSet::new()),
            signal_views: RefCell::new(HashSet::new()),
            conn,
            _spill: spill,
            _lifecycle: lifecycle,
            snapshot_id,
        })
    }
    pub fn query(&self, sql: &str, limits: Limits, c: &Control) -> Result<QueryResult> {
        let started = std::time::Instant::now();
        let result = (|| {
            validate(sql)?;
            let snapshot = self.snapshot(c)?;
            #[cfg(all(test, feature = "desktop"))]
            test_gate::pause(&self.root, &snapshot.snapshot_id, c)?;
            snapshot.execute(sql, limits, c)
        })();
        crate::diagnostics::log(
            if result.is_ok() { "DEBUG" } else { "ERROR" },
            json!({
                "event": "query_finished", "elapsed_seconds": started.elapsed().as_secs_f64(),
                "rows": result.as_ref().ok().map(|r| r.rows.len()),
                "complete": result.as_ref().ok().map(|r| r.complete),
                "error_code": result.as_ref().err().map(|e| &e.code),
            })
            .to_string(),
        );
        result
    }
}
impl Snapshot {
    pub fn observations(
        &self,
        robot: &str,
        filter: ObservationFilter<'_>,
        limits: Limits,
        c: &Control,
    ) -> Result<QueryResult> {
        if !generated_id(robot) {
            return Err(Error::new("invalid_arguments", "Invalid robot identifier"));
        }
        let mut predicates = Vec::new();
        if let Some(source) = filter.source_id {
            predicates.push(format!("source_id={}", literal(source)));
        }
        if let Some(field) = filter.field_id {
            predicates.push(format!("field_id={}", literal(field)));
        }
        if let Some((start, end)) = filter.time_range {
            if start > end {
                return Err(Error::new(
                    "invalid_arguments",
                    "Time range ends before it starts",
                ));
            }
            predicates.push(format!("source_time_us>={start} AND source_time_us<{end}"));
        }
        let condition = if predicates.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", predicates.join(" AND "))
        };
        self.execute(&format!("SELECT * FROM lake.telemetry.robot_{robot}{condition} ORDER BY source_id,source_sequence"), limits, c)
    }

    fn prepare_raw_views(&self, statements: &[Statement], c: &Control) -> Result<()> {
        let mut requested = RawRelations::default();
        for statement in statements {
            let _ = statement.visit(&mut requested);
        }
        let mut readable = HashSet::new();
        for name in requested.2 {
            super::names::require(&self.conn)?;
            let bindings=self.conn.prepare("SELECT a.entity_id FROM catalog.name_aliases a JOIN catalog.robots r ON r.id=a.entity_id WHERE a.kind='robot' AND a.scope='' AND a.folded=?")?.query_map([&name],|r|r.get::<_,String>(0))?.collect::<std::result::Result<Vec<_>,_>>()?;
            if bindings.len() != 1 {
                return Err(Error::new(
                    "missing_entity",
                    "Readable relation no longer exists; refresh name discovery",
                ));
            }
            requested.0.insert(bindings[0].clone());
            readable.insert(bindings[0].clone());
        }
        for name in requested.3 {
            super::names::require(&self.conn)?;
            let bindings=self.conn.prepare("SELECT a.entity_id FROM catalog.name_aliases a JOIN catalog.robots r ON r.id=a.entity_id WHERE a.kind='robot' AND a.scope='' AND a.folded=?")?.query_map([&name],|r|r.get::<_,String>(0))?.collect::<std::result::Result<Vec<_>,_>>()?;
            if bindings.len() != 1 {
                return Err(Error::new(
                    "missing_entity",
                    "Readable relation no longer exists; refresh name discovery",
                ));
            }
            self.prepare_signal_view(&bindings[0], c)?;
        }
        for robot in requested.1 {
            self.prepare_analytical_view(&robot, c)?;
        }
        for robot in requested.0 {
            c.check()?;
            if self.raw_views.borrow().contains(&robot) {
                continue;
            }
            if !generated_id(&robot) {
                return Err(Error::new("invalid_sql", "Invalid raw robot relation"));
            }
            let exists: i64 = self.conn.query_row(
                "SELECT count(*) FROM catalog.robots WHERE id=?",
                [&robot],
                |row| row.get(0),
            )?;
            if exists != 1 {
                return Err(Error::new("missing_entity", "Robot does not exist"));
            }
            let started = Instant::now();
            let mut columns = String::new();
            {
                super::storage::validate_robot_raw_columns(&self.conn, &robot)?;
                let mut statement = self.conn.prepare("SELECT f.id,f.column_name,f.declared_type FROM catalog.fields f JOIN catalog.raw_columns o ON o.field_id=f.id AND o.robot_id=f.robot_id WHERE f.robot_id=? ORDER BY o.ordinal")?;
                let fields = statement
                    .query_map([&robot], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                        ))
                    })?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                for (field, alias, declared) in fields {
                    c.check()?;
                    if !generated_id(&field) || alias != format!("f_{field}") {
                        return Err(Error::new(
                            "invalid_catalog",
                            "Invalid generated field identifier",
                        ));
                    }
                    columns.push_str(&format!(
                        ",CASE WHEN t.field_id={} THEN t.{} END AS {alias}",
                        literal(&field),
                        payload_column(&declared)
                    ));
                }
            }
            self.conn.execute_batch(&format!("CREATE VIEW memory.raw.robot_{robot} AS SELECT s.robot_id AS _hs_robot_id,r.session_id AS _hs_session_id,s.recording_id AS _hs_recording_id,t.source_id AS _hs_source_id,t.source_sequence AS _hs_source_sequence,t.source_time_us AS _hs_source_time_us{columns} FROM lake.telemetry.robot_{robot} t JOIN lake.catalog.sources s ON s.id=t.source_id JOIN lake.catalog.recordings r ON r.id=s.recording_id"))?;
            self.raw_views.borrow_mut().insert(robot.clone());
            crate::diagnostics::log("DEBUG", json!({"event":"raw_view_created","robot_id":robot,"elapsed_seconds":started.elapsed().as_secs_f64()}).to_string());
        }
        for robot in readable {
            self.prepare_readable_view(&robot, c)?;
        }
        Ok(())
    }

    fn prepare_readable_view(&self, robot: &str, c: &Control) -> Result<()> {
        if self.readable_views.borrow().contains(robot) {
            return Ok(());
        }
        super::names::validate(&self.conn)?;
        let title = super::names::session_title_sql(&self.conn)?;
        let mut columns = String::new();
        for row in self.conn.prepare("SELECT f.column_name,a.name FROM catalog.fields f JOIN catalog.raw_columns o ON o.field_id=f.id AND o.robot_id=f.robot_id JOIN catalog.name_aliases a ON a.kind='field' AND a.entity_id=f.id AND a.scope=f.robot_id WHERE f.robot_id=? ORDER BY o.ordinal,a.name")?.query_map([robot],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))? {
            c.check()?;
            let (column,name)=row?;
            columns.push_str(&format!(",raw.{} AS {}",super::names::quote_identifier(&column),super::names::quote_identifier(&name)));
        }
        let projection = format!(
            "SELECT rb.stable_key AS robot_key,r.name AS robot_name,sb.stable_key AS session_key,{title} AS session_name,src.stable_key AS source_key,raw._hs_source_time_us AS source_time_us,raw._hs_source_sequence AS source_sequence{columns} FROM memory.raw.robot_{robot} raw JOIN lake.catalog.robots r ON r.id=raw._hs_robot_id JOIN lake.catalog.sessions s ON s.id=raw._hs_session_id JOIN lake.catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=r.id AND rb.scope='' JOIN lake.catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=s.id AND sb.scope=r.id JOIN lake.catalog.name_bindings src ON src.kind='source' AND src.entity_id=raw._hs_source_id AND src.scope=s.id"
        );
        let aliases = self
            .conn
            .prepare("SELECT name FROM catalog.name_aliases WHERE kind='robot' AND entity_id=?")?
            .query_map([robot], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for alias in aliases {
            c.check()?;
            self.conn.execute_batch(&format!(
                "CREATE VIEW memory.observations.{} AS {projection}",
                super::names::quote_identifier(&alias)
            ))?;
        }
        self.readable_views.borrow_mut().insert(robot.to_owned());
        Ok(())
    }

    fn prepare_signal_view(&self, robot: &str, c: &Control) -> Result<()> {
        if self.signal_views.borrow().contains(robot) {
            return Ok(());
        }
        super::names::validate(&self.conn)?;
        self.prepare_analytical_view(robot, c)?;
        let title = super::names::session_title_sql(&self.conn)?;
        let mut columns = String::new();
        for binding in super::names::analytical_bindings(&self.conn, robot, c)? {
            for name in std::iter::once(&binding.column).chain(binding.aliases.iter()) {
                for suffix in super::names::SUFFIXES {
                    columns.push_str(&format!(
                        ",raw.{} AS {}",
                        super::names::quote_identifier(&format!(
                            "{}{suffix}",
                            binding.legacy_column
                        )),
                        super::names::quote_identifier(&format!("{name}{suffix}"))
                    ));
                }
            }
        }
        let projection = format!(
            "SELECT rb.stable_key AS robot_key,r.name AS robot_name,sb.stable_key AS session_key,{title} AS session_name,src.stable_key AS source_key,raw._hs_source_time_us AS source_time_us,raw._hs_source_sequence AS source_sequence,raw._hs_session_time_us AS session_time_us{columns} FROM memory.analytical.robot_{robot} raw JOIN lake.catalog.robots r ON r.id=raw._hs_robot_id JOIN lake.catalog.sessions s ON s.id=raw._hs_session_id JOIN lake.catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=r.id AND rb.scope='' JOIN lake.catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=s.id AND sb.scope=r.id JOIN lake.catalog.name_bindings src ON src.kind='source' AND src.entity_id=raw._hs_source_id AND src.scope=s.id"
        );
        let aliases = self
            .conn
            .prepare("SELECT name FROM catalog.name_aliases WHERE kind='robot' AND entity_id=?")?
            .query_map([robot], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for alias in aliases {
            c.check()?;
            self.conn.execute_batch(&format!(
                "CREATE VIEW memory.signals.{} AS {projection}",
                super::names::quote_identifier(&alias)
            ))?;
        }
        self.signal_views.borrow_mut().insert(robot.to_owned());
        Ok(())
    }

    fn prepare_analytical_view(&self, robot: &str, c: &Control) -> Result<()> {
        if self.analytical_views.borrow().contains(robot) {
            return Ok(());
        }
        if !generated_id(robot) {
            return Err(Error::new(
                "invalid_sql",
                "Invalid analytical robot relation",
            ));
        }
        let exists: i64 = self.conn.query_row(
            "SELECT count(*) FROM catalog.robots WHERE id=?",
            [robot],
            |r| r.get(0),
        )?;
        if exists != 1 {
            return Err(Error::new("missing_entity", "Robot does not exist"));
        }
        super::storage::validate_robot_raw_columns(&self.conn, robot)?;
        let fields = self.conn.prepare("SELECT f.id,f.column_name,f.declared_type FROM catalog.fields f JOIN catalog.raw_columns o ON o.field_id=f.id AND o.robot_id=f.robot_id WHERE f.robot_id=? ORDER BY o.ordinal")?
            .query_map([robot], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))?
            .collect::<std::result::Result<Vec<_>,_>>()?;
        let mut joins = String::new();
        let mut projection = String::new();
        let mut bindings: Vec<(Vec<String>, String, Vec<String>)> = fields
            .into_iter()
            .map(|(field, alias, declared)| (vec![field], declared, vec![alias]))
            .collect();
        for signal in super::mappings::read_signals(&self.conn, Some(robot))? {
            let declared = self.conn.query_row(
                "SELECT declared_type FROM catalog.fields WHERE id=?",
                [&signal.field_ids[0]],
                |r| r.get(0),
            )?;
            let names = std::iter::once(signal.name).chain(signal.aliases).collect();
            bindings.push((signal.field_ids, declared, names));
        }
        for (index, (fields, declared, names)) in bindings.into_iter().enumerate() {
            c.check()?;
            let ids = fields
                .iter()
                .map(|f| literal(f))
                .collect::<Vec<_>>()
                .join(",");
            let payload = payload_column(&declared);
            // A source's sequence resolves its own ties. Different sources at the
            // latest external time remain competing observations, never UUID ordered.
            joins.push_str(&format!(" LEFT JOIN LATERAL (
                SELECT CASE WHEN count(*)=1 THEN first(observation) END AS observation FROM (
                    SELECT struct_pack(value := p.{payload}, field := p.field_id, source := p.source_id, seq := p.source_sequence, time := p.source_time_us, aligned := p.session_time) AS observation,
                        dense_rank() OVER (ORDER BY coalesce(p.session_time,p.source_time_us) DESC) AS latest
                    FROM events p WHERE p.field_id IN ({ids}) AND p.session_id=e.session_id AND (
                        (p.source_id=e.source_id AND p.segment_id=e.segment_id AND p.source_sequence<=e.source_sequence) OR
                        (p.source_id<>e.source_id AND p.session_time IS NOT NULL AND e.session_time IS NOT NULL
                         AND p.method IN ('source_reference','clock_anchor','state_transitions') AND e.method IN ('source_reference','clock_anchor','state_transitions')
                         AND p.session_time<e.session_time
                         AND e.session_time BETWEEN greatest(p.interval_start,e.interval_start) AND least(p.interval_end,e.interval_end)
                         AND p.session_time>=greatest(p.interval_start,e.interval_start)))
                    QUALIFY row_number() OVER (PARTITION BY p.source_id,p.segment_id ORDER BY p.source_sequence DESC)=1
                ) candidates WHERE latest=1
            ) carried_{index} ON true"));
            for name in names {
                for (member, suffix) in [
                    ("value", ""),
                    ("field", "_origin_field_id"),
                    ("source", "_origin_source_id"),
                    ("seq", "_origin_sequence"),
                    ("time", "_origin_time_us"),
                    ("aligned", "_origin_session_time_us"),
                ] {
                    // Retain the old generated field columns and add full provenance.
                    projection.push_str(&format!(
                        ",carried_{index}.observation.{member} AS {}",
                        super::mappings::quote_name(&format!("{name}{suffix}"))
                    ));
                }
            }
        }
        self.conn.execute_batch(&format!("CREATE VIEW memory.analytical.robot_{robot} AS
            WITH ordered AS (
                SELECT t.*,s.robot_id,r.session_id,s.recording_id,
                    CASE WHEN t.source_time_us < lag(t.source_time_us) OVER (PARTITION BY t.source_id ORDER BY t.source_sequence) THEN 1 ELSE 0 END AS reset
                FROM lake.telemetry.robot_{robot} t JOIN lake.catalog.sources s ON s.id=t.source_id
                JOIN lake.catalog.recordings r ON r.id=s.recording_id
                WHERE (s.decoder={} AND s.format_version=256) OR (s.decoder={} AND s.format_version=19)
            ), segmented AS (
                SELECT *,CAST(sum(reset) OVER (PARTITION BY source_id ORDER BY source_sequence ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS BIGINT) AS segment_id FROM ordered
            ), events AS (
                SELECT t.*,a.offset_us,a.method,a.residual_us,a.uncertainty_us,
                    t.source_time_us+a.offset_us AS session_time,
                    g.start_time_us+a.offset_us AS interval_start,g.end_time_us+a.offset_us AS interval_end
                FROM segmented t LEFT JOIN lake.catalog.source_segments g ON g.source_id=t.source_id AND g.segment_id=t.segment_id
                LEFT JOIN lake.catalog.alignments a ON a.source_id=g.source_id AND a.segment_id=g.segment_id AND a.session_id=t.session_id AND a.start_time_us=g.start_time_us AND a.end_time_us=g.end_time_us
            ) SELECT e.robot_id AS _hs_robot_id,e.session_id AS _hs_session_id,e.recording_id AS _hs_recording_id,e.source_id AS _hs_source_id,e.source_sequence AS _hs_source_sequence,e.source_time_us AS _hs_source_time_us,
                e.segment_id AS _hs_segment_id,e.session_time AS _hs_session_time_us,e.offset_us AS _hs_offset_us,
                e.method AS _hs_alignment_method,e.uncertainty_us AS _hs_uncertainty_us,e.residual_us AS _hs_residual_us{projection}
                FROM events e {joins}",literal(super::import::DECODER),literal(super::import::HOOT_DECODER)))?;
        self.analytical_views.borrow_mut().insert(robot.to_owned());
        Ok(())
    }

    pub fn signals(
        &self,
        robot: Option<&str>,
        c: &Control,
    ) -> Result<Vec<super::mappings::Signal>> {
        let interrupt = InterruptGuard::start(&self.conn, c)?;
        let result = (|| {
            if let Some(robot) = robot {
                let count: i64 = self.conn.query_row(
                    "SELECT count(*) FROM catalog.robots WHERE id=?",
                    [robot],
                    |r| r.get(0),
                )?;
                if count != 1 {
                    return Err(Error::new("missing_entity", "Robot does not exist"));
                }
            }
            super::mappings::read_signals(&self.conn, robot)
        })();
        drop(interrupt);
        c.check().and(result)
    }

    pub fn execute(&self, sql: &str, limits: Limits, c: &Control) -> Result<QueryResult> {
        self.execute_identified(sql, limits, c, id())
    }
    pub(crate) fn execute_identified(
        &self,
        sql: &str,
        limits: Limits,
        c: &Control,
        run_id: String,
    ) -> Result<QueryResult> {
        let statements = validated_statements(sql)?;
        c.check()?;
        if limits.rows == 0
            || limits.rows > 1_000_000
            || limits.bytes < 1024
            || limits.bytes > 64 * 1024 * 1024
        {
            return Err(Error::new(
                "invalid_arguments",
                "Rows must be 1–1000000 and bytes 1024–67108864",
            ));
        }
        let watchdog = InterruptGuard::start(&self.conn, c)?;
        let result = (|| -> Result<QueryResult> {
            self.prepare_raw_views(&statements, c)?;
            let mut stmt = self
                .conn
                .prepare(sql)
                .map_err(|e| Error::new("invalid_sql", e))?;
            // duckdb-rs 1.20000.1: stream_arrow executes the statement with
            // duckdb_execute_prepared_streaming. Dropping its unconsumed handle
            // leaves the result on Statement; raw_query only creates Rows over
            // that result, without execution or Arrow column-name rewriting.
            drop(stmt.stream_arrow([])?);
            let mut cursor = stmt.raw_query();
            let statement = cursor.as_ref().unwrap();
            let columns = (0..statement.column_count())
                .map(|i| {
                    let logical_type = logical_name(&statement.column_logical_type(i));
                    let encoding = if logical_type.contains("BIGINT")
                        || logical_type.contains("HUGEINT")
                        || logical_type.contains("DECIMAL")
                    {
                        "decimal-string"
                    } else if logical_type.contains("BLOB") {
                        "base64"
                    } else {
                        "json"
                    };
                    Column {
                        name: statement.column_name(i).unwrap().clone(),
                        logical_type,
                        encoding,
                    }
                })
                .collect::<Vec<_>>();
            // duckdb-rs documents lost child metadata for nested UHUGEINT.
            // Fail explicitly instead of emitting a signed/wrapped list value.
            if columns.iter().any(|c| {
                c.logical_type.contains("ARRAY")
                    || (c.logical_type.contains("UHUGEINT") && c.logical_type.ends_with("[]"))
            }) {
                return Err(Error::new(
                    "unsupported_result_type",
                    "Fixed-size ARRAY and nested UHUGEINT results are not supported losslessly; cast to a LIST of supported values or VARCHAR",
                ));
            }
            let mut output = QueryResult {
                history_save: None,
                columns,
                rows: Vec::new(),
                complete: true,
                snapshot_id: self.snapshot_id.clone(),
                run_id: run_id.clone(),
                limit_reason: None,
            };
            let serialized_size = |value: &QueryResult| -> Result<usize> {
                Ok(serde_json::to_vec(value)
                    .map_err(|e| Error::new("serialization", e))?
                    .len())
            };
            // Reserve the larger metadata shape so adding a truncation reason
            // cannot make the returned QueryResult exceed its byte budget.
            let mut size = serialized_size(&output)?;
            output.complete = false;
            for reason in [
                json!({"kind":"rows","limit":limits.rows}),
                json!({"kind":"bytes","limit":limits.bytes}),
            ] {
                output.limit_reason = Some(reason);
                size = size.max(serialized_size(&output)?);
            }
            output.complete = true;
            output.limit_reason = None;
            if size > limits.bytes {
                return Err(Error::new(
                    "result_limit",
                    "Query result metadata exceeds byte limit",
                ));
            }
            while let Some(row) = cursor.next()? {
                c.check()?;
                if output.rows.len() == limits.rows {
                    output.limit_reason = Some(json!({"kind":"rows","limit":limits.rows}));
                    break;
                }
                let values = (0..output.columns.len())
                    .map(|i| encode(row.get::<_, Value>(i)?))
                    .collect::<Result<Vec<_>>>()?;
                let bytes = serde_json::to_vec(&values)
                    .map_err(|e| Error::new("serialization", e))?
                    .len()
                    + usize::from(!output.rows.is_empty());
                if size + bytes > limits.bytes {
                    output.limit_reason = Some(json!({"kind":"bytes","limit":limits.bytes}));
                    break;
                }
                size += bytes;
                output.rows.push(values);
            }
            output.complete = output.limit_reason.is_none();
            Ok(output)
        })();
        drop(watchdog);
        let result = c.check().and(result);
        result.map_err(|mut e| {
            e.details = Some(json!({"run_id":run_id,"snapshot_id":self.snapshot_id}));
            e
        })
    }
}
impl Drop for Snapshot {
    fn drop(&mut self) {
        let _ = self.conn.execute_batch("ROLLBACK");
    }
}

fn logical_name(t: &duckdb::core::LogicalTypeHandle) -> String {
    use duckdb::core::LogicalTypeId;
    match t.id() {
        LogicalTypeId::List => format!("{}[]", logical_name(&t.child(0))),
        LogicalTypeId::Decimal => format!("DECIMAL({},{})", t.decimal_width(), t.decimal_scale()),
        other => format!("{other:?}").to_uppercase(),
    }
}

#[cfg(test)]
use crate::core as interpretation_core;
#[cfg(test)]
#[path = "../../tests/common/interpretation_fixture.rs"]
mod registration_fixture;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_signal_registration_measurements() {
        // Bounded metadata/telemetry fixtures: enough to compare registration growth,
        // not a throughput benchmark or a production latency assertion.
        for (shape, sessions, width, robots) in [
            ("one", 1, 2, 1),
            ("several", 3, 2, 1),
            ("wide", 1, 12, 1),
            ("many_robots", 1, 2, 8),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let library = Library::open(temp.path()).unwrap();
            let c = Control::new(Duration::from_secs(30));
            let mut ids = Vec::new();
            for index in 0..robots {
                ids.push(
                    library
                        .create_robot(&format!("Robot {index}"), 2026, None, &c)
                        .unwrap(),
                );
            }
            let robot = &ids[0];
            for (index, unrelated) in ids.iter().enumerate().skip(1) {
                let path = temp.path().join(format!("unrelated{index}.wpilog"));
                registration_fixture::integers(
                    &path,
                    &[(1, 10, index as i64), (2, 20, index as i64 + 1)],
                );
                registration_fixture::import(
                    &library,
                    &path,
                    unrelated,
                    super::super::import::ImportDestination::CreateSession {
                        label: "Unrelated".into(),
                    },
                );
            }
            let mut first = String::new();
            for session in 0..sessions {
                let path = temp.path().join(format!("sample{session}.wpilog"));
                let names = (0..width).map(|i| format!("Value {i}")).collect::<Vec<_>>();
                let fields = names
                    .iter()
                    .map(|n| (n.as_str(), "int64"))
                    .collect::<Vec<_>>();
                let observations = (0..width)
                    .map(|i| {
                        (
                            (i + 1) as u32,
                            (i + session * 100) as u64,
                            (i as i64).to_le_bytes().to_vec(),
                        )
                    })
                    .collect::<Vec<_>>();
                registration_fixture::write(&path, &fields, &observations);
                let source = registration_fixture::import(
                    &library,
                    &path,
                    robot,
                    super::super::import::ImportDestination::CreateSession {
                        label: format!("Session {session}"),
                    },
                );
                if first.is_empty() {
                    first = registration_fixture::field(&library, &source, "Value 0")[2..].into();
                }
            }
            {
                let c = Control::new(Duration::from_secs(30));
                let conn = library.connect(false, &c).unwrap();
                conn.execute_batch("BEGIN").unwrap();
                // A metadata-conflicting mapping from an older library must retain
                // its legacy spelling while exposing the qualified public spelling.
                conn.execute_batch(&format!("INSERT INTO catalog.signals VALUES ('00000000000000000000000000000001','{robot}','session_key',1,true); INSERT INTO catalog.signal_fields VALUES ('00000000000000000000000000000001','{first}');")).unwrap();
                super::super::names::publish(&conn, &c).unwrap();
                conn.execute_batch("COMMIT").unwrap();
            }
            let mut expected = None;
            for readable in [false, true] {
                let c = Control::new(Duration::from_secs(30));
                let snapshot = library.snapshot(&c).unwrap();
                let sql = if readable {
                    "SELECT source_sequence, \"signal:session_key\" FROM signals.robot_0 ORDER BY source_sequence, \"signal:session_key\" NULLS LAST".to_owned()
                } else {
                    format!(
                        "SELECT _hs_source_sequence,session_key FROM analytical.robot_{robot} ORDER BY _hs_source_sequence,session_key NULLS LAST"
                    )
                };
                let preparation_control = Control::new(Duration::from_secs(30));
                let preparation_interrupt =
                    InterruptGuard::start(&snapshot.conn, &preparation_control).unwrap();
                let start = Instant::now();
                snapshot
                    .prepare_raw_views(&validated_statements(&sql).unwrap(), &preparation_control)
                    .unwrap();
                let preparation = start.elapsed();
                drop(preparation_interrupt);
                preparation_control.check().unwrap();
                assert_eq!(snapshot.analytical_views.borrow().len(), 1);
                assert_eq!(snapshot.signal_views.borrow().len(), usize::from(readable));
                assert!(snapshot.raw_views.borrow().is_empty());
                assert!(snapshot.readable_views.borrow().is_empty());
                for unrelated in ids.iter().skip(1) {
                    assert!(!snapshot.analytical_views.borrow().contains(unrelated));
                    assert!(!snapshot.signal_views.borrow().contains(unrelated));
                }
                let planning_control = Control::new(Duration::from_secs(30));
                let planning_interrupt =
                    InterruptGuard::start(&snapshot.conn, &planning_control).unwrap();
                let start = Instant::now();
                let statement = snapshot.conn.prepare(&sql).unwrap();
                let planning = start.elapsed();
                drop(statement);
                drop(planning_interrupt);
                planning_control.check().unwrap();
                let before: i64 = snapshot
                    .conn
                    .query_row(
                        "SELECT coalesce(sum(memory_usage_bytes),0)::BIGINT FROM duckdb_memory()",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap();
                let start = Instant::now();
                let rows = snapshot
                    .execute(
                        &sql,
                        Limits::default(),
                        &Control::new(Duration::from_secs(30)),
                    )
                    .unwrap()
                    .rows;
                let execution = start.elapsed();
                let after: i64 = snapshot
                    .conn
                    .query_row(
                        "SELECT coalesce(sum(memory_usage_bytes),0)::BIGINT FROM duckdb_memory()",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap();
                assert_eq!(rows.len(), (sessions * width) as usize);
                if let Some(expected) = &expected {
                    assert_eq!(&rows, expected);
                } else {
                    expected = Some(rows);
                }
                let profile_control = Control::new(Duration::from_secs(30));
                let profile_interrupt =
                    InterruptGuard::start(&snapshot.conn, &profile_control).unwrap();
                let explain = snapshot
                    .conn
                    .prepare(&format!("EXPLAIN (ANALYZE, FORMAT JSON) {sql}"))
                    .unwrap()
                    .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                    .unwrap()
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .unwrap();
                drop(profile_interrupt);
                profile_control.check().unwrap();
                println!(
                    "MEASUREMENT shape={shape} sessions={sessions} fields={} robots={robots} observations={} readable={readable} preparation_us={} planning_us={} execution_us={} retained_memory_before={before} retained_memory_after={after} peak_memory=see_profile_if_reported scan_volume=profile_operator_rows_scanned",
                    sessions * width,
                    sessions * width,
                    preparation.as_micros(),
                    planning.as_micros(),
                    execution.as_micros()
                );
                println!(
                    "EXPLAIN_ANALYZE {shape} readable={readable} {}",
                    explain[0].1
                );
            }
            if shape == "one" {
                let conn = library
                    .connect(false, &Control::new(Duration::from_secs(30)))
                    .unwrap();
                conn.execute_batch("BEGIN; UPDATE catalog.sources SET decoder='unsupported'; DELETE FROM catalog.session_references; DELETE FROM catalog.alignment_settings; DELETE FROM catalog.alignments; DELETE FROM catalog.source_segments; COMMIT")
                    .unwrap();
                drop(conn);
                let c = Control::new(Duration::from_secs(30));
                assert_eq!(
                    library
                        .query(
                            "SELECT count(*) FROM signals.robot_0",
                            Limits::default(),
                            &c
                        )
                        .unwrap()
                        .rows,
                    vec![vec![json!("0")]]
                );
                assert_eq!(
                    library
                        .query(
                            "SELECT count(*) FROM observations.robot_0",
                            Limits::default(),
                            &c
                        )
                        .unwrap()
                        .rows,
                    vec![vec![json!("2")]]
                );
            }
        }
    }

    #[test]
    fn query_spill_is_bounded_isolated_and_cleaned() {
        let directory = tempfile::tempdir().unwrap();
        let library = Library::open(directory.path()).unwrap();
        let c = Control::new(Duration::from_secs(30));
        library.create_robot("Spill", 2026, None, &c).unwrap();
        let snapshot = library.snapshot_with_memory(&c, "128MiB").unwrap();
        let sibling = library.snapshot(&c).unwrap();
        let path = snapshot._spill.path().to_owned();
        assert_ne!(path, sibling._spill.path());
        let budget: String = snapshot
            .conn
            .query_row(
                "SELECT current_setting('max_temp_directory_size')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(budget, "10.0 GiB");
        // DuckDB may release spill files before handing the first batch back.
        // Observe the private directory during execution, not only afterward.
        std::thread::scope(|scope| {
            let (finished, receiver) = std::sync::mpsc::channel::<()>();
            let observed_path = &path;
            let observer = scope.spawn(move || {
                let mut peak = 0;
                while matches!(
                    receiver.recv_timeout(Duration::from_millis(1)),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                ) {
                    let files = std::fs::read_dir(observed_path)
                        .unwrap()
                        .filter_map(|entry| entry.ok())
                        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "tmp"))
                        .count();
                    peak = peak.max(files);
                }
                peak
            });
            let result = (|| -> duckdb::Result<bool> {
                let mut statement = snapshot.conn.prepare(
                    "SELECT i, md5(CAST(i AS VARCHAR)) || md5(CAST(i+1 AS VARCHAR)) || md5(CAST(i+2 AS VARCHAR)) || md5(CAST(i+3 AS VARCHAR)) AS payload FROM range(2000000) r(i) ORDER BY payload"
                )?;
                let mut stream = statement.stream_arrow([])?;
                Ok(stream.next().transpose()?.is_some())
            })();
            drop(finished);
            let spilled = observer.join().unwrap();
            assert!(result.unwrap());
            assert!(spilled > 0, "query must actually spill to disk");
        });
        assert_eq!(
            snapshot
                .execute(
                    "COPY (SELECT 1) TO 'forbidden.csv'",
                    Limits::default(),
                    &Control::new(Duration::from_secs(5))
                )
                .unwrap_err()
                .code,
            "read_only_violation"
        );
        drop(snapshot);
        assert!(!path.exists());
        assert!(sibling._spill.path().exists());
        let sibling_path = sibling._spill.path().to_owned();
        assert_eq!(
            sibling
                .execute(
                    "SELECT 1 / CAST('bad' AS INTEGER)",
                    Limits::default(),
                    &Control::new(Duration::from_secs(5))
                )
                .unwrap_err()
                .code,
            "database"
        );
        drop(sibling);
        assert!(!sibling_path.exists());
    }

    #[test]
    fn raw_relation_discovery_uses_relations_not_strings() {
        let mut relations = RawRelations::default();
        let statements = validated_statements("WITH x AS (SELECT * FROM \"memory\".\"raw\".\"robot_abc\") SELECT 'raw.robot_fake' FROM x JOIN raw.robot_def d ON true").unwrap();
        let _ = statements.visit(&mut relations);
        assert_eq!(relations.0, HashSet::from(["abc".into(), "def".into()]));
    }

    #[test]
    fn analytical_carry_preserves_nested_null_payloads() {
        let directory = tempfile::tempdir().unwrap();
        let library = Library::open(directory.path()).unwrap();
        let c = Control::new(Duration::from_secs(30));
        let robot = library.create_robot("Nested", 2026, None, &c).unwrap();
        let source = id();
        let array = id();
        let integer = id();
        let decoder = super::super::import::DECODER;
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch(&format!("BEGIN;
            INSERT INTO catalog.sessions VALUES ('session','{robot}','practice',NULL,NULL,NULL,'Nested',1);
            INSERT INTO catalog.recordings VALUES ('recording','session','source','unknown');
            INSERT INTO catalog.sources VALUES ('{source}','{robot}','recording','hash',0,'retained','original','{decoder}',256,1,1,'token',2);
            INSERT INTO catalog.fields VALUES ('{array}','{robot}','{source}',1,0,'array','double[]','f_{array}',''),('{integer}','{robot}','{source}',2,0,'integer','int64','f_{integer}','');
            INSERT INTO catalog.raw_columns VALUES ('{array}','{robot}',0),('{integer}','{robot}',1);
            INSERT INTO telemetry.robot_{robot} (source_id,field_id,source_sequence,source_time_us,value_double_list,value_bigint) VALUES ('{source}','{array}',0,10,[NULL,2.5],NULL),('{source}','{integer}',1,20,NULL,7);")).unwrap();
        super::super::alignment::recompute(&conn, "session", &c).unwrap();
        super::super::names::publish(&conn, &c).unwrap();
        conn.execute_batch("COMMIT").unwrap();
        drop(conn);
        let result=library.query(&format!("SELECT f_{array},f_{array}_origin_sequence,f_{array}_origin_time_us FROM memory.analytical.robot_{robot} WHERE _hs_source_sequence=1"),Limits::default(),&c).unwrap();
        assert_eq!(
            result.rows,
            vec![vec![json!([null, 2.5]), json!("0"), json!("10")]]
        );
    }

    #[test]
    fn payload_width_stays_constant_across_distinct_source_schemas() {
        let temp = tempfile::tempdir().unwrap();
        let library = Library::open(temp.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Growth", 2026, None, &c).unwrap();
        let mut sql = String::from(
            "BEGIN; INSERT INTO catalog.recordings VALUES ('recording','session','source','unaligned');",
        );
        let mut fields = Vec::new();
        for sequence in 0..10 {
            let source = format!("{:032x}", 100 - sequence);
            let field = id();
            sql.push_str(&format!("INSERT INTO catalog.sources VALUES ('{source}','{robot}','recording','hash-{sequence}',0,'retained','original','decoder',1,1,{sequence},'token-{sequence}',1);
                INSERT INTO catalog.fields VALUES ('{field}','{robot}','{source}',1,0,'Field {sequence}','double','f_{field}','');
                INSERT INTO catalog.raw_columns VALUES ('{field}','{robot}',{sequence});
                INSERT INTO telemetry.robot_{robot} (source_id,field_id,source_sequence,source_time_us,value_double) VALUES ('{source}','{field}',0,7,{sequence}.5);"));
            fields.push(field);
        }
        sql.push_str(&format!("INSERT INTO catalog.sessions VALUES ('session','{robot}','practice',NULL,NULL,NULL,'Growth',1);"));
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch(&sql).unwrap();
        super::super::names::publish(&conn, &c).unwrap();
        conn.execute_batch("COMMIT").unwrap();
        drop(conn);
        let snapshot = library.snapshot(&c).unwrap();
        let limits = Limits::default();
        let width = snapshot.execute(&format!("SELECT count(*) FROM information_schema.columns WHERE table_catalog='lake' AND table_schema='telemetry' AND table_name='robot_{robot}'"), limits, &c).unwrap();
        assert_eq!(width.rows[0][0], "15");
        assert!(snapshot.raw_views.borrow().is_empty());
        let result = snapshot
            .execute(
                &format!(
                    "SELECT f_{},f_{} FROM memory.raw.robot_{robot}",
                    fields[0], fields[9]
                ),
                limits,
                &c,
            )
            .unwrap();
        assert_eq!(result.rows.len(), 10);
        assert_eq!(
            result.rows.iter().filter(|row| !row[0].is_null()).count(),
            1
        );
        assert_eq!(
            result.rows.iter().filter(|row| !row[1].is_null()).count(),
            1
        );
        let full = snapshot
            .execute(
                &format!("SELECT * FROM memory.raw.robot_{robot}"),
                limits,
                &c,
            )
            .unwrap();
        assert_eq!(full.columns.len(), 16);
        assert_eq!(
            full.columns
                .iter()
                .skip(6)
                .map(|c| c.name.clone())
                .collect::<Vec<_>>(),
            fields.iter().map(|f| format!("f_{f}")).collect::<Vec<_>>()
        );
    }

    #[test]
    fn payload_raw_views_are_lazy_and_preserve_sparse_rows_and_held_snapshot() {
        let temp = tempfile::tempdir().unwrap();
        let library = Library::open(temp.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Payload", 2026, None, &c).unwrap();
        let other = library.create_robot("Unrelated", 2026, None, &c).unwrap();
        let integer = id();
        let list = id();
        let source = id();
        {
            let conn = library.connect(false, &c).unwrap();
            conn.execute_batch(&format!("BEGIN;
                INSERT INTO catalog.recordings VALUES ('recording','session','source','unaligned');
                INSERT INTO catalog.sources VALUES ('{source}','{robot}','recording','hash',0,'retained','original','decoder',1,1,1,'token',4);
                INSERT INTO catalog.fields VALUES ('{integer}','{robot}','{source}',1,0,'Integer','int64','f_{integer}',''),('{list}','{robot}','{source}',2,1,'List','double[]','f_{list}','');
                INSERT INTO catalog.raw_columns VALUES ('{integer}','{robot}',0),('{list}','{robot}',1);
                INSERT INTO telemetry.robot_{robot} (source_id,field_id,source_sequence,source_time_us,value_bigint,value_double_list) VALUES
                ('{source}','{integer}',0,7,9007199254740993,NULL),
                ('{source}','{list}',1,7,NULL,[]),
                ('{source}','{integer}',2,7,9007199254740993,NULL),
                ('{source}','{list}',3,8,NULL,[1.25,2.5]); INSERT INTO catalog.sessions VALUES ('session','{robot}','practice',NULL,NULL,NULL,'Payload',1);")).unwrap();
            super::super::names::publish(&conn, &c).unwrap();
            conn.execute_batch("COMMIT").unwrap();
        }
        let snapshot = library.snapshot(&c).unwrap();
        let limits = Limits::default();
        let views = || {
            snapshot.execute("SELECT table_name FROM information_schema.views WHERE table_catalog='memory' AND table_schema='raw'", limits, &c).unwrap()
        };
        assert!(views().rows.is_empty());
        let result = snapshot.execute(&format!("SELECT f_{integer},f_{list},_hs_source_sequence FROM memory.raw.robot_{robot} ORDER BY _hs_source_sequence"), limits, &c).unwrap();
        assert_eq!(result.rows.len(), 4);
        assert_eq!(
            result.rows[0],
            vec![json!("9007199254740993"), Json::Null, json!("0")]
        );
        assert_eq!(result.rows[1], vec![Json::Null, json!([]), json!("1")]);
        assert_eq!(result.rows[2][0], result.rows[0][0]);
        assert_eq!(result.rows[3][1], json!([1.25, 2.5]));
        assert_eq!(views().rows, vec![vec![json!(format!("robot_{robot}"))]]);
        assert!(!snapshot.raw_views.borrow().contains(&other));
        let counts = snapshot
            .execute(
                &format!(
                    "SELECT count(*),count(f_{integer}),count(f_{list}) FROM memory.raw.robot_{robot}"
                ),
                limits,
                &c,
            )
            .unwrap();
        assert_eq!(counts.rows[0], vec![json!("4"), json!("2"), json!("2")]);
        let nulls = snapshot
            .execute(
                &format!("SELECT count(*) FROM memory.raw.robot_{robot} WHERE f_{integer} IS NULL"),
                limits,
                &c,
            )
            .unwrap();
        assert_eq!(nulls.rows[0][0], "2");
        let filtered = snapshot.execute(&format!("SELECT f_{integer},row_number() OVER (ORDER BY _hs_source_sequence) FROM memory.raw.robot_{robot} WHERE f_{integer} IS NOT NULL"), limits, &c).unwrap();
        assert_eq!(filtered.rows.len(), 2);
        let direct = snapshot
            .observations(
                &robot,
                ObservationFilter {
                    field_id: Some(&list),
                    time_range: Some((7, 8)),
                    ..Default::default()
                },
                limits,
                &c,
            )
            .unwrap();
        assert_eq!(direct.rows.len(), 1);
        assert_eq!(direct.columns.len(), 15);
        let fields = library.discover("fields", Some(&robot), &c).unwrap();
        assert_eq!(fields.rows.len(), 2);
        {
            let conn = library.connect(false, &c).unwrap();
            conn.execute_batch(&format!(
                "DELETE FROM telemetry.robot_{robot} WHERE source_id='{source}'"
            ))
            .unwrap();
        }
        assert_eq!(
            snapshot
                .execute(
                    &format!("SELECT count(*) FROM memory.raw.robot_{robot}"),
                    limits,
                    &c
                )
                .unwrap()
                .rows[0][0],
            "4"
        );
        assert_eq!(
            library
                .query(
                    &format!("SELECT count(*) FROM memory.raw.robot_{robot}"),
                    limits,
                    &c
                )
                .unwrap()
                .rows[0][0],
            "0"
        );
    }
}

// A one-shot, library-scoped rendezvous. Compiled only into unit-test builds;
// no environment switches, process-global query behavior, or production delays.
#[cfg(all(test, feature = "desktop"))]
pub(crate) mod test_gate {
    use super::*;
    use std::sync::{Mutex, OnceLock, mpsc};
    type Entry = (mpsc::Sender<String>, mpsc::Receiver<()>);
    static GATES: OnceLock<Mutex<std::collections::HashMap<PathBuf, Entry>>> = OnceLock::new();
    pub struct Gate {
        pinned: mpsc::Receiver<String>,
        release: mpsc::Sender<()>,
    }
    impl Gate {
        pub fn install(root: &Path) -> Self {
            let (tx, pinned) = mpsc::channel();
            let (release, rx) = mpsc::channel();
            assert!(
                GATES
                    .get_or_init(Default::default)
                    .lock()
                    .unwrap()
                    .insert(root.to_owned(), (tx, rx))
                    .is_none()
            );
            Self { pinned, release }
        }
        pub fn pinned(&self) -> String {
            self.pinned
                .recv_timeout(Duration::from_secs(30))
                .expect("query did not pin")
        }
        pub fn release(&self) {
            let _ = self.release.send(());
        }
    }
    impl Drop for Gate {
        fn drop(&mut self) {
            self.release();
        }
    }
    pub fn pause(root: &Path, snapshot: &str, c: &Control) -> Result<()> {
        let entry = GATES
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .remove(root);
        if let Some((pinned, release)) = entry {
            pinned.send(snapshot.into()).unwrap();
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                c.check()?;
                assert!(
                    Instant::now() < deadline,
                    "query test gate exceeded 30 seconds"
                );
                match release.recv_timeout(Duration::from_millis(10)) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        }
        c.check()
    }
}

#[cfg(test)]
#[test]
fn lifecycle_blocked_reader_cancels_and_releases_handles() {
    let directory = tempfile::tempdir().unwrap();
    let lib = Library::open(directory.path()).unwrap();
    let control = || Control::new(Duration::from_secs(30));
    let lock =
        locking::Lock::acquire(directory.path(), "lifecycle.lock", true, &control()).unwrap();
    let waiting = locking::test_wait::observe(directory.path());
    let c = control();
    let worker_control = c.clone();
    let (done, result) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        done.send(lib.query("SELECT 1", Limits::default(), &worker_control))
            .unwrap();
    });
    waiting.recv_timeout(Duration::from_secs(30)).unwrap();
    c.cancel();
    assert_eq!(
        result
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap_err()
            .code,
        "cancelled"
    );
    worker.join().unwrap();
    drop(lock);
    let _exclusive =
        locking::Lock::acquire(directory.path(), "lifecycle.lock", true, &control()).unwrap();
}
