use super::*;
use duckdb::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;
pub(crate) const SCHEMA: &str = "CREATE TABLE catalog.knowledge (id VARCHAR, revision BIGINT, title VARCHAR, claim VARCHAR, scope_kind VARCHAR, robot_id VARCHAR, season INTEGER, status VARCHAR, record_json VARCHAR); CREATE TABLE catalog.knowledge_operations (operation_id VARCHAR, request_json VARCHAR, outcome_json VARCHAR);";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Scope {
    Robot { robot_id: String },
    Season { season: i32 },
    Global,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub kind: EvidenceKind,
    pub excerpt: String,
    pub attribution: String,
    pub captured_at: String,
    pub limits: String,
    pub telemetry: Option<TelemetryEvidence>,
    pub reference: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    UserStatement,
    Document,
    Telemetry,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TelemetryEvidence {
    pub sql: String,
    pub run_id: Option<String>,
    pub snapshot_id: Option<String>,
    pub robot_ids: Vec<String>,
    pub session_ids: Vec<String>,
    pub source_ids: Vec<String>,
    pub columns: Vec<EvidenceColumn>,
    pub rows: Vec<Vec<Value>>,
    pub is_excerpt: bool,
    pub complete: bool,
    pub outcome: String,
    pub limits: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EvidenceColumn {
    pub name: String,
    pub logical_type: String,
    pub encoding: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Confirmation {
    pub statement: String,
    pub attribution: String,
    pub confirmed_at: String,
    pub claim: String,
    pub scope: Scope,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Inferred,
    Confirmed,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NoteInput {
    pub title: String,
    pub claim: String,
    pub limits: String,
    pub scope: Scope,
    /// Why the retained sources support this breadth of applicability.
    pub applicability_basis: String,
    pub status: Status,
    pub evidence: Vec<Evidence>,
    pub confirmation: Option<Confirmation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveRequest {
    pub operation_id: String,
    pub note: NoteInput,
    pub id: Option<String>,
    pub expected_revision: Option<i64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Note {
    pub id: String,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    #[serde(flatten)]
    pub input: NoteInput,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub operation_id: String,
    pub request: SaveRequest,
    pub record: Option<Note>,
    pub error: Option<Error>,
}
impl Operation {
    fn result(&self) -> Result<Note> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        self.record
            .clone()
            .ok_or_else(|| Error::new("invalid_catalog", "Operation has no outcome"))
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub records: Vec<Value>,
    pub more: bool,
}
/// One read transaction supplies the bounded list, library facts and selected revision.
#[derive(Debug, Clone)]
pub struct Inspection {
    pub matches: SearchResult,
    pub has_knowledge: bool,
    pub seasons: Vec<i32>,
    pub selected: Option<Note>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InspectFilter {
    pub text: String,
    pub scope: Option<Scope>,
}
const MATCHES: &str = "(contains(lower(title),lower(?)) OR contains(lower(claim),lower(?))) AND (? OR scope_kind='global' OR (scope_kind='robot' AND robot_id=?) OR (scope_kind='season' AND season=?))";
fn search_records(
    conn: &Connection,
    text: &str,
    robot: Option<&str>,
    season: Option<i32>,
    all: bool,
    limit: usize,
) -> Result<SearchResult> {
    let sql = format!(
        "SELECT id,revision,title,claim,scope_kind,robot_id,season,status FROM catalog.knowledge WHERE {MATCHES} ORDER BY id LIMIT ?"
    );
    let mut records=conn.prepare(&sql)?.query_map(params![text,text,all,robot,season,(limit+1) as i64],|r|Ok(json!({"id":r.get::<_,String>(0)?,"revision":r.get::<_,i64>(1)?,"title":r.get::<_,String>(2)?,"claim":r.get::<_,String>(3)?,"scope":{"kind":r.get::<_,String>(4)?,"robot_id":r.get::<_,Option<String>>(5)?,"season":r.get::<_,Option<i32>>(6)?},"status":r.get::<_,String>(7)?})))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let more = records.len() > limit;
    records.truncate(limit);
    Ok(SearchResult { records, more })
}
fn encode<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| Error::new("serialization", e))
}
fn decode<T: serde::de::DeserializeOwned>(value: &str) -> Result<T> {
    serde_json::from_str(value).map_err(|e| Error::new("invalid_catalog", e))
}
fn required(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::new("invalid_arguments", format!("Provide {name}")));
    }
    Ok(())
}
fn now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .to_string()
}
fn version(conn: &Connection) -> Result<i64> {
    Ok(
        conn.query_row("SELECT schema_version FROM catalog.library", [], |r| {
            r.get(0)
        })?,
    )
}
pub(crate) fn prepare(conn: &Connection) -> Result<()> {
    if version(conn)? == 5 {
        conn.execute_batch("BEGIN")?;
        conn.execute_batch(SCHEMA)?;
        conn.execute_batch("UPDATE catalog.library SET schema_version=6; COMMIT")?;
    }
    Ok(())
}
fn read_note(conn: &Connection, id: &str) -> Result<Note> {
    let records = conn
        .prepare("SELECT record_json FROM catalog.knowledge WHERE id=?")?
        .query_map([id], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    match records.as_slice() {
        [record] => decode(record),
        [] => Err(Error::new(
            "missing_entity",
            "Knowledge record does not exist",
        )),
        _ => Err(Error::new(
            "invalid_catalog",
            "Duplicate knowledge identity",
        )),
    }
}
fn read_operation(conn: &Connection, id: &str) -> Result<Option<Operation>> {
    if version(conn)? == 5 {
        return Ok(None);
    }
    let rows = conn
        .prepare("SELECT outcome_json FROM catalog.knowledge_operations WHERE operation_id=?")?
        .query_map([id], |r| r.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    match rows.as_slice() {
        [row] => {
            let operation: Operation = decode(row)?;
            if let Some(record) = &operation.record {
                let current = read_note(conn, &record.id).map_err(|error| {
                    if error.code == "missing_entity" {
                        invalid_operation()
                    } else {
                        error
                    }
                })?;
                validate_operation_record(conn, &operation, &current)?;
            }
            Ok(Some(operation))
        }
        [] => Ok(None),
        _ => Err(Error::new(
            "invalid_catalog",
            "Duplicate operation identity",
        )),
    }
}
fn robot_season(conn: &Connection, robot: &str) -> Result<i32> {
    let rows = conn
        .prepare("SELECT season FROM catalog.robots WHERE id=?")?
        .query_map([robot], |r| r.get::<_, i32>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    match rows.as_slice() {
        [season] => Ok(*season),
        _ => Err(Error::new(
            "missing_entity",
            "Choose a catalog robot identity",
        )),
    }
}
fn validate_evidence_value(logical_type: &str, value: &Value) -> Result<()> {
    if value.is_null() {
        return Ok(());
    }
    if let Some(element_type) = logical_type.strip_suffix("[]") {
        let elements = value.as_array().ok_or_else(|| {
            Error::new("invalid_arguments", "List evidence requires array values")
        })?;
        for element in elements {
            validate_evidence_value(element_type, element)?;
        }
    } else if (["BIGINT", "UBIGINT", "HUGEINT", "UHUGEINT"].contains(&logical_type)
        || logical_type.starts_with("DECIMAL"))
        && !value.is_string()
    {
        return Err(Error::new(
            "invalid_arguments",
            "Exact integer and decimal evidence requires string values",
        ));
    }
    Ok(())
}

fn invalid_operation() -> Error {
    Error::new("invalid_catalog", "Invalid knowledge operation result")
}

fn validate_operation_record(
    conn: &Connection,
    operation: &Operation,
    current: &Note,
) -> Result<()> {
    let record = operation.record.as_ref().ok_or_else(invalid_operation)?;
    let request = &operation.request;
    let expected_revision = match (&request.id, request.expected_revision) {
        (None, None) => 1,
        (Some(id), Some(revision)) if id == &record.id && revision >= 1 => {
            revision.checked_add(1).ok_or_else(invalid_operation)?
        }
        _ => return Err(invalid_operation()),
    };
    if operation.error.is_some()
        || record.id != current.id
        || record.id.len() != 32
        || !record.id.bytes().all(|b| b.is_ascii_hexdigit())
        || record.revision != expected_revision
        || record.revision > current.revision
        || record.created_at.is_empty()
        || record.updated_at.is_empty()
        || record.created_at != current.created_at
        || (record.revision == current.revision && record != current)
    {
        return Err(invalid_operation());
    }
    // Saving can expire an unchanged prior confirmation on a substantive update.
    // Every other submitted field must survive verbatim in the original result.
    let mut expected_input = request.note.clone();
    if record.input != expected_input
        && request.id.is_some()
        && expected_input.confirmation.is_some()
        && record.input.confirmation.is_none()
        && record.input.status == Status::Inferred
    {
        expected_input.confirmation = None;
        expected_input.status = Status::Inferred;
    }
    if record.input != expected_input {
        return Err(invalid_operation());
    }
    validate_input(conn, &record.input).map_err(|_| invalid_operation())
}

fn validate_input(conn: &Connection, input: &NoteInput) -> Result<()> {
    if input.title.len() > 256 || input.claim.len() > 16_384 {
        return Err(Error::new(
            "invalid_arguments",
            "Use a title at most 256 bytes and a claim at most 16 KiB",
        ));
    }
    for (text, name) in [
        (&input.title, "a title"),
        (&input.claim, "a claim"),
        (
            &input.applicability_basis,
            "source support for applicability",
        ),
    ] {
        required(text, name)?;
    }
    match &input.scope {
        Scope::Robot { robot_id } => {
            robot_season(conn, robot_id)?;
        }
        Scope::Season { season } if !(1900..=9999).contains(season) => {
            return Err(Error::new(
                "invalid_arguments",
                "Use a season from 1900 through 9999",
            ));
        }
        _ => {}
    }
    if input.evidence.is_empty() {
        return Err(Error::new(
            "invalid_arguments",
            "Retain at least one source excerpt",
        ));
    }
    for evidence in &input.evidence {
        for (text, name) in [
            (&evidence.excerpt, "a source excerpt"),
            (&evidence.attribution, "source attribution"),
            (&evidence.captured_at, "capture time"),
        ] {
            required(text, name)?;
        }
        match (&evidence.kind, &evidence.telemetry) {
            (EvidenceKind::Telemetry, Some(t)) => {
                required(&t.sql, "executed SQL")?;
                required(&t.outcome, "original query outcome")?;
                if t.robot_ids.is_empty()
                    || t.session_ids.is_empty()
                    || t.source_ids.is_empty()
                    || t.columns.is_empty()
                    || t.rows.iter().any(|row| row.len() != t.columns.len())
                {
                    return Err(Error::new(
                        "invalid_arguments",
                        "Telemetry needs contributing identities and ordered typed result columns/rows",
                    ));
                }
                for col in &t.columns {
                    required(&col.logical_type, "logical type")?;
                    required(&col.encoding, "value encoding")?;
                }
                // Exact decimal types must remain strings even if JSON numbers could hold a small sample.
                for row in &t.rows {
                    for (column, value) in t.columns.iter().zip(row) {
                        validate_evidence_value(&column.logical_type, value)?;
                    }
                }
            }
            (EvidenceKind::Telemetry, None) => {
                return Err(Error::new(
                    "invalid_arguments",
                    "Retain executed telemetry evidence",
                ));
            }
            (_, Some(_)) => {
                return Err(Error::new(
                    "invalid_arguments",
                    "Telemetry evidence must use telemetry kind",
                ));
            }
            _ => {}
        }
    }
    if input.status == Status::Confirmed {
        let confirmation = input.confirmation.as_ref().ok_or_else(|| {
            Error::new(
                "confirmation_required",
                "Retain explicit user confirmation of the resulting claim and scope",
            )
        })?;
        for (text, name) in [
            (&confirmation.statement, "the user's confirmation"),
            (&confirmation.attribution, "user attribution"),
            (&confirmation.confirmed_at, "confirmation time"),
        ] {
            required(text, name)?;
        }
        if confirmation.claim != input.claim || confirmation.scope != input.scope {
            return Err(Error::new(
                "confirmation_required",
                "Confirmation must identify the resulting claim and scope",
            ));
        }
    } else if input.confirmation.is_some() {
        return Err(Error::new(
            "invalid_arguments",
            "Inferred notes cannot carry active confirmation",
        ));
    }
    Ok(())
}
impl Library {
    pub fn knowledge_get(&self, id: &str, c: &Control) -> Result<Note> {
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        if version(&conn)? == 5 {
            return Err(Error::new(
                "missing_entity",
                "Knowledge record does not exist",
            ));
        }
        read_note(&conn, id)
    }
    pub fn knowledge_operation(&self, id: &str, c: &Control) -> Result<Operation> {
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        read_operation(&conn,id)?.ok_or_else(|| Error::new("missing_entity","Operation is not committed; retain the request and reconcile after any active writer finishes"))
    }
    pub fn knowledge_search(
        &self,
        text: &str,
        robot: Option<&str>,
        season: Option<i32>,
        all: bool,
        limit: usize,
        c: &Control,
    ) -> Result<SearchResult> {
        if !(1..=100).contains(&limit)
            || text.len() > 4096
            || (all && (robot.is_some() || season.is_some()))
            || (!all && robot.is_none() && season.is_none())
        {
            return Err(Error::new(
                "invalid_arguments",
                "Choose robot, season or explicit all-record maintenance, and limit 1–100",
            ));
        }
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        let _interrupt = InterruptGuard::start(&conn, c)?;
        conn.execute_batch("BEGIN")?;
        let season = if let Some(robot) = robot {
            let stored = robot_season(&conn, robot)?;
            if season.is_some_and(|s| s != stored) {
                return Err(Error::new(
                    "scope_conflict",
                    "Robot belongs to a different season",
                ));
            }
            Some(stored)
        } else {
            season
        };
        if version(&conn)? == 5 {
            return Ok(SearchResult {
                records: vec![],
                more: false,
            });
        }
        search_records(&conn, text, robot, season, all, limit)
    }
    pub fn knowledge_inspect(
        &self,
        filter: &InspectFilter,
        selected: Option<&str>,
        c: &Control,
    ) -> Result<Inspection> {
        if filter.text.len() > 4096 {
            return Err(Error::new(
                "invalid_arguments",
                "Search must fit 4096 bytes. Shorten the search and retry.",
            ));
        }
        let _life = self.lifecycle(c)?;
        // Establish emptiness without initializing storage, while excluding library reset.
        // Fallible probes preserve access errors instead of reporting empty success.
        if self.root.join("reset-in-progress").try_exists()? {
            return Err(Error::new(
                "reset_failed",
                "Library deletion did not finish. Choose Delete library to finish deleting it.",
            ));
        }
        if !self.root.join("catalog.sqlite").try_exists()? {
            return Ok(Inspection {
                matches: SearchResult {
                    records: vec![],
                    more: false,
                },
                has_knowledge: false,
                seasons: vec![],
                selected: None,
            });
        }
        let conn = self.connect(true, c)?;
        let _interrupt = InterruptGuard::start(&conn, c)?;
        conn.execute_batch("BEGIN")?;
        let (robot, season, all) = match &filter.scope {
            Some(Scope::Robot { robot_id }) => (
                Some(robot_id.as_str()),
                Some(robot_season(&conn, robot_id)?),
                false,
            ),
            Some(Scope::Season { season }) => (None, Some(*season), false),
            _ => (None, None, true),
        };
        if version(&conn)? == 5 {
            return Ok(Inspection {
                matches: SearchResult {
                    records: vec![],
                    more: false,
                },
                has_knowledge: false,
                seasons: vec![],
                selected: None,
            });
        }
        let has_knowledge =
            conn.query_row("SELECT EXISTS(SELECT 1 FROM catalog.knowledge)", [], |r| {
                r.get(0)
            })?;
        let seasons = conn.prepare("SELECT DISTINCT season FROM catalog.knowledge WHERE scope_kind='season' UNION SELECT season FROM catalog.robots ORDER BY season")?.query_map([], |r| r.get(0))?.collect::<std::result::Result<Vec<_>, _>>()?;
        let matches = search_records(&conn, &filter.text, robot, season, all, 100)?;
        // Membership is independent of the bounded first page and uses the identical predicate.
        let selected = if let Some(id) = selected {
            let sql =
                format!("SELECT record_json FROM catalog.knowledge WHERE id=? AND ({MATCHES})");
            let rows = conn
                .prepare(&sql)?
                .query_map(
                    params![id, filter.text, filter.text, all, robot, season],
                    |r| r.get::<_, String>(0),
                )?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            match rows.as_slice() {
                [] => None,
                [row] => Some(decode(row)?),
                _ => {
                    return Err(Error::new(
                        "invalid_catalog",
                        "Duplicate knowledge identity",
                    ));
                }
            }
        } else {
            None
        };
        Ok(Inspection {
            matches,
            has_knowledge,
            seasons,
            selected,
        })
    }

    pub fn knowledge_save(&self, request: &SaveRequest, c: &Control) -> Result<Note> {
        self.knowledge_save_inner(request, c, false, false)
    }
    fn knowledge_save_inner(
        &self,
        request: &SaveRequest,
        c: &Control,
        fail_before_commit: bool,
        lose_ack: bool,
    ) -> Result<Note> {
        required(&request.operation_id, "a stable operation identity")?;
        let serialized = encode(request)?;
        if serialized.len() > MAX_REQUEST_BYTES || request.operation_id.len() > 128 {
            return Err(Error::new(
                "invalid_arguments",
                "Knowledge requests must fit 1 MiB; operation IDs at most 128 bytes",
            ));
        }
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let conn = self.connect(false, c)?;
        prepare(&conn)?;
        if let Some(previous) = read_operation(&conn, &request.operation_id)? {
            if encode(&previous.request)? != serialized {
                return Err(Error::new(
                    "operation_reused",
                    "Operation identity already has different input; inspect it and use a new identity for deliberate edits",
                ));
            }
            return previous.result();
        }
        let interrupt = InterruptGuard::start(&conn, c)?;
        conn.execute_batch("BEGIN")?;
        let result = (|| -> Result<Note> {
            if request.id.is_some() != request.expected_revision.is_some() {
                return Err(Error::new(
                    "invalid_arguments",
                    "Updates require a record ID and expected revision; creates require neither",
                ));
            }
            let old = request
                .id
                .as_ref()
                .map(|id| read_note(&conn, id))
                .transpose()?;
            if let Some(old) = &old {
                if Some(old.revision) != request.expected_revision {
                    let mut error = Error::new(
                        "stale_revision",
                        "Knowledge changed; inspect the current record and deliberately resubmit retained edits with a new operation ID",
                    );
                    error.details = Some(
                        json!({"current_revision":old.revision,"id":old.id,"submitted_input":request}),
                    );
                    return Err(error);
                }
            }
            let mut input = request.note.clone();
            if let Some(old) = &old {
                let substantive = old.input.claim != input.claim
                    || old.input.scope != input.scope
                    || old.input.evidence != input.evidence
                    || old.input.limits != input.limits
                    || old.input.applicability_basis != input.applicability_basis;
                if substantive
                    && input.confirmation.is_some()
                    && input.confirmation == old.input.confirmation
                {
                    input.confirmation = None;
                    input.status = Status::Inferred;
                }
            }
            validate_input(&conn, &input)?;
            let time = now();
            Ok(Note {
                id: old.as_ref().map(|o| o.id.clone()).unwrap_or_else(id),
                revision: old.as_ref().map(|o| o.revision + 1).unwrap_or(1),
                created_at: old
                    .as_ref()
                    .map(|o| o.created_at.clone())
                    .unwrap_or_else(|| time.clone()),
                updated_at: time,
                input,
            })
        })();
        let operation = Operation {
            operation_id: request.operation_id.clone(),
            request: request.clone(),
            record: result.as_ref().ok().cloned(),
            error: result.as_ref().err().cloned(),
        };
        if let Ok(note) = &result {
            let (kind, robot, season) = match &note.input.scope {
                Scope::Robot { robot_id } => ("robot", Some(robot_id.as_str()), None),
                Scope::Season { season } => ("season", None, Some(*season)),
                Scope::Global => ("global", None, None),
            };
            conn.execute("DELETE FROM catalog.knowledge WHERE id=?", [&note.id])?;
            conn.execute(
                "INSERT INTO catalog.knowledge VALUES (?,?,?,?,?,?,?,?,?)",
                params![
                    note.id,
                    note.revision,
                    note.input.title,
                    note.input.claim,
                    kind,
                    robot,
                    season,
                    if note.input.status == Status::Confirmed {
                        "confirmed"
                    } else {
                        "inferred"
                    },
                    encode(note)?
                ],
            )?;
        }
        conn.execute(
            "INSERT INTO catalog.knowledge_operations VALUES (?,?,?)",
            params![request.operation_id, serialized, encode(&operation)?],
        )?;
        conn.execute_batch("UPDATE catalog.library SET modified_sequence=modified_sequence+1")?;
        c.check()?;
        if fail_before_commit {
            return Err(Error::new("injected_failure", "Interrupted before commit"));
        }
        let commit = conn.execute_batch("COMMIT");
        drop(interrupt);
        drop(conn);
        if commit.is_err() || lose_ack {
            // An independent connection and deadline distinguish acknowledgement loss from failure.
            let reconciliation = Control::new(Duration::from_secs(5));
            return match self
                .connect(true, &reconciliation)
                .and_then(|conn| read_operation(&conn, &request.operation_id))
            {
                Ok(Some(operation)) => operation.result(),
                Ok(None) => Err(Error::new(
                    "commit_failed",
                    "Operation did not commit; retained input can be retried with the same identity",
                )),
                Err(error) => {
                    let mut uncertain = Error::new(
                        "commit_uncertain",
                        "Could not confirm publication; inspect operation identity before reporting saved or resubmitting",
                    );
                    uncertain.details = Some(
                        json!({"operation_id":request.operation_id,"cause":error,"submitted_input":request}),
                    );
                    Err(uncertain)
                }
            };
        }
        result
    }
}

pub(crate) fn validate(conn: &Connection) -> Result<()> {
    if version(conn)? == 5 {
        return Ok(());
    }
    let records = conn
        .prepare("SELECT id,revision,record_json,title,claim,scope_kind,robot_id,season,status FROM catalog.knowledge")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                json!({"title":r.get::<_,String>(3)?,"claim":r.get::<_,String>(4)?,"kind":r.get::<_,String>(5)?,"robot_id":r.get::<_,Option<String>>(6)?,"season":r.get::<_,Option<i32>>(7)?,"status":r.get::<_,String>(8)?}),
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut ids = std::collections::HashSet::new();
    let mut current_notes = std::collections::HashMap::new();
    for (id, revision, record, metadata) in records {
        let note: Note = decode(&record)?;
        let (kind, robot, season) = match &note.input.scope {
            Scope::Robot { robot_id } => ("robot", Some(robot_id.as_str()), None),
            Scope::Season { season } => ("season", None, Some(*season)),
            Scope::Global => ("global", None, None),
        };
        if metadata
            != json!({"title":note.input.title,"claim":note.input.claim,"kind":kind,"robot_id":robot,"season":season,"status":note.input.status})
        {
            return Err(Error::new(
                "invalid_catalog",
                "Knowledge search metadata does not match retained records",
            ));
        }
        if !ids.insert(id.clone())
            || id.len() != 32
            || !id.bytes().all(|b| b.is_ascii_hexdigit())
            || note.id != id
            || note.revision != revision
            || revision < 1
        {
            return Err(Error::new(
                "invalid_catalog",
                "Invalid knowledge identity/revision",
            ));
        }
        validate_input(conn, &note.input)?;
        current_notes.insert(id, note);
    }
    let operations = conn
        .prepare("SELECT operation_id,request_json,outcome_json FROM catalog.knowledge_operations")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    ids.clear();
    for (id, request, outcome) in operations {
        let operation: Operation = decode(&outcome)?;
        if !ids.insert(id.clone())
            || operation.operation_id != id
            || operation.request.operation_id != id
            || encode(&operation.request)? != request
            || operation.record.is_some() == operation.error.is_some()
        {
            return Err(Error::new(
                "invalid_catalog",
                "Invalid knowledge operation ledger",
            ));
        }
        if let Some(record) = &operation.record {
            let current = current_notes
                .get(&record.id)
                .ok_or_else(invalid_operation)?;
            validate_operation_record(conn, &operation, current)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(scope: Scope) -> SaveRequest {
        SaveRequest {
            operation_id: id(),
            id: None,
            expected_revision: None,
            note: NoteInput {
                title: "Definition".into(),
                claim: "Speed is source-local".into(),
                limits: "No cross-source carry".into(),
                scope,
                applicability_basis: "Explicit definition in retained user statement".into(),
                status: Status::Inferred,
                evidence: vec![Evidence {
                    kind: EvidenceKind::UserStatement,
                    excerpt: "For these tests speed is source-local for all robots.".into(),
                    attribution: "Fixture user".into(),
                    captured_at: "2026-11-15T00:00:00Z".into(),
                    limits: "Fixture only".into(),
                    telemetry: None,
                    reference: Some("missing-conversation.txt".into()),
                }],
                confirmation: None,
            },
        }
    }
    #[test]
    fn knowledge_nested_decimal_evidence_matches_query_values() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        let control = Control::default();
        library.initialize(&control).unwrap();
        let sql = "SELECT [1.20::DECIMAL(10,2), NULL] AS decimals, [[2.30::DECIMAL(10,2),NULL],NULL,[]] AS nested, NULL::DECIMAL(10,2)[][] AS absent";
        let result = library
            .query(sql, query::Limits::default(), &control)
            .unwrap();
        assert_eq!(result.columns[0].logical_type, "DECIMAL(10,2)[]");
        assert_eq!(result.columns[1].logical_type, "DECIMAL(10,2)[][]");
        assert_eq!(
            result.rows,
            vec![vec![
                json!(["1.20", null]),
                json!([["2.30", null], null, []]),
                Value::Null
            ]]
        );
        let mut request = request(Scope::Global);
        let evidence = &mut request.note.evidence[0];
        evidence.kind = EvidenceKind::Telemetry;
        evidence.telemetry = Some(TelemetryEvidence {
            sql: sql.into(),
            run_id: Some(result.run_id),
            snapshot_id: Some(result.snapshot_id),
            robot_ids: vec!["fixture".into()],
            session_ids: vec!["fixture".into()],
            source_ids: vec!["fixture".into()],
            columns: result
                .columns
                .iter()
                .map(|c| EvidenceColumn {
                    name: c.name.clone(),
                    logical_type: c.logical_type.clone(),
                    encoding: c.encoding.into(),
                })
                .collect(),
            rows: result.rows.clone(),
            is_excerpt: false,
            complete: true,
            outcome: "complete".into(),
            limits: "Constant typed-value regression".into(),
        });
        let saved = library.knowledge_save(&request, &control).unwrap();
        assert_eq!(
            saved.input.evidence[0].telemetry.as_ref().unwrap().rows,
            result.rows
        );
        let conn = library.connect(true, &control).unwrap();
        for nested in [false, true] {
            let mut invalid = request.note.clone();
            let row = &mut invalid.evidence[0].telemetry.as_mut().unwrap().rows[0];
            if nested {
                row[1][0][0] = json!(2.3);
            } else {
                row[0][0] = json!(1.2);
            }
            assert_eq!(
                validate_input(&conn, &invalid).unwrap_err().code,
                "invalid_arguments"
            );
        }
        assert!(
            validate_evidence_value("BIGINT[][]", &json!([["9007199254740993", null], null]))
                .is_ok()
        );
        assert!(validate_evidence_value("BIGINT[][]", &json!([[9007199254740993u64]])).is_err());
    }

    #[test]
    fn knowledge_operation_validation_preserves_original_replays_and_rejects_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        let control = Control::default();
        library.initialize(&control).unwrap();
        let mut create = request(Scope::Global);
        create.note.status = Status::Confirmed;
        create.note.confirmation = Some(Confirmation {
            statement: "I confirm this globally".into(),
            attribution: "Fixture user".into(),
            confirmed_at: "2026-11-15".into(),
            claim: create.note.claim.clone(),
            scope: Scope::Global,
        });
        let first = library.knowledge_save(&create, &control).unwrap();
        let mut update = create.clone();
        update.operation_id = id();
        update.id = Some(first.id.clone());
        update.expected_revision = Some(1);
        update.note.limits = "Revised limit expires the old confirmation".into();
        let second = library.knowledge_save(&update, &control).unwrap();
        assert_eq!(second.input.status, Status::Inferred);
        let mut latest = update.clone();
        latest.operation_id = id();
        latest.expected_revision = Some(2);
        latest.note = second.input.clone();
        latest.note.title = "Current title".into();
        let third = library.knowledge_save(&latest, &control).unwrap();
        assert_eq!(library.knowledge_save(&create, &control).unwrap(), first);
        assert_eq!(library.knowledge_save(&update, &control).unwrap(), second);
        assert_eq!(library.knowledge_save(&latest, &control).unwrap(), third);
        let conn = library.connect(false, &control).unwrap();
        validate(&conn).unwrap();
        for case in 0..5 {
            let mut operation = read_operation(
                &conn,
                if case == 4 {
                    &latest.operation_id
                } else {
                    &create.operation_id
                },
            )
            .unwrap()
            .unwrap();
            let record = operation.record.as_mut().unwrap();
            match case {
                0 => record.id = id(),
                1 => record.revision = 99,
                2 => record.input.claim = "Fabricated result".into(),
                3 => record.created_at = "Different creation".into(),
                _ => {
                    record.input.title = "Does not match current record".into();
                    operation.request.note.title = record.input.title.clone();
                }
            }
            conn.execute_batch("BEGIN").unwrap();
            conn.execute("UPDATE catalog.knowledge_operations SET request_json=?,outcome_json=? WHERE operation_id=?",params![encode(&operation.request).unwrap(),encode(&operation).unwrap(),operation.operation_id]).unwrap();
            assert_eq!(
                validate(&conn).unwrap_err().code,
                "invalid_catalog",
                "case {case}"
            );
            assert_eq!(
                read_operation(&conn, &operation.operation_id)
                    .unwrap_err()
                    .code,
                "invalid_catalog",
                "case {case}"
            );
            conn.execute_batch("ROLLBACK").unwrap();
        }
        validate(&conn).unwrap();
    }

    #[test]
    fn knowledge_inspection_scope_bounds_revision_and_schema_are_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let l = Library::open(dir.path()).unwrap();
        let c = Control::default();
        let a = l.create_robot("A", 2026, None, &c).unwrap();
        let b = l.create_robot("B", 2026, None, &c).unwrap();
        let other = l.create_robot("Other", 2025, None, &c).unwrap();
        assert!(
            !l.knowledge_inspect(&InspectFilter::default(), None, &c)
                .unwrap()
                .has_knowledge
        );
        let mut notes = Vec::new();
        for scope in [
            Scope::Robot {
                robot_id: a.clone(),
            },
            Scope::Robot {
                robot_id: b.clone(),
            },
            Scope::Robot { robot_id: other },
            Scope::Season { season: 2026 },
            Scope::Season { season: 2025 },
            Scope::Global,
            Scope::Season { season: 2042 },
        ] {
            notes.push(l.knowledge_save(&request(scope), &c).unwrap());
        }
        for (scope, expected) in [
            (None, vec![0, 1, 2, 3, 4, 5, 6]),
            (Some(Scope::Robot { robot_id: a }), vec![0, 3, 5]),
            (Some(Scope::Robot { robot_id: b }), vec![1, 3, 5]),
            (Some(Scope::Season { season: 2026 }), vec![3, 5]),
            (Some(Scope::Season { season: 2042 }), vec![5, 6]),
        ] {
            let filter = InspectFilter {
                text: "source-local".into(),
                scope,
            };
            let page = l
                .knowledge_inspect(&filter, Some(&notes[0].id), &c)
                .unwrap();
            assert!(page.has_knowledge);
            assert!(page.seasons.contains(&2042));
            assert_eq!(page.matches.records.len(), expected.len());
            for (i, note) in notes.iter().enumerate() {
                assert_eq!(
                    page.matches.records.iter().any(|r| r["id"] == note.id),
                    expected.contains(&i)
                );
            }
            assert_eq!(page.selected.is_some(), expected.contains(&0));
        }
        let mut selected = notes[5].clone();
        // A small bulk fixture exercises the fixed 100-record boundary without 101 writer launches.
        {
            let conn = l.connect(false, &c).unwrap();
            for i in 0..101 {
                let mut note = notes[5].clone();
                note.id = format!("{i:032x}");
                conn.execute(
                    "INSERT INTO catalog.knowledge VALUES (?,?,?,?,?,?,?,?,?)",
                    params![
                        note.id,
                        note.revision,
                        note.input.title,
                        note.input.claim,
                        "global",
                        Option::<String>::None,
                        Option::<i32>::None,
                        "inferred",
                        encode(&note).unwrap()
                    ],
                )
                .unwrap();
            }
            selected.id = "ffffffffffffffffffffffffffffffff".into();
            conn.execute(
                "INSERT INTO catalog.knowledge VALUES (?,?,?,?,?,?,?,?,?)",
                params![
                    selected.id,
                    selected.revision,
                    selected.input.title,
                    selected.input.claim,
                    "global",
                    Option::<String>::None,
                    Option::<i32>::None,
                    "inferred",
                    encode(&selected).unwrap()
                ],
            )
            .unwrap();
        }
        let page = l
            .knowledge_inspect(&InspectFilter::default(), Some(&selected.id), &c)
            .unwrap();
        assert!(page.matches.more);
        assert_eq!(page.matches.records.len(), 100);
        assert!(!page.matches.records.iter().any(|r| r["id"] == selected.id));
        assert_eq!(page.selected, Some(selected.clone()));
        let hidden = l
            .knowledge_inspect(
                &InspectFilter {
                    text: "not present".into(),
                    ..Default::default()
                },
                Some(&selected.id),
                &c,
            )
            .unwrap();
        assert!(hidden.has_knowledge);
        assert!(hidden.matches.records.is_empty());
        assert!(hidden.selected.is_none());
        let mut update = request(Scope::Global);
        update.id = Some(selected.id.clone());
        update.expected_revision = Some(1);
        update.note.claim = "New committed claim".into();
        let updated = l.knowledge_save(&update, &c).unwrap();
        assert_eq!(
            l.knowledge_inspect(&InspectFilter::default(), Some(&selected.id), &c)
                .unwrap()
                .selected,
            Some(updated)
        );
        {
            let conn = l.connect(false, &c).unwrap();
            conn.execute_batch("UPDATE catalog.library SET schema_version=999")
                .unwrap();
        }
        let path = l.root.join("catalog.sqlite");
        let before = std::fs::read(&path).unwrap();
        assert_eq!(
            l.knowledge_inspect(&InspectFilter::default(), None, &c)
                .unwrap_err()
                .code,
            "unsupported_schema"
        );
        assert_eq!(std::fs::read(path).unwrap(), before);
    }

    #[test]
    fn knowledge_scope_confirmation_retry_and_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let l = Library::open(dir.path()).unwrap();
        let c = Control::default();
        let a = l.create_robot("A", 2026, None, &c).unwrap();
        let b = l.create_robot("B", 2026, None, &c).unwrap();
        let other = l.create_robot("Other", 2025, None, &c).unwrap();
        let mut saved = Vec::new();
        for scope in [
            Scope::Robot {
                robot_id: a.clone(),
            },
            Scope::Robot {
                robot_id: b.clone(),
            },
            Scope::Robot {
                robot_id: other.clone(),
            },
            Scope::Season { season: 2026 },
            Scope::Season { season: 2025 },
            Scope::Global,
        ] {
            saved.push(l.knowledge_save(&request(scope), &c).unwrap());
        }
        let result = l
            .knowledge_search("", Some(&a), None, false, 100, &c)
            .unwrap();
        let ids: Vec<_> = result
            .records
            .iter()
            .map(|r| r["id"].as_str().unwrap())
            .collect();
        for (i, note) in saved.iter().enumerate() {
            assert_eq!(ids.contains(&note.id.as_str()), [0, 3, 5].contains(&i));
        }
        assert_eq!(
            l.knowledge_search("", None, Some(2026), false, 100, &c)
                .unwrap()
                .records
                .len(),
            2
        );
        assert!(
            l.knowledge_search("", Some(&a), Some(2025), false, 100, &c)
                .is_err()
        );
        assert!(l.knowledge_search("", None, None, false, 100, &c).is_err());
        assert!(
            l.knowledge_search("", None, None, true, 1, &c)
                .unwrap()
                .more
        );
        assert!(
            l.knowledge_search("nonexistent", Some(&a), None, false, 10, &c)
                .unwrap()
                .records
                .is_empty()
        );
        let mut req = request(Scope::Robot { robot_id: a });
        for missing_claim in [true, false] {
            let mut invalid = req.clone();
            invalid.operation_id = id();
            if missing_claim {
                invalid.note.claim.clear();
            } else {
                invalid.note.evidence.clear();
            }
            assert_eq!(
                l.knowledge_save(&invalid, &c).unwrap_err().code,
                "invalid_arguments"
            );
            assert_eq!(
                encode(
                    &l.knowledge_operation(&invalid.operation_id, &c)
                        .unwrap()
                        .request
                )
                .unwrap(),
                encode(&invalid).unwrap()
            );
            assert_eq!(
                l.knowledge_search("", None, None, true, 100, &c)
                    .unwrap()
                    .records
                    .len(),
                6
            );
        }
        req.note.status = Status::Confirmed;
        assert_eq!(
            l.knowledge_save(&req, &c).unwrap_err().code,
            "confirmation_required"
        );
        req.operation_id = id();
        req.note.confirmation = Some(Confirmation {
            statement: "I confirm this claim for this robot".into(),
            attribution: "User".into(),
            confirmed_at: "2026-11-15".into(),
            claim: req.note.claim.clone(),
            scope: req.note.scope.clone(),
        });
        let first = l.knowledge_save(&req, &c).unwrap();
        assert_eq!(l.knowledge_save(&req, &c).unwrap().id, first.id);
        req.note.title = "Different".into();
        assert_eq!(
            l.knowledge_save(&req, &c).unwrap_err().code,
            "operation_reused"
        );
        req.operation_id = id();
        req.id = Some(first.id.clone());
        req.expected_revision = Some(1);
        let second = l.knowledge_save(&req, &c).unwrap();
        assert_eq!(second.input.status, Status::Confirmed);
        let mut stale = req.clone();
        stale.operation_id = id();
        stale.note.claim = "Contradictory retained edit".into();
        let err = l.knowledge_save(&stale, &c).unwrap_err();
        assert_eq!(err.code, "stale_revision");
        assert_eq!(err.details.unwrap()["current_revision"], 2);
        assert_eq!(
            l.knowledge_operation(&stale.operation_id, &c)
                .unwrap()
                .request
                .note
                .claim,
            stale.note.claim
        );
        req.operation_id = id();
        req.expected_revision = Some(2);
        req.note.limits = "Changed limits".into();
        let third = l.knowledge_save(&req, &c).unwrap();
        assert_eq!(third.input.status, Status::Inferred);
        assert!(third.input.confirmation.is_none());
        assert_eq!(l.knowledge_get(&first.id, &c).unwrap().revision, 3);
    }
    #[test]
    fn knowledge_upgrade_failure_ack_and_backup() {
        let dir = tempfile::tempdir().unwrap();
        let l = Library::open(dir.path().join("library")).unwrap();
        let c = Control::default();
        l.create_robot("A", 2026, None, &c).unwrap();
        {
            let conn = l.connect(false, &c).unwrap();
            conn.execute_batch("DROP TABLE catalog.history; DROP TABLE catalog.history_operations; DROP TABLE catalog.knowledge; DROP TABLE catalog.knowledge_operations; UPDATE catalog.library SET schema_version=5").unwrap();
        }
        assert!(
            l.knowledge_search("", None, None, true, 10, &c)
                .unwrap()
                .records
                .is_empty()
        );
        assert_eq!(version(&l.connect(true, &c).unwrap()).unwrap(), 5);
        // Closing a connection after DDL but before the version/commit rolls back the upgrade.
        {
            let conn = l.connect(false, &c).unwrap();
            conn.execute_batch("BEGIN").unwrap();
            conn.execute_batch(SCHEMA).unwrap();
        }
        assert_eq!(version(&l.connect(true, &c).unwrap()).unwrap(), 5);
        assert!(
            l.knowledge_search("", None, None, true, 10, &c)
                .unwrap()
                .records
                .is_empty()
        );

        let legacy = dir.path().join("legacy");
        l.backup(&legacy, &c).unwrap();
        Library::restore(&legacy, dir.path().join("legacy-restored"), &c).unwrap();
        let mut req = request(Scope::Global);
        req.note.status = Status::Confirmed;
        req.note.confirmation = Some(Confirmation {
            statement: "I confirm the fixture definition globally".into(),
            attribution: "Fixture user".into(),
            confirmed_at: "2026-11-15T00:00:00Z".into(),
            claim: req.note.claim.clone(),
            scope: req.note.scope.clone(),
        });
        assert!(l.knowledge_save_inner(&req, &c, true, false).is_err());
        assert_eq!(
            l.knowledge_operation(&req.operation_id, &c)
                .unwrap_err()
                .code,
            "missing_entity"
        );
        let saved = l.knowledge_save_inner(&req, &c, false, true).unwrap();
        assert_eq!(l.knowledge_save(&req, &c).unwrap().revision, 1);
        let backup = dir.path().join("archive");
        l.backup(&backup, &c).unwrap();
        let dest = dir.path().join("restored");
        Library::restore(&backup, &dest, &c).unwrap();
        let restored = Library::open(dest).unwrap();
        assert_eq!(
            encode(&restored.knowledge_get(&saved.id, &c).unwrap()).unwrap(),
            encode(&saved).unwrap()
        );
        assert_eq!(restored.knowledge_save(&req, &c).unwrap().id, saved.id);
        {
            let conn = restored.connect(false, &c).unwrap();
            conn.execute_batch("UPDATE catalog.knowledge SET scope_kind='robot'")
                .unwrap();
        }
        assert!(
            restored
                .backup(dir.path().join("corrupt-backup"), &c)
                .is_err()
        );
    }
    #[test]
    fn knowledge_concurrent_edits_leave_one_complete_revision() {
        let dir = tempfile::tempdir().unwrap();
        let l = Library::open(dir.path()).unwrap();
        let c = Control::default();
        l.initialize(&c).unwrap();
        let req = request(Scope::Global);
        let first = l.knowledge_save(&req, &c).unwrap();
        let snapshot = l.snapshot(&c).unwrap();
        let previous = snapshot
            .execute(
                "SELECT claim FROM catalog.knowledge",
                query::Limits::default(),
                &c,
            )
            .unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
        let mut workers = Vec::new();
        for label in ["one", "two"] {
            let l = l.clone();
            let barrier = barrier.clone();
            let mut req = req.clone();
            req.id = Some(first.id.clone());
            req.expected_revision = Some(1);
            req.operation_id = id();
            req.note.claim = label.into();
            workers.push(std::thread::spawn(move || {
                barrier.wait();
                l.knowledge_save(&req, &Control::default())
            }));
        }
        barrier.wait();
        let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        assert_eq!(
            results
                .iter()
                .filter(|r| r.as_ref().is_err_and(|e| e.code == "stale_revision"))
                .count(),
            1
        );
        assert_eq!(l.knowledge_get(&first.id, &c).unwrap().revision, 2);
        assert_eq!(
            snapshot
                .execute(
                    "SELECT claim FROM catalog.knowledge",
                    query::Limits::default(),
                    &c
                )
                .unwrap()
                .rows,
            previous.rows
        );
    }
}
