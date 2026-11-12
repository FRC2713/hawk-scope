use super::*;
use base64::Engine;
use duckdb::{Connection, types::Value};
use serde_json::{Value as Json, json};
use sqlparser::{
    ast::{Expr, ObjectName, Select, Statement, TableFactor, Visit, Visitor},
    dialect::DuckDbDialect,
    parser::Parser,
};
use std::ops::ControlFlow;
pub const MAX_SQL_BYTES: usize = 1024 * 1024;
#[derive(Clone, Copy)]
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
    Ok(())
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
    conn: Connection,
    _lifecycle: locking::Lock,
    pub snapshot_id: String,
}
impl Library {
    pub fn snapshot(&self, c: &Control) -> Result<Snapshot> {
        let lifecycle = self.lifecycle(c)?;
        c.check()?;
        let conn = self.connect(true, c)?;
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
            let mut stmt = conn.prepare("SELECT id FROM catalog.robots")?;
            let robots = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            drop(stmt);
            c.check()?;
            conn.execute_batch("CREATE SCHEMA memory.raw")?;
            for robot in robots {
                c.check()?;
                if robot.len() != 32 || !robot.bytes().all(|x| x.is_ascii_hexdigit()) {
                    return Err(Error::new(
                        "invalid_catalog",
                        "Invalid generated robot identifier",
                    ));
                }
                conn.execute_batch(&format!("CREATE VIEW memory.raw.robot_{robot} AS SELECT s.robot_id AS _hs_robot_id,r.session_id AS _hs_session_id,s.recording_id AS _hs_recording_id,t.source_id AS _hs_source_id,t.source_sequence AS _hs_source_sequence,t.source_time_us AS _hs_source_time_us,t.* EXCLUDE (source_id,source_sequence,source_time_us) FROM lake.telemetry.robot_{robot} t JOIN lake.catalog.sources s ON s.id=t.source_id JOIN lake.catalog.recordings r ON r.id=s.recording_id"))?;
            }
            c.check()?;
            conn.execute_batch(&format!("SET allowed_directories=[{}]; SET enable_external_access=false; SET lock_configuration=true;",path_sql(&self.root.join("data"))))?;
            Ok(snapshot_id)
        })();
        drop(watchdog);
        let snapshot_id = c.check().and(result)?;
        Ok(Snapshot {
            conn,
            _lifecycle: lifecycle,
            snapshot_id,
        })
    }
    pub fn query(&self, sql: &str, limits: Limits, c: &Control) -> Result<QueryResult> {
        validate(sql)?;
        self.snapshot(c)?.execute(sql, limits, c)
    }
}
impl Snapshot {
    pub fn execute(&self, sql: &str, limits: Limits, c: &Control) -> Result<QueryResult> {
        validate(sql)?;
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
        let run_id = id();
        let watchdog = InterruptGuard::start(&self.conn, c)?;
        let result = (|| -> Result<QueryResult> {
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
