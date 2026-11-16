//! Durable explicit-query history. No query rows or historical snapshots are retained.
use super::*;
use duckdb::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, io::Write};

pub(crate) const SCHEMA: &str = "CREATE TABLE catalog.history (id VARCHAR, created_ms BIGINT, outcome VARCHAR, record_json VARCHAR, sql_text VARCHAR, name VARCHAR, robot_id VARCHAR, session_id VARCHAR, source_id VARCHAR, robot_label VARCHAR, session_label VARCHAR, source_label VARCHAR); CREATE TABLE catalog.history_operations (operation_id VARCHAR, request_json VARCHAR, outcome_json VARCHAR);";
const MAX_RETRY_BYTES: u64 = 16 * 1024 * 1024;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveStatus {
    pub saved: bool,
    pub operation_id: String,
    pub recovery_retained: bool,
    pub error: Option<Error>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Context {
    pub robot_id: Option<String>,
    pub session_id: Option<String>,
    pub source_id: Option<String>,
    pub robot_label: Option<String>,
    pub session_label: Option<String>,
    pub source_label: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Submission {
    pub sql: String,
    pub name: Option<String>,
    pub origin: String,
    pub limits: query::Limits,
    pub source_history_id: Option<String>,
    pub requested_context: Context,
}
impl Submission {
    pub fn new(sql: String, origin: &str, limits: query::Limits) -> Self {
        Self {
            sql,
            origin: origin.into(),
            limits,
            name: None,
            source_history_id: None,
            requested_context: Context::default(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub revision: i64,
    pub owner: String,
    pub sql: String,
    pub name: Option<String>,
    pub origin: String,
    pub created_ms: i64,
    pub started_ms: Option<i64>,
    pub ended_ms: Option<i64>,
    pub duration_ms: Option<u64>,
    pub timeout_ms: u64,
    pub limits: query::Limits,
    pub snapshot_id: Option<String>,
    pub outcome: String,
    pub error: Option<Error>,
    pub complete: Option<bool>,
    pub limit_reason: Option<Value>,
    pub source_history_id: Option<String>,
    pub requested_context: Context,
    pub contributing_context: Option<Context>,
    pub contribution_status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub operation_id: String,
    pub expected_revision: i64,
    pub record: Record,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Search {
    pub text: String,
    pub outcome: Option<String>,
    pub robot_id: Option<String>,
    pub session_id: Option<String>,
    pub source_id: Option<String>,
    /// Context filters are explicitly for requested context.
    pub before: Option<String>,
    pub limit: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub records: Vec<Record>,
    pub more: bool,
    pub next: Option<String>,
    pub has_history: bool,
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn encode<T: Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|e| Error::new("history_serialization", e))
}
fn decode<T: serde::de::DeserializeOwned>(v: &str) -> Result<T> {
    serde_json::from_str(v).map_err(|e| Error::new("invalid_history", e))
}
fn valid_id(v: &str) -> Result<()> {
    if v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(Error::new("invalid_arguments", "Invalid history identity"))
    }
}
fn version(conn: &Connection) -> Result<i64> {
    Ok(
        conn.query_row("SELECT schema_version FROM catalog.library", [], |r| {
            r.get(0)
        })?,
    )
}
pub(crate) fn prepare(conn: &Connection) -> Result<()> {
    let version = version(conn)?;
    if version >= 7 {
        return Ok(());
    }
    if ![5, 6].contains(&version) {
        return Err(Error::new(
            "unsupported_schema",
            "Unsupported history schema",
        ));
    }
    conn.execute_batch("BEGIN")?;
    let result = (|| {
        if version == 5 {
            conn.execute_batch(super::knowledge::SCHEMA)?;
        }
        conn.execute_batch(SCHEMA)?;
        conn.execute_batch("UPDATE catalog.library SET schema_version=7; COMMIT")?;
        Ok(())
    })();
    if result.is_err() {
        let _ = conn.execute_batch("ROLLBACK");
    }
    result
}
fn read(conn: &Connection, id: &str) -> Result<Record> {
    let rows = conn
        .prepare("SELECT record_json FROM catalog.history WHERE id=?")?
        .query_map([id], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    match rows.as_slice() {
        [r] => decode(r),
        [] => Err(Error::new("missing_entity", "History entry does not exist")),
        _ => Err(Error::new("invalid_history", "Duplicate history identity")),
    }
}
fn replay(conn: &Connection, op: &Operation) -> Result<Option<Record>> {
    let rows = conn
        .prepare(
            "SELECT request_json,outcome_json FROM catalog.history_operations WHERE operation_id=?",
        )?
        .query_map([&op.operation_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    match rows.as_slice() {
        [] => Ok(None),
        [(request, record)] if request == &encode(op)? => {
            let saved: Record = decode(record)?;
            if encode(&saved)? != encode(&op.record)? {
                return Err(Error::new(
                    "invalid_history",
                    "Committed history outcome differs from its immutable input",
                ));
            }
            Ok(Some(saved))
        }
        [_] => Err(Error::new(
            "operation_conflict",
            "History retry input differs from the original operation",
        )),
        _ => Err(Error::new("invalid_history", "Duplicate history operation")),
    }
}
pub(crate) fn validate_recovery_input(conn: &Connection, path: &Path) -> Result<()> {
    if fs::metadata(path)?.len() > MAX_RETRY_BYTES {
        return Err(Error::new(
            "invalid_history",
            "Recovery input exceeds limit",
        ));
    }
    let op: Operation = decode(&fs::read_to_string(path)?)?;
    validate_operation(&op)?;
    if path.file_stem().and_then(|v| v.to_str()) != Some(op.operation_id.as_str()) {
        return Err(Error::new("invalid_history", "Recovery identity mismatch"));
    }
    if version(conn)? >= 7 {
        replay(conn, &op)?;
    }
    Ok(())
}
fn validate_operation(op: &Operation) -> Result<()> {
    valid_id(&op.operation_id)?;
    valid_id(&op.record.id)?;
    valid_id(&op.record.owner)?;
    if op.record.revision != op.expected_revision + 1
        || op.expected_revision < 0
        || ![
            "not_run",
            "running",
            "success",
            "failure",
            "cancelled",
            "timeout",
            "interrupted",
        ]
        .contains(&op.record.outcome.as_str())
    {
        return Err(Error::new(
            "invalid_history",
            "Invalid history transition input",
        ));
    }
    // Executability is checked by the query validator after the durable start.
    // Recovery has its own bound so rejected SQL can still be retained exactly.
    if encode(op)?.len() as u64 > MAX_RETRY_BYTES {
        return Err(Error::new(
            "invalid_history",
            "Recovery input exceeds limit",
        ));
    }
    Ok(())
}
fn capture_context(conn: &Connection, context: &mut Context) -> Result<()> {
    for (table, column, id, label) in [
        (
            "robots",
            "name",
            &context.robot_id,
            &mut context.robot_label,
        ),
        (
            "sessions",
            "name",
            &context.session_id,
            &mut context.session_label,
        ),
        (
            "sources",
            "original_path",
            &context.source_id,
            &mut context.source_label,
        ),
    ] {
        *label = None;
        if let Some(id) = id {
            let rows = conn
                .prepare(&format!("SELECT {column} FROM catalog.{table} WHERE id=?"))?
                .query_map([id], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            *label = rows.into_iter().next();
        }
    }
    Ok(())
}
impl Library {
    fn history_apply(&self, op: &Operation, c: &Control) -> Result<Record> {
        self.history_apply_using(op, c, None)
    }
    fn history_apply_using(
        &self,
        op: &Operation,
        c: &Control,
        cached: Option<&Connection>,
    ) -> Result<Record> {
        validate_operation(op)?;
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let owned = if cached.is_none() {
            Some(self.connect(false, c)?)
        } else {
            None
        };
        let conn = cached.or(owned.as_ref()).expect("history connection");
        let interrupt = InterruptGuard::start(conn, c)?;
        let result = (|| {
            prepare(conn)?;
            if let Some(saved) = replay(&conn, op)? {
                return Ok(saved);
            }
            conn.execute_batch("BEGIN")?;
            if op.expected_revision == 0 {
                let n: i64 = conn.query_row(
                    "SELECT count(*) FROM catalog.history WHERE id=?",
                    [&op.record.id],
                    |r| r.get(0),
                )?;
                if n != 0 {
                    return Err(Error::new(
                        "history_conflict",
                        "History entry already exists",
                    ));
                }
            } else {
                let previous = read(&conn, &op.record.id)?;
                if previous.revision != op.expected_revision
                    || !["running", "not_run"].contains(&previous.outcome.as_str())
                    || (previous.outcome == "not_run" && previous.ended_ms.is_some())
                    || previous.sql != op.record.sql
                    || previous.owner != op.record.owner
                    || previous.created_ms != op.record.created_ms
                    || previous.name != op.record.name
                    || previous.origin != op.record.origin
                    || previous.limits != op.record.limits
                    || previous.source_history_id != op.record.source_history_id
                    || previous.timeout_ms != op.record.timeout_ms
                    || previous.requested_context.robot_id != op.record.requested_context.robot_id
                    || previous.requested_context.session_id
                        != op.record.requested_context.session_id
                    || previous.requested_context.source_id != op.record.requested_context.source_id
                    || (previous.snapshot_id.is_some()
                        && previous.snapshot_id != op.record.snapshot_id)
                {
                    return Err(Error::new(
                        "history_conflict",
                        "History entry changed; inspect it before retrying",
                    ));
                }
                conn.execute("DELETE FROM catalog.history WHERE id=?", [&op.record.id])?;
            }
            let record = encode(&op.record)?;
            conn.execute(
                "INSERT INTO catalog.history VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
                params![
                    op.record.id,
                    op.record.created_ms,
                    op.record.outcome,
                    record,
                    op.record.sql,
                    op.record.name,
                    op.record.requested_context.robot_id,
                    op.record.requested_context.session_id,
                    op.record.requested_context.source_id,
                    op.record.requested_context.robot_label,
                    op.record.requested_context.session_label,
                    op.record.requested_context.source_label
                ],
            )?;
            conn.execute(
                "INSERT INTO catalog.history_operations VALUES (?,?,?)",
                params![op.operation_id, encode(op)?, record],
            )?;
            #[cfg(test)]
            if faults::take(&self.root, "commit", &op.record.outcome) {
                return Err(Error::new("injected", "History commit failed"));
            }
            let commit = conn.execute_batch("COMMIT");
            #[cfg(test)]
            if commit.is_ok() && faults::take(&self.root, "uncertain_ack", &op.record.outcome) {
                return Err(Error::new(
                    "history_save_uncertain",
                    "Commit acknowledgement and reconciliation connection were lost",
                ));
            }
            #[cfg(test)]
            let commit = if faults::take(&self.root, "ack", &op.record.outcome) {
                Err(duckdb::Error::InvalidQuery)
            } else {
                commit
            };
            if let Err(error) = commit {
                let _ = conn.execute_batch("ROLLBACK");
                // Reconcile under the same writer lock, using an independent bounded connection.
                let independent = Control::new(Duration::from_secs(10));
                match self
                    .connect(true, &independent)
                    .and_then(|conn| replay(&conn, op))
                {
                    Ok(Some(saved)) => return Ok(saved),
                    _ => {
                        return Err(Error::new(
                            "history_save_uncertain",
                            format!("History commit could not be confirmed: {error}"),
                        ));
                    }
                }
            }
            Ok(op.record.clone())
        })();
        if result.is_err() {
            let _ = conn.execute_batch("ROLLBACK");
        }
        drop(interrupt);
        result.map_err(|error| c.check().err().unwrap_or(error))
    }
    fn retain(&self, op: &Operation) -> Result<()> {
        validate_operation(op)?;
        let input = encode(op)?;
        #[cfg(test)]
        if faults::take(&self.root, "retention", &op.record.outcome) {
            return Err(Error::new("injected", "Recovery storage failed"));
        }
        let _lock = locking::Lock::acquire(
            &self.root,
            "history-recovery.lock",
            true,
            &Control::new(Duration::from_secs(10)),
        )?;
        let directory = self.root.join("history-recovery");
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!("{}.json", op.operation_id));
        if path.exists() {
            if fs::read_to_string(path)? != input {
                return Err(Error::new(
                    "operation_conflict",
                    "History retry input changed",
                ));
            }
            return Ok(());
        }
        let mut temp = tempfile::NamedTempFile::new_in(&directory)?;
        temp.write_all(input.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path)
            .map_err(|e| Error::from(e.error))?;
        Ok(())
    }
    fn save_history(&self, op: &Operation) -> SaveStatus {
        self.save_history_using(op, None)
    }
    fn save_history_using(&self, op: &Operation, cached: Option<&Connection>) -> SaveStatus {
        if let Err(error) = self.retain(op) {
            return SaveStatus {
                saved: false,
                operation_id: op.operation_id.clone(),
                recovery_retained: false,
                error: Some(Error::new(
                    "history_recovery_failed",
                    format!("History recovery input could not be retained: {error}"),
                )),
            };
        }
        match self.history_apply_using(op, &Control::new(Duration::from_secs(15)), cached) {
            Ok(_) => {
                // Keep immutable recovery inputs: backup covers these and retries can always replay.
                SaveStatus {
                    saved: true,
                    operation_id: op.operation_id.clone(),
                    recovery_retained: true,
                    error: None,
                }
            }
            Err(error) => SaveStatus {
                saved: false,
                operation_id: op.operation_id.clone(),
                recovery_retained: true,
                error: Some(error),
            },
        }
    }
    pub fn history_get(&self, id: &str, c: &Control) -> Result<Record> {
        valid_id(id)?;
        c.check()?;
        if !self.root.join("catalog.sqlite").exists() {
            return Err(Error::new("missing_entity", "History entry does not exist"));
        }
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        if version(&conn)? < 7 {
            return Err(Error::new("missing_entity", "History entry does not exist"));
        }
        read(&conn, id)
    }
    pub fn history_search(&self, search: &Search, c: &Control) -> Result<Page> {
        if search.limit == 0 || search.limit > 100 || search.text.len() > 4096 {
            return Err(Error::new(
                "invalid_arguments",
                "History limit must be 1–100 and search text at most 4096 bytes",
            ));
        }
        c.check()?;
        if !self.root.join("catalog.sqlite").exists() {
            return Ok(Page {
                records: Vec::new(),
                more: false,
                next: None,
                has_history: false,
            });
        }
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        let _interrupt = InterruptGuard::start(&conn, c)?;
        conn.execute_batch("BEGIN")?;
        if version(&conn)? < 7 {
            return Ok(Page {
                records: vec![],
                more: false,
                next: None,
                has_history: false,
            });
        }
        let has_history =
            conn.query_row("SELECT count(*) > 0 FROM catalog.history", [], |r| r.get(0))?;
        let mut conditions = vec!["true".to_owned()];
        if !search.text.is_empty() {
            // Search plain captured columns; the packaged offline runtime needs no JSON extension.
            let fields = [
                "sql_text",
                "name",
                "robot_id",
                "session_id",
                "source_id",
                "robot_label",
                "session_label",
                "source_label",
            ];
            conditions.push(format!(
                "({})",
                fields
                    .iter()
                    .map(|field| format!(
                        "contains(lower(coalesce({field},'')),lower({}))",
                        literal(&search.text)
                    ))
                    .collect::<Vec<_>>()
                    .join(" OR ")
            ));
        }
        if let Some(outcome) = &search.outcome {
            conditions.push(format!("outcome={}", literal(outcome)));
        }
        for (field, value) in [
            ("robot_id", &search.robot_id),
            ("session_id", &search.session_id),
            ("source_id", &search.source_id),
        ] {
            if let Some(value) = value {
                conditions.push(format!("{field}={}", literal(value)));
            }
        }
        if let Some(cursor) = &search.before {
            let (time, id) = cursor
                .split_once(':')
                .ok_or_else(|| Error::new("invalid_arguments", "Invalid history page cursor"))?;
            let time: i64 = time
                .parse()
                .map_err(|_| Error::new("invalid_arguments", "Invalid history page cursor"))?;
            valid_id(id)?;
            conditions.push(format!(
                "(created_ms < {time} OR (created_ms={time} AND id<{}))",
                literal(id)
            ));
        }
        let mut records = conn.prepare(&format!("SELECT record_json FROM catalog.history WHERE {} ORDER BY created_ms DESC,id DESC LIMIT {}",conditions.join(" AND "),search.limit+1))?
            .query_map([], |r| r.get::<_,String>(0))?.collect::<std::result::Result<Vec<_>,_>>()?
            .iter().map(|v|decode::<Record>(v)).collect::<Result<Vec<_>>>()?;
        let more = records.len() > search.limit;
        records.truncate(search.limit);
        let next = if more {
            records.last().map(|r| format!("{}:{}", r.created_ms, r.id))
        } else {
            None
        };
        Ok(Page {
            records,
            more,
            next,
            has_history,
        })
    }
    /// Explicit retry only saves immutable input; it never executes the stored SQL.
    pub fn history_retry(&self, operation_id: &str, c: &Control) -> Result<Record> {
        valid_id(operation_id)?;
        let path = self
            .root
            .join("history-recovery")
            .join(format!("{operation_id}.json"));
        if fs::metadata(&path)?.len() > MAX_RETRY_BYTES {
            return Err(Error::new(
                "invalid_history",
                "Recovery input exceeds limit",
            ));
        }
        let op: Operation = decode(&fs::read_to_string(path)?)?;
        if op.operation_id != operation_id {
            return Err(Error::new("invalid_history", "Recovery identity mismatch"));
        }
        let _owner = locking::Lock::owner(&self.root, &op.record.owner)?
            .ok_or_else(|| Error::new("busy", "Query owner is still active"))?;
        self.initialize(c)?;
        let mut predecessors = Vec::new();
        for entry in fs::read_dir(self.root.join("history-recovery"))? {
            c.check()?;
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            if fs::metadata(&path)?.len() > MAX_RETRY_BYTES {
                return Err(Error::new(
                    "invalid_history",
                    "Recovery input exceeds limit",
                ));
            }
            let previous: Operation = decode(&fs::read_to_string(path)?)?;
            if previous.record.id == op.record.id && previous.record.revision < op.record.revision {
                predecessors.push(previous);
            }
        }
        predecessors.sort_by_key(|previous| previous.record.revision);
        for previous in predecessors {
            self.history_apply(&previous, c)?;
        }
        self.history_apply(&op, c)
    }
    /// Reconcile dead owners only. Inspection/search remain read-only.
    pub fn history_recover(&self, c: &Control) -> Result<usize> {
        self.history_recover_inner(c, || {})
    }
    fn history_recover_inner(&self, c: &Control, mut before_owners: impl FnMut()) -> Result<usize> {
        let mut recovered = 0;
        let directory = self.root.join("history-recovery");
        if directory.exists() {
            let mut pending = Vec::new();
            for entry in fs::read_dir(directory)? {
                c.check()?;
                let path = entry?.path();
                if path.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                if fs::metadata(&path)?.len() > MAX_RETRY_BYTES {
                    return Err(Error::new(
                        "invalid_history",
                        "Recovery input exceeds limit",
                    ));
                }
                let op: Operation = decode(&fs::read_to_string(&path)?)?;
                validate_operation(&op)?;
                if path.file_stem().and_then(|v| v.to_str()) != Some(op.operation_id.as_str()) {
                    return Err(Error::new(
                        "invalid_history",
                        "Recovery filename and operation identity differ",
                    ));
                }
                pending.push(op);
            }
            pending.sort_by_key(|op| {
                (
                    op.record.created_ms,
                    op.record.id.clone(),
                    op.expected_revision,
                )
            });
            for op in pending {
                let Some(_owner) = locking::Lock::owner(&self.root, &op.record.owner)? else {
                    continue;
                };
                self.history_apply(&op, c)?;
            }
        }
        let mut search = Search {
            outcome: Some("running".into()),
            limit: 100,
            ..Default::default()
        };
        loop {
            let page = self.history_search(&search, c)?;
            if !page.records.is_empty() {
                before_owners();
            }
            for candidate in page.records {
                let Some(_owner) = locking::Lock::owner(&self.root, &candidate.owner)? else {
                    continue;
                };
                // The page may predate another recoverer's committed transition.
                // Prove liveness first, then inspect the current state before
                // retaining any new operation that depends on its revision.
                let mut record = self.history_get(&candidate.id, c)?;
                if record.outcome != "running" || record.owner != candidate.owner {
                    continue;
                }
                let expected_revision = record.revision;
                record.revision += 1;
                record.outcome = "interrupted".into();
                record.error = Some(Error::new(
                    "outcome_unknown",
                    "Query owner stopped; the actual query outcome is unknown",
                ));
                // End time and duration remain unknown after a process dies.
                let op = Operation {
                    operation_id: id(),
                    expected_revision,
                    record,
                };
                let status = self.save_history(&op);
                if !status.saved {
                    return Err(status.error.unwrap());
                }
                recovered += 1;
            }
            if !page.more {
                break;
            }
            search.before = page.next;
        }
        Ok(recovered)
    }
    pub fn submit_query(&self, request: Submission, c: &Control) -> Result<query::QueryResult> {
        let run_id = id();
        let owner = id();
        // Initial persistence also works for already-cancelled submissions.
        let mut setup = Control::new(Duration::from_secs(15));
        // A cancellation arriving while waiting for the library must remain
        // responsive. A request already cancelled at submission still receives
        // its initial durable identity through the independent setup control.
        if c.check().is_ok() {
            setup.cancelled = c.cancelled.clone();
            setup.deadline = setup.deadline.min(c.deadline);
        }
        let mut record = Record {
            id: run_id.clone(),
            revision: 1,
            owner,
            sql: request.sql,
            name: request.name,
            origin: request.origin,
            created_ms: now(),
            started_ms: None,
            ended_ms: None,
            duration_ms: None,
            timeout_ms: c.timeout.as_millis().min(u64::MAX as u128) as u64,
            limits: request.limits,
            snapshot_id: None,
            outcome: "not_run".into(),
            error: None,
            complete: None,
            limit_reason: None,
            source_history_id: request.source_history_id,
            requested_context: request.requested_context,
            contributing_context: None,
            contribution_status: "unavailable".into(),
        };
        let mut op = Operation {
            operation_id: id(),
            expected_revision: 0,
            record: record.clone(),
        };
        let _life = match self
            .initialize(&setup)
            .and_then(|()| self.lifecycle(&setup))
        {
            Ok(lock) => lock,
            Err(cause) => {
                if ["legacy_library", "unsupported_schema", "unsupported_layout"]
                    .contains(&cause.code.as_str())
                {
                    let mut error = cause.clone();
                    let status = SaveStatus {
                        saved: false,
                        operation_id: op.operation_id.clone(),
                        recovery_retained: false,
                        error: Some(cause),
                    };
                    let mut details = error
                        .details
                        .take()
                        .filter(|v| v.is_object())
                        .unwrap_or_else(|| json!({}));
                    details["run_id"] = json!(run_id);
                    details["sql"] = json!(record.sql);
                    details["history_save"] = json!(status);
                    error.details = Some(details);
                    return Err(error);
                }
                if ["cancelled", "timeout"].contains(&cause.code.as_str()) {
                    op.record.outcome = cause.code.clone();
                    op.record.ended_ms = Some(now());
                    op.record.error = Some(cause.clone());
                }
                let retained = self.retain(&op);
                let status = SaveStatus {
                    saved: false,
                    operation_id: op.operation_id.clone(),
                    recovery_retained: retained.is_ok(),
                    error: Some(
                        retained
                            .err()
                            .map(|e| Error::new("history_recovery_failed", e))
                            .unwrap_or_else(|| cause.clone()),
                    ),
                };
                let code = if [
                    "legacy_library",
                    "unsupported_schema",
                    "unsupported_layout",
                    "cancelled",
                    "timeout",
                ]
                .contains(&cause.code.as_str())
                {
                    cause.code.as_str()
                } else {
                    "history_not_run"
                };
                let mut error = Error::new(
                    code,
                    format!(
                        "Query did not run: {cause}. Retry the history save, then choose Run explicitly."
                    ),
                );
                error.details =
                    Some(json!({"run_id":run_id,"sql":record.sql,"history_save":status}));
                return Err(error);
            }
        };
        let _owner = match locking::Lock::owner(&self.root, &op.record.owner)
            .and_then(|lock| lock.ok_or_else(|| Error::new("busy", "History owner is busy")))
        {
            Ok(lock) => lock,
            Err(cause) => {
                let retained = self.retain(&op);
                let status = SaveStatus {
                    saved: false,
                    operation_id: op.operation_id.clone(),
                    recovery_retained: retained.is_ok(),
                    error: Some(
                        retained
                            .err()
                            .map(|e| Error::new("history_recovery_failed", e))
                            .unwrap_or(cause),
                    ),
                };
                let mut error = Error::new(
                    "history_not_run",
                    "Query did not run because its owner lock could not be acquired. Retry the history save, then choose Run explicitly.",
                );
                error.details =
                    Some(json!({"run_id":run_id,"sql":record.sql,"history_save":status}));
                return Err(error);
            }
        };
        let initial = self.save_history(&op);
        if !initial.saved {
            let mut error = Error::new(
                "history_not_run",
                "Query did not run because its initial history save could not be confirmed. Retry the save, then choose Run explicitly.",
            );
            error.details = Some(json!({"run_id":run_id,"sql":record.sql,"history_save":initial}));
            return Err(error);
        }
        let mut started = Instant::now();
        let mut settlement_connection = None;
        let result = (|| {
            c.check()?;
            {
                let conn = self.connect(false, c)?;
                capture_context(&conn, &mut record.requested_context)?;
                settlement_connection = Some(conn);
            }
            query::validate(&record.sql)?;
            let snapshot = self.snapshot(c)?;
            capture_context(&snapshot.conn, &mut record.requested_context)?;
            record.snapshot_id = Some(snapshot.snapshot_id.clone());
            record.started_ms = Some(now());
            started = Instant::now();
            record.outcome = "running".into();
            record.revision += 1;
            op = Operation {
                operation_id: id(),
                expected_revision: record.revision - 1,
                record: record.clone(),
            };
            let status = self.save_history_using(&op, settlement_connection.as_ref());
            if !status.saved {
                // This query has not begun. Retain that known fact, even if
                // its preceding snapshot save needs reconciliation first.
                let expected_revision = if status.recovery_retained {
                    record.revision
                } else {
                    record.revision - 1
                };
                record.revision = expected_revision + 1;
                record.started_ms = None;
                record.ended_ms = Some(now());
                record.outcome = "not_run".into();
                record.error = status.error.clone();
                let abort = Operation {
                    operation_id: id(),
                    expected_revision,
                    record: record.clone(),
                };
                let abort_status = self.save_history_using(&abort, settlement_connection.as_ref());
                let mut error = Error::new(
                    "history_not_run",
                    "Query did not run because its snapshot history could not be confirmed",
                );
                error.details = Some(
                    json!({"run_id":run_id,"sql":record.sql,"snapshot_id":record.snapshot_id,"history_save":abort_status,"snapshot_save":status}),
                );
                return Err(error);
            }
            #[cfg(all(test, feature = "desktop"))]
            query::test_gate::pause(&self.root, &snapshot.snapshot_id, c)?;
            snapshot.execute_identified(&record.sql, record.limits, c, run_id.clone())
        })();
        // Do not overwrite an uncertain snapshot transition with conflicting finalization.
        if result
            .as_ref()
            .err()
            .is_some_and(|e| e.code == "history_not_run")
        {
            return result;
        }
        record.ended_ms = Some(now());
        record.duration_ms = record
            .started_ms
            .map(|_| started.elapsed().as_millis().min(u64::MAX as u128) as u64);
        match &result {
            Ok(result) => {
                record.outcome = "success".into();
                record.complete = Some(result.complete);
                record.limit_reason = result.limit_reason.clone();
            }
            Err(error) => {
                record.outcome = match error.code.as_str() {
                    "cancelled" => "cancelled",
                    "timeout" => "timeout",
                    _ => "failure",
                }
                .into();
                record.error = Some(error.clone());
            }
        }
        record.revision += 1;
        let finalization = Operation {
            operation_id: id(),
            expected_revision: record.revision - 1,
            record,
        };
        let status = self.save_history_using(&finalization, settlement_connection.as_ref());
        match result {
            Ok(mut result) => {
                result.history_save = Some(status);
                Ok(result)
            }
            Err(mut error) => {
                let mut details = error
                    .details
                    .take()
                    .filter(|v| v.is_object())
                    .unwrap_or_else(|| json!({}));
                details["run_id"] = json!(run_id);
                details["snapshot_id"] = json!(finalization.record.snapshot_id);
                details["history_save"] = json!(status);
                error.details = Some(details);
                Err(error)
            }
        }
    }
}
/// Called while restoring into private staging, after archive integrity validation.
pub(crate) fn validate(conn: &Connection) -> Result<()> {
    if version(conn)? < 7 {
        return Ok(());
    }
    let rows = conn
        .prepare("SELECT id,created_ms,outcome,record_json,sql_text,name,robot_id,session_id,source_id,robot_label,session_label,source_label FROM catalog.history")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                (4..12).map(|i|r.get::<_,Option<String>>(i)).collect::<std::result::Result<Vec<_>,_>>()?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut ids = std::collections::HashSet::new();
    let mut current = std::collections::HashMap::new();
    for (id, time, outcome, json, fields) in rows {
        let record: Record = decode(&json)?;
        valid_id(&id)?;
        valid_id(&record.owner)?;
        if record.id != id
            || record.created_ms != time
            || record.outcome != outcome
            || !ids.insert(id.clone())
            || fields
                != vec![
                    Some(record.sql.clone()),
                    record.name.clone(),
                    record.requested_context.robot_id.clone(),
                    record.requested_context.session_id.clone(),
                    record.requested_context.source_id.clone(),
                    record.requested_context.robot_label.clone(),
                    record.requested_context.session_label.clone(),
                    record.requested_context.source_label.clone(),
                ]
        {
            return Err(Error::new("invalid_history", "History identity mismatch"));
        }
        current.insert(id, (record.revision, json));
    }
    let ops = conn
        .prepare("SELECT operation_id,request_json,outcome_json FROM catalog.history_operations")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut ids = std::collections::HashSet::new();
    let mut revisions = std::collections::HashSet::new();
    for (id, input, output) in ops {
        let op: Operation = decode(&input)?;
        validate_operation(&op)?;
        if id != op.operation_id || encode(&op.record)? != output || !ids.insert(id) {
            return Err(Error::new("invalid_history", "History operation mismatch"));
        }
        let Some((revision, latest)) = current.get(&op.record.id) else {
            return Err(Error::new("invalid_history", "Orphaned history operation"));
        };
        if op.record.revision > *revision
            || (op.record.revision == *revision && &output != latest)
            || !revisions.insert((op.record.id, op.record.revision))
        {
            return Err(Error::new(
                "invalid_history",
                "History revision and operation disagree",
            ));
        }
    }
    for (id, (revision, _)) in current {
        if revision < 1
            || revision > 3
            || !(1..=revision).all(|r| revisions.contains(&(id.clone(), r)))
        {
            return Err(Error::new(
                "invalid_history",
                "Incomplete history transition ledger",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod faults {
    use super::*;
    use std::sync::{Mutex, OnceLock};
    type Faults = std::collections::HashMap<PathBuf, (&'static str, &'static str)>;
    static FAULTS: OnceLock<Mutex<Faults>> = OnceLock::new();
    pub fn set(root: &Path, point: &'static str, outcome: &'static str) {
        FAULTS
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .insert(root.to_owned(), (point, outcome));
    }
    pub fn take(root: &Path, point: &str, outcome: &str) -> bool {
        let mut faults = FAULTS.get_or_init(Default::default).lock().unwrap();
        if faults
            .get(root)
            .is_some_and(|f| f.0 == point && f.1 == outcome)
        {
            faults.remove(root);
            true
        } else {
            false
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn library() -> (tempfile::TempDir, Library) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        library.initialize(&Control::default()).unwrap();
        (dir, library)
    }
    fn request(sql: &str) -> Submission {
        Submission::new(sql.into(), "cli", query::Limits::default())
    }
    fn all(library: &Library) -> Vec<Record> {
        library
            .history_search(
                &Search {
                    limit: 100,
                    ..Default::default()
                },
                &Control::default(),
            )
            .unwrap()
            .records
    }
    #[test]
    fn history_tiny_ledger_limits_literal_pages_and_unchanged_snapshot() {
        let (_dir, library) = library();
        let c = Control::default();
        let snapshot = library.snapshot(&c).unwrap().snapshot_id.clone();
        let success = library
            .submit_query(
                request("SELECT 9007199254740993::BIGINT AS exact, NULL::BIGINT AS absent"),
                &c,
            )
            .unwrap();
        assert_eq!(
            success.rows[0],
            vec![json!("9007199254740993"), Value::Null]
        );
        let failure = library
            .submit_query(request("DELETE FROM catalog.robots"), &c)
            .unwrap_err();
        assert_eq!(failure.code, "read_only_violation");
        let cancelled = Control::default();
        cancelled.cancel();
        library
            .submit_query(request("SELECT 'cancelled_literal_%'"), &cancelled)
            .unwrap_err();
        library
            .submit_query(request("SELECT 'timed out'"), &Control::new(Duration::ZERO))
            .unwrap_err();
        let mut limited = request("SELECT unnest([1,2,3])");
        limited.limits.rows = 1;
        library.submit_query(limited, &c).unwrap();
        let mut zero = request("SELECT 1 WHERE false");
        zero.origin = "desktop".into();
        zero.name = Some("Literal_% NAME".into());
        library.submit_query(zero, &c).unwrap();
        let records = all(&library);
        assert_eq!(records.len(), 6);
        // Independent tiny ledger, keyed by exact submitted SQL rather than generated IDs.
        for (sql, outcome, snapshot_known) in [
            (
                "SELECT 9007199254740993::BIGINT AS exact, NULL::BIGINT AS absent",
                "success",
                true,
            ),
            ("DELETE FROM catalog.robots", "failure", false),
            ("SELECT 'cancelled_literal_%'", "cancelled", false),
            ("SELECT 'timed out'", "timeout", false),
            ("SELECT unnest([1,2,3])", "success", true),
            ("SELECT 1 WHERE false", "success", true),
        ] {
            let record = records.iter().find(|r| r.sql == sql).unwrap();
            assert_eq!(record.outcome, outcome);
            assert_eq!(record.snapshot_id.is_some(), snapshot_known);
            assert!(record.ended_ms.is_some());
            assert_eq!(record.contribution_status, "unavailable");
        }
        assert_eq!(library.snapshot(&c).unwrap().snapshot_id, snapshot);
        let literal = library
            .history_search(
                &Search {
                    text: "literal_%".into(),
                    limit: 100,
                    ..Default::default()
                },
                &c,
            )
            .unwrap();
        assert_eq!(literal.records.len(), 2);
        let mut search = Search {
            limit: 2,
            ..Default::default()
        };
        let mut ids = Vec::new();
        loop {
            let page = library.history_search(&search, &c).unwrap();
            ids.extend(page.records.iter().map(|r| r.id.clone()));
            if !page.more {
                break;
            }
            search.before = page.next;
        }
        assert_eq!(
            ids,
            records.iter().map(|r| r.id.clone()).collect::<Vec<_>>()
        );
        let operation = success.history_save.unwrap().operation_id;
        library.history_retry(&operation, &c).unwrap();
        assert_eq!(all(&library).len(), 6);
    }
    #[test]
    fn history_failed_start_finalization_ack_and_retention_are_independent() {
        let (_dir, library) = library();
        let c = Control::default();
        faults::set(&library.root, "commit", "not_run");
        let error = library.submit_query(request("SELECT 42"), &c).unwrap_err();
        assert_eq!(error.code, "history_not_run");
        assert!(all(&library).is_empty());
        let op = error.details.unwrap()["history_save"]["operation_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let saved = library.history_retry(&op, &c).unwrap();
        assert_eq!(saved.outcome, "not_run");
        assert!(saved.snapshot_id.is_none());
        faults::set(&library.root, "commit", "success");
        let result = library.submit_query(request("SELECT 7"), &c).unwrap();
        assert_eq!(result.rows, vec![vec![json!(7)]]);
        let status = result.history_save.unwrap();
        assert!(!status.saved);
        assert!(status.recovery_retained);
        let reopened = Library::open(&library.root).unwrap();
        let record = reopened.history_retry(&status.operation_id, &c).unwrap();
        assert_eq!(record.outcome, "success");
        assert_eq!(
            reopened
                .history_retry(&status.operation_id, &c)
                .unwrap()
                .revision,
            record.revision
        );
        faults::set(&library.root, "ack", "success");
        assert!(
            library
                .submit_query(request("SELECT 8"), &c)
                .unwrap()
                .history_save
                .unwrap()
                .saved
        );
        faults::set(&library.root, "retention", "success");
        let result = library.submit_query(request("SELECT 9"), &c).unwrap();
        let status = result.history_save.unwrap();
        assert!(!status.saved);
        assert!(!status.recovery_retained);
        assert_eq!(status.error.unwrap().code, "history_recovery_failed");
        library.history_recover(&c).unwrap();
        let record = library.history_get(&result.run_id, &c).unwrap();
        assert_eq!(record.outcome, "interrupted");
        assert!(record.ended_ms.is_none());
        assert!(record.snapshot_id.is_some());
        assert_eq!(all(&library).len(), 4);
    }
    #[test]
    fn history_live_owner_replay_conflict_stale_and_backup_recovery() {
        let (_dir, library) = library();
        let c = Control::default();
        faults::set(&library.root, "commit", "success");
        let result = library.submit_query(request("SELECT 1"), &c).unwrap();
        let status = result.history_save.unwrap();
        let record = library.history_get(&result.run_id, &c).unwrap();
        let owner = locking::Lock::owner(&library.root, &record.owner)
            .unwrap()
            .unwrap();
        assert_eq!(library.history_recover(&c).unwrap(), 0);
        assert_eq!(
            library.history_get(&record.id, &c).unwrap().outcome,
            "running"
        );
        assert_eq!(
            library
                .history_retry(&status.operation_id, &c)
                .unwrap_err()
                .code,
            "busy"
        );
        drop(owner);
        let archive_dir = tempfile::tempdir().unwrap();
        let archive = archive_dir.path().join("backup");
        library.backup(&archive, &c).unwrap();
        let restored = Library::restore(&archive, archive_dir.path().join("restored"), &c).unwrap();
        drop(restored);
        let restored = Library::open(archive_dir.path().join("restored")).unwrap();
        assert_eq!(
            restored.history_get(&record.id, &c).unwrap().outcome,
            "success"
        );
        assert_eq!(
            restored.history_retry(&status.operation_id, &c).unwrap().id,
            record.id
        );
        let path = library
            .root
            .join("history-recovery")
            .join(format!("{}.json", status.operation_id));
        let mut op: Operation = decode(&fs::read_to_string(&path).unwrap()).unwrap();
        library.history_retry(&status.operation_id, &c).unwrap();
        op.record.sql = "SELECT 2".into();
        assert_eq!(
            library.history_apply(&op, &c).unwrap_err().code,
            "operation_conflict"
        );
        op.operation_id = id();
        assert_eq!(
            library.history_apply(&op, &c).unwrap_err().code,
            "history_conflict"
        );
        // Corrupted terminal input cannot become a valid backup merely because
        // the archive writer would hash its altered bytes.
        op.operation_id = status.operation_id;
        fs::write(&path, encode(&op).unwrap()).unwrap();
        let rejected = archive_dir.path().join("corrupt-retry");
        assert_eq!(
            library.backup(&rejected, &c).unwrap_err().code,
            "operation_conflict"
        );
        assert!(!rejected.exists());
    }
    #[test]
    fn history_read_only_legacy_and_atomic_first_write() {
        for version in [5, 6] {
            let (_dir, library) = library();
            let c = Control::default();
            let robot = library
                .create_robot("Legacy history", 2026, None, &c)
                .unwrap();
            let conn = library.connect(false, &c).unwrap();
            conn.execute_batch(&format!("DROP TABLE catalog.history; DROP TABLE catalog.history_operations; UPDATE catalog.library SET schema_version={version}")).unwrap();
            if version == 5 {
                conn.execute_batch(
                    "DROP TABLE catalog.knowledge; DROP TABLE catalog.knowledge_operations",
                )
                .unwrap();
            }
            drop(conn);
            assert!(
                !library
                    .history_search(
                        &Search {
                            limit: 20,
                            ..Default::default()
                        },
                        &c
                    )
                    .unwrap()
                    .has_history
            );
            assert_eq!(
                super::version(&library.connect(true, &c).unwrap()).unwrap(),
                version
            );
            // A process stopping before the upgrade commit leaves the old schema intact.
            {
                let conn = library.connect(false, &c).unwrap();
                conn.execute_batch("BEGIN").unwrap();
                if version == 5 {
                    conn.execute_batch(super::super::knowledge::SCHEMA).unwrap();
                }
                conn.execute_batch(SCHEMA).unwrap();
            }
            assert_eq!(
                super::version(&library.connect(true, &c).unwrap()).unwrap(),
                version
            );
            let archive_root = tempfile::tempdir().unwrap();
            let archive = archive_root.path().join("archive");
            library.backup(&archive, &c).unwrap();
            let destination = archive_root.path().join("restored");
            Library::restore(&archive, &destination, &c).unwrap();
            let restored = Library::open(destination).unwrap();
            assert_eq!(
                super::version(&restored.connect(true, &c).unwrap()).unwrap(),
                7
            );
            assert_eq!(
                restored
                    .query(
                        "SELECT id FROM catalog.robots",
                        query::Limits::default(),
                        &c
                    )
                    .unwrap()
                    .rows,
                vec![vec![json!(robot)]]
            );
            assert!(
                !restored
                    .history_search(
                        &Search {
                            limit: 20,
                            ..Default::default()
                        },
                        &c
                    )
                    .unwrap()
                    .has_history
            );
            library.submit_query(request("SELECT 1"), &c).unwrap();
            assert_eq!(
                super::version(&library.connect(true, &c).unwrap()).unwrap(),
                7
            );
        }
    }
}

#[cfg(test)]
#[test]
fn history_uncertain_ack_and_snapshot_refusal_retry_never_execute() {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path()).unwrap();
    let c = Control::default();
    library.initialize(&c).unwrap();
    faults::set(&library.root, "uncertain_ack", "success");
    let result = library
        .submit_query(
            Submission::new("SELECT 31".into(), "cli", query::Limits::default()),
            &c,
        )
        .unwrap();
    let status = result.history_save.unwrap();
    assert!(!status.saved);
    assert_eq!(status.error.unwrap().code, "history_save_uncertain");
    let reopened = Library::open(directory.path()).unwrap();
    let saved = reopened.history_retry(&status.operation_id, &c).unwrap();
    assert_eq!(saved.id, result.run_id);
    assert_eq!(saved.outcome, "success");
    for fault in ["commit", "retention", "uncertain_ack"] {
        faults::set(&library.root, fault, "running");
        let error = library
            .submit_query(
                Submission::new(
                    "SELECT 'must not execute'".into(),
                    "cli",
                    query::Limits::default(),
                ),
                &c,
            )
            .unwrap_err();
        assert_eq!(error.code, "history_not_run");
        let details = error.details.unwrap();
        let operation = details["history_save"]["operation_id"].as_str().unwrap();
        let saved = library.history_retry(operation, &c).unwrap();
        assert_eq!(saved.outcome, "not_run");
        assert!(saved.started_ms.is_none());
        assert_eq!(saved.sql, "SELECT 'must not execute'");
    }
    assert_eq!(library.history_recover(&c).unwrap(), 0);
    let page = library
        .history_search(
            &Search {
                limit: 100,
                ..Default::default()
            },
            &c,
        )
        .unwrap();
    assert_eq!(page.records.len(), 4);
    assert_eq!(
        page.records
            .iter()
            .filter(|r| r.outcome == "success")
            .count(),
        1
    );
}

#[cfg(test)]
#[test]
fn history_query_payload_byte_limit_is_independent_of_save_status() {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path()).unwrap();
    let result=library.submit_query(Submission::new("SELECT range, 'a moderately long value with escaping and unicode λ' FROM range(1000)".into(),"cli",query::Limits{rows:1000,bytes:1024}),&Control::default()).unwrap();
    assert!(result.history_save.as_ref().unwrap().saved);
    assert!(!result.complete);
    assert_eq!(result.limit_reason.as_ref().unwrap()["kind"], "bytes");
    assert!(serde_json::to_vec(&result).unwrap().len() <= 1024);
    assert!(
        serde_json::to_value(&result)
            .unwrap()
            .get("history_save")
            .is_none()
    );
}

#[cfg(test)]
#[test]
fn history_review_fix_rejected_sql_cannot_poison_recovery() {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path().join("library")).unwrap();
    let c = Control::default();
    let sql = " ".repeat(query::MAX_SQL_BYTES + 1);
    let error = library
        .submit_query(
            Submission::new(sql.clone(), "desktop", query::Limits::default()),
            &c,
        )
        .unwrap_err();
    assert_eq!(error.code, "invalid_sql");
    let run = error.details.as_ref().unwrap()["run_id"].as_str().unwrap();
    let rejected = library.history_get(run, &c).unwrap();
    assert_eq!(rejected.sql, sql);
    assert_eq!(rejected.outcome, "failure");
    assert_eq!(rejected.error.as_ref().unwrap().code, "invalid_sql");
    assert!(rejected.snapshot_id.is_none());
    let retained_count = || {
        fs::read_dir(library.root.join("history-recovery"))
            .unwrap()
            .count()
    };
    let count = retained_count();
    // Escaping expands this SQL beyond the recovery bound even though its raw
    // byte length is below it. No oversized or invalid operation is published.
    let too_large = "\0".repeat(MAX_RETRY_BYTES as usize / 6 + 1);
    let error = library
        .submit_query(
            Submission::new(too_large, "desktop", query::Limits::default()),
            &c,
        )
        .unwrap_err();
    assert_eq!(error.code, "history_not_run");
    assert_eq!(
        error.details.as_ref().unwrap()["history_save"]["recovery_retained"],
        false
    );
    assert_eq!(retained_count(), count);
    assert_eq!(library.history_recover(&c).unwrap(), 0);
    library
        .submit_query(
            Submission::new("SELECT 1".into(), "cli", query::Limits::default()),
            &c,
        )
        .unwrap();
    let archive = directory.path().join("archive");
    library.backup(&archive, &c).unwrap();
    let destination = directory.path().join("restored");
    Library::restore(&archive, &destination, &c).unwrap();
    let restored = Library::open(destination).unwrap();
    assert_eq!(restored.history_get(run, &c).unwrap().sql, sql);
    assert_eq!(restored.history_recover(&c).unwrap(), 0);
}

#[cfg(test)]
#[test]
fn history_review_fix_concurrent_recovery_rereads_stale_page() {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path().join("library")).unwrap();
    let c = Control::default();
    library.initialize(&c).unwrap();
    faults::set(&library.root, "retention", "success");
    let result = library
        .submit_query(
            Submission::new("SELECT 7".into(), "cli", query::Limits::default()),
            &c,
        )
        .unwrap();
    assert!(!result.history_save.unwrap().recovery_retained);
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let other = library.clone();
    let worker = std::thread::spawn(move || {
        other.history_recover_inner(&Control::default(), || {
            ready_tx.send(()).unwrap();
            release_rx.recv_timeout(Duration::from_secs(30)).unwrap();
        })
    });
    ready_rx.recv_timeout(Duration::from_secs(30)).unwrap();
    // The other recoverer has fetched the running page but has not taken its
    // owner lock. Finalize here, then let it acquire that lock with a stale page.
    assert_eq!(library.history_recover(&c).unwrap(), 1);
    let retained = fs::read_dir(library.root.join("history-recovery"))
        .unwrap()
        .count();
    release_tx.send(()).unwrap();
    assert_eq!(worker.join().unwrap().unwrap(), 0);
    assert_eq!(
        fs::read_dir(library.root.join("history-recovery"))
            .unwrap()
            .count(),
        retained
    );
    assert_eq!(library.history_recover(&c).unwrap(), 0);
    assert_eq!(
        library.history_get(&result.run_id, &c).unwrap().outcome,
        "interrupted"
    );
    let archive = directory.path().join("archive");
    library.backup(&archive, &c).unwrap();
    let destination = directory.path().join("restored");
    Library::restore(&archive, &destination, &c).unwrap();
    let restored = Library::open(destination).unwrap();
    assert_eq!(restored.history_recover(&c).unwrap(), 0);
    assert_eq!(
        restored.history_get(&result.run_id, &c).unwrap().outcome,
        "interrupted"
    );
}
