//! UI-independent synthetic SQL service. Each request gets a fresh read-only fixture.
use rusqlite::{Connection, limits::Limit, types::ValueRef};
use serde::Serialize;
use serde_json::Value;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

pub const ROW_LIMIT: usize = 500;
pub const BYTE_LIMIT: usize = 1_048_576;
pub const CATALOG_SQL: &str = "SELECT robot, session, count(*) AS samples FROM telemetry GROUP BY robot, session ORDER BY robot, session";
pub const CHART_SQL: &str = "SELECT robot, session, recording, seq, time_s, value, gap FROM telemetry WHERE session = 'alpha-1' ORDER BY recording, seq";
pub const SLOW_SQL: &str = "WITH RECURSIVE n(x) AS (VALUES(0) UNION ALL SELECT x+1 FROM n WHERE x<1000000000) SELECT sum(x) FROM n";

#[derive(Clone, Default)]
pub struct Cancellation(Arc<AtomicBool>);
impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct QueryResult {
    pub synthetic: bool,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub truncated: bool,
    pub row_limit: usize,
    pub byte_limit: usize,
    pub elapsed_ms: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct QueryError {
    pub kind: &'static str,
    pub message: String,
}
impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}
impl std::error::Error for QueryError {}
fn fixture() -> rusqlite::Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("CREATE TABLE telemetry(robot TEXT, session TEXT, recording TEXT, seq INTEGER, time_s REAL, value REAL, gap INTEGER);")?;
    for robot in ["alpha", "beta"] {
        for session in 1..=2 {
            for (recording, bias) in [("A", 0.0), ("B", 0.5)] {
                for (seq, (time, value, gap)) in [
                    (0.0, Some(1.0), 0),
                    (0.1, Some(2.0), 0),
                    (1.7, Some(3.0), 0),
                    (2.0, None, 0),
                    (3.0, Some(2.0), 0),
                    (3.2, Some(4.0), 1),
                    (0.0, Some(1.5), 0),
                    (0.4, Some(2.5), 0),
                ]
                .into_iter()
                .enumerate()
                {
                    conn.execute(
                        "INSERT INTO telemetry VALUES(?1,?2,?3,?4,?5,?6,?7)",
                        rusqlite::params![
                            robot,
                            format!("{robot}-{session}"),
                            recording,
                            seq as i64,
                            time,
                            value.map(|v| v + bias),
                            gap
                        ],
                    )?;
                }
            }
        }
    }
    conn.execute_batch("PRAGMA query_only=ON;")?;
    conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, 65_536)?;
    conn.set_limit(Limit::SQLITE_LIMIT_COLUMN, 32)?;
    conn.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, 65_536)?;
    Ok(conn)
}
pub fn query(sql: &str, cancel: Cancellation) -> Result<QueryResult, QueryError> {
    let start = Instant::now();
    let run = || -> rusqlite::Result<QueryResult> {
        let mut conn = fixture()?;
        let token = cancel.clone();
        conn.progress_handler(1000, Some(move || token.is_cancelled()))?;
        let mut statement = conn.prepare(sql)?;
        if !statement.readonly() || statement.column_count() == 0 {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let columns = statement
            .column_names()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let mut cursor = statement.query([])?;
        let mut rows = Vec::new();
        let mut bytes = 0;
        let mut truncated = false;
        while let Some(row) = cursor.next()? {
            if cancel.is_cancelled() {
                break;
            }
            if rows.len() == ROW_LIMIT {
                truncated = true;
                break;
            }
            let values = (0..columns.len())
                .map(|i| {
                    Ok(match row.get_ref(i)? {
                        ValueRef::Null => Value::Null,
                        ValueRef::Integer(v) => Value::from(v),
                        ValueRef::Real(v) => Value::from(v),
                        ValueRef::Text(v) => Value::String(String::from_utf8_lossy(v).into_owned()),
                        ValueRef::Blob(v) => Value::String(format!("<blob: {} bytes>", v.len())),
                    })
                })
                .collect::<rusqlite::Result<Vec<_>>>()?;
            bytes += serde_json::to_vec(&values)
                .expect("JSON values serialize")
                .len();
            if bytes > BYTE_LIMIT {
                truncated = true;
                break;
            }
            rows.push(values);
        }
        Ok(QueryResult {
            synthetic: true,
            columns,
            rows,
            truncated,
            row_limit: ROW_LIMIT,
            byte_limit: BYTE_LIMIT,
            elapsed_ms: start.elapsed().as_secs_f64() * 1000.0,
        })
    };
    let result = run();
    if cancel.is_cancelled() {
        return Err(QueryError {
            kind: "cancelled",
            message: "Query cancelled".into(),
        });
    }
    result.map_err(|e| QueryError {
        kind: "sql",
        message: e.to_string(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_and_recovery() {
        assert_eq!(
            query(CATALOG_SQL, Cancellation::default())
                .unwrap()
                .rows
                .len(),
            4
        );
        assert!(query("bad SQL", Cancellation::default()).is_err());
        let empty = query("SELECT * FROM telemetry WHERE 0", Cancellation::default()).unwrap();
        assert_eq!(empty.columns.len(), 7);
        assert!(empty.rows.is_empty());
        assert!(query("DELETE FROM telemetry", Cancellation::default()).is_err());
        assert_eq!(
            query("SELECT count(*) FROM telemetry", Cancellation::default())
                .unwrap()
                .rows[0][0],
            64
        );
    }
    #[test]
    fn bounds() {
        let r = query(
            "SELECT a.* FROM telemetry a, telemetry b",
            Cancellation::default(),
        )
        .unwrap();
        assert_eq!(r.rows.len(), ROW_LIMIT);
        assert!(r.truncated);
        let r = query(
            "SELECT hex(zeroblob(20000)) FROM telemetry",
            Cancellation::default(),
        )
        .unwrap();
        assert!(r.truncated);
        assert!(r.rows.len() < ROW_LIMIT);
    }
    #[test]
    fn cancellation_and_recovery() {
        let token = Cancellation::default();
        let other = token.clone();
        let start = Instant::now();
        let worker = std::thread::spawn(move || query(SLOW_SQL, other));
        std::thread::sleep(std::time::Duration::from_millis(30));
        token.cancel();
        assert_eq!(worker.join().unwrap().unwrap_err().kind, "cancelled");
        assert!(start.elapsed().as_secs() < 2);
        assert!(query(CATALOG_SQL, Cancellation::default()).is_ok());
    }
}
