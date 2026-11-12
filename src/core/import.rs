use super::*;
use duckdb::{appender_params_from_iter, params, types::Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{Read, Write},
};
use wpilog_polars::datalog::{DataLogReader, DataLogRecord};
pub mod review;
pub const HOOT_DECODER: &str = "hoot-polars@9e61d0695fd5b401fec48f2626d124a1d74bd984/raw-vendored";
pub const DECODER: &str = "wpilog-polars@fb2a65bae3a825692f5dfb43dd1f102385208977";
#[derive(Debug, Clone, Serialize)]
pub struct ImportOutcome {
    pub status: String,
    pub source_id: String,
    pub robot_id: String,
    pub observations: i64,
}
/// Permission applies only to the submitted import attempt.
#[derive(Debug, Clone, Copy, Default)]
pub struct ImportOptions {
    pub allow_additional_robot: bool,
}
/// An explicit destination never infers match identity or aligns clocks.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ImportDestination {
    CreateSession { label: String },
    AttachSession { session_id: String },
}
#[derive(Debug, Clone)]
pub struct ImportSelection {
    pub destination: ImportDestination,
    /// Only an explicitly selected directory establishes a shared run.
    pub run_directory: Option<PathBuf>,
}
struct Assignment {
    session: String,
    recording: String,
    label: Option<String>,
    run_directory: Option<PathBuf>,
}
pub fn hoot_evidence(path: &Path) -> serde_json::Value {
    let header = (|| -> Result<hoot_reader::HootHeader> {
        require_regular_file(path)?;
        let mut bytes = [0; hoot_reader::header::HEADER_LEN];
        File::open(path)?.read_exact(&mut bytes)?;
        Ok(hoot_reader::HootHeader::parse(&bytes)?)
    })();
    serde_json::json!({"filename_suggestion": path.file_stem().unwrap_or_default().to_string_lossy(), "header_evidence": header.as_ref().ok(), "header_error": header.as_ref().err(), "choices": ["create_session", "attach_session"], "association_inferred": false})
}
pub fn is_hoot(path: &Path) -> bool {
    path.extension()
        .is_some_and(|v| v.eq_ignore_ascii_case("hoot"))
}
/// Enumerate a declared run deterministically; arbitrary loose-file parents are never runs.
pub fn run_files(directory: &Path) -> Result<Vec<PathBuf>> {
    run_files_with_control(directory, &Control::default())
}
pub fn run_files_with_control(directory: &Path, c: &Control) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_run_files(directory, c, &mut files, &mut |_| Ok(()))?;
    files.sort();
    if files.is_empty() {
        return Err(Error::new(
            "invalid_arguments",
            "Selected run contains no Hoot files",
        ));
    }
    Ok(files)
}
// Keep discovered paths in the caller's buffer even if traversal stops.
fn collect_run_files(
    directory: &Path,
    c: &Control,
    files: &mut Vec<PathBuf>,
    discovered: &mut impl FnMut(&Path) -> Result<()>,
) -> Result<()> {
    c.check()?;
    for entry in std::fs::read_dir(directory)? {
        c.check()?;
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect_run_files(&entry.path(), c, files, discovered)?;
        } else if kind.is_file() && is_hoot(&entry.path()) {
            files.push(entry.path());
            discovered(files.last().unwrap())?;
            c.check()?;
        }
    }
    Ok(())
}
fn require_regular_file(path: &Path) -> Result<()> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(Error::new(
            "invalid_arguments",
            "Import input must be a regular file",
        ));
    }
    Ok(())
}

/// Content overlap is evidence for an explicit attachment choice, never proof
/// that the user intended to resume an earlier loose group.
fn loose_create_choice(
    conn: &duckdb::Connection,
    robot: &str,
    fingerprints: impl Iterator<Item = (String, i64)>,
) -> Result<Option<Error>> {
    let mut sessions = Vec::new();
    let mut has_new = false;
    let mut statement = conn.prepare("SELECT DISTINCT r.session_id FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id JOIN catalog.sessions session ON session.id=r.session_id WHERE s.robot_id=? AND session.robot_id=? AND s.sha256=? AND s.byte_length=?")?;
    for (digest, length) in fingerprints {
        let found = statement
            .query_map(params![robot, robot, digest, length], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        has_new |= found.is_empty();
        for session in found {
            if !sessions.contains(&session) {
                sessions.push(session);
            }
        }
    }
    if has_new && !sessions.is_empty() {
        sessions.sort();
        let mut error = Error::new(
            "required_choice",
            format!(
                "Loose input mixes committed and new content; explicitly attach to a session before importing. Committed sessions: {}",
                sessions.join(", ")
            ),
        );
        error.details = Some(
            serde_json::json!({"committed_session_ids": sessions, "choices": ["attach_session"]}),
        );
        return Ok(Some(error));
    }
    Ok(None)
}

fn hoot_value(value: hoot_reader::SignalValue) -> Value {
    use hoot_reader::SignalValue as H;
    match value {
        H::Raw(v) => Value::Blob(v),
        H::Boolean(v) => Value::Boolean(v),
        H::Int64(v) => Value::BigInt(v),
        H::Float32(v) => Value::Float(v),
        H::Float64(v) => Value::Double(v),
        H::String(v) => Value::Text(v),
        H::BooleanArray(v) => Value::List(v.into_iter().map(Value::Boolean).collect()),
        H::Int64Array(v) => Value::List(v.into_iter().map(Value::BigInt).collect()),
        H::Float32Array(v) => Value::List(v.into_iter().map(Value::Float).collect()),
        H::Float64Array(v) => Value::List(v.into_iter().map(Value::Double).collect()),
        H::StringArray(v) => Value::List(v.into_iter().map(Value::Text).collect()),
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct ImportFileResult {
    #[serde(serialize_with = "serialize_path_display")]
    pub path: PathBuf,
    #[serde(flatten)]
    pub outcome: ImportFileOutcome,
}
fn serialize_path_display<S: serde::Serializer>(
    path: &Path,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_str(&path.display())
}
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ImportFileOutcome {
    Completed { data: ImportOutcome },
    Failed { error: Error },
    NotAttempted { error: Error },
}
#[derive(Debug, Clone, Serialize)]
pub struct ImportBatchOutcome {
    pub complete: bool,
    pub files: Vec<ImportFileResult>,
}
struct Field {
    id: String,
    entry: u32,
    lifecycle: i64,
    name: String,
    declared: String,
    metadata: String,
    sql_type: &'static str,
}
#[derive(Default)]
struct MatchIdentity {
    event: Option<String>,
    number: Option<i64>,
    kind: Option<i64>,
}
fn retain_identity<T: PartialEq>(slot: &mut Option<T>, value: T) -> Result<()> {
    if slot.as_ref().is_some_and(|old| old != &value) {
        return Err(Error::new(
            "conflicting_metadata",
            "Conflicting authoritative match identity; source was not published",
        ));
    }
    *slot = Some(value);
    Ok(())
}
fn metadata_topic(name: &str) -> Option<(usize, &str)> {
    [
        "/DriverStation/",
        "/FMSInfo/",
        "NT:/FMSInfo/",
        "/NT/FMSInfo/",
    ]
    .iter()
    .enumerate()
    .find_map(|(index, prefix)| name.strip_prefix(prefix).map(|topic| (index, topic)))
}
fn sql_type(t: &str) -> &'static str {
    match t {
        "boolean" => "BOOLEAN",
        "int64" => "BIGINT",
        "float" => "FLOAT",
        "double" => "DOUBLE",
        "string" | "json" => "VARCHAR",
        "boolean[]" => "BOOLEAN[]",
        "int64[]" => "BIGINT[]",
        "float[]" => "FLOAT[]",
        "double[]" => "DOUBLE[]",
        "string[]" => "VARCHAR[]",
        _ => "BLOB",
    }
}
pub fn decode_value(r: &DataLogRecord<'_>, t: &str) -> Result<Value> {
    Ok(match t {
        "boolean" => Value::Boolean(r.get_boolean()?),
        "int64" => Value::BigInt(r.get_integer()?),
        "float" => Value::Float(r.get_float()?),
        "double" => Value::Double(r.get_double()?),
        "string" | "json" => Value::Text(r.get_string()),
        "boolean[]" => Value::List(
            r.get_boolean_array()
                .into_iter()
                .map(Value::Boolean)
                .collect(),
        ),
        "int64[]" => Value::List(
            r.get_integer_array()?
                .into_iter()
                .map(Value::BigInt)
                .collect(),
        ),
        "float[]" => Value::List(r.get_float_array()?.into_iter().map(Value::Float).collect()),
        "double[]" => Value::List(
            r.get_double_array()?
                .into_iter()
                .map(Value::Double)
                .collect(),
        ),
        "string[]" => Value::List(r.get_string_array()?.into_iter().map(Value::Text).collect()),
        _ => Value::Blob(r.data.to_vec()),
    })
}
impl Library {
    pub fn import(&self, input: &Path, robot: &str, c: &Control) -> Result<ImportOutcome> {
        self.import_with_progress(input, robot, c, |_| Ok(()))
    }
    /// Progress observers can cancel or fail an operation before publication.
    /// The observer must not start another writer operation on this library.
    pub fn import_with_progress(
        &self,
        input: &Path,
        robot: &str,
        c: &Control,
        progress: impl FnMut(ImportPhase) -> Result<()>,
    ) -> Result<ImportOutcome> {
        self.import_with_options_and_progress(input, robot, ImportOptions::default(), c, progress)
    }
    pub fn import_with_options(
        &self,
        input: &Path,
        robot: &str,
        options: ImportOptions,
        c: &Control,
    ) -> Result<ImportOutcome> {
        self.import_with_options_and_progress(input, robot, options, c, |_| Ok(()))
    }
    /// Files run in input order. Failures do not erase committed successes.
    /// Cancellation, timeout, disk exhaustion and uncertain publication stop the batch.
    pub fn import_batch(
        &self,
        inputs: &[PathBuf],
        robot: &str,
        options: ImportOptions,
        c: &Control,
    ) -> ImportBatchOutcome {
        self.import_batch_with_progress(inputs, robot, options, c, |_, _| Ok(()))
    }
    pub fn import_batch_with_progress(
        &self,
        inputs: &[PathBuf],
        robot: &str,
        options: ImportOptions,
        c: &Control,
        mut progress: impl FnMut(usize, ImportPhase) -> Result<()>,
    ) -> ImportBatchOutcome {
        let mut stopped: Option<Error> = None;
        let mut complete = true;
        let files = inputs
            .iter()
            .enumerate()
            .map(|(index, path)| {
                let outcome = if let Some(error) = &stopped {
                    ImportFileOutcome::NotAttempted {
                        error: error.clone(),
                    }
                } else if let Err(error) = c.check() {
                    complete = false;
                    stopped = Some(error.clone());
                    ImportFileOutcome::NotAttempted { error }
                } else {
                    match self.import_with_options_and_progress(path, robot, options, c, |phase| {
                        progress(index, phase)
                    }) {
                        Ok(data) => ImportFileOutcome::Completed { data },
                        Err(error) => {
                            complete = false;
                            if matches!(
                                error.code.as_str(),
                                "cancelled" | "timeout" | "disk_full" | "indeterminate"
                            ) {
                                stopped = Some(error.clone());
                            }
                            ImportFileOutcome::Failed { error }
                        }
                    }
                };
                ImportFileResult {
                    path: path.clone(),
                    outcome,
                }
            })
            .collect();
        ImportBatchOutcome { complete, files }
    }
    pub fn import_selection_with_progress(
        &self,
        inputs: &[PathBuf],
        robot: &str,
        options: ImportOptions,
        selection: &ImportSelection,
        c: &Control,
        mut progress: impl FnMut(usize, ImportPhase) -> Result<()>,
    ) -> Result<ImportBatchOutcome> {
        c.check()?;
        let (session, label) = match &selection.destination {
            ImportDestination::CreateSession { label } if !label.trim().is_empty() => {
                (id(), Some(label.trim().to_owned()))
            }
            ImportDestination::CreateSession { .. } => {
                return Err(Error::new("invalid_arguments", "Enter a session name"));
            }
            ImportDestination::AttachSession { session_id } => (session_id.clone(), None),
        };
        // Check ownership before any per-file publication, even for duplicates.
        if label.is_none() {
            let _life = self.lifecycle(c)?;
            let conn = self.connect(true, c)?;
            let count: i64 = conn.query_row(
                "SELECT count(*) FROM catalog.sessions WHERE id=? AND robot_id=?",
                params![session, robot],
                |r| r.get(0),
            )?;
            if count != 1 {
                return Err(Error::new(
                    "invalid_destination",
                    "Session does not belong to the destination robot",
                ));
            }
        }
        let run_directory = selection
            .run_directory
            .as_ref()
            .map(std::fs::canonicalize)
            .transpose()?;
        if let Some(directory) = &run_directory {
            if !directory.is_dir() {
                return Err(Error::new("invalid_arguments", "Run must be a directory"));
            }
            for path in inputs {
                if !std::fs::canonicalize(path)?.starts_with(directory) || !is_hoot(path) {
                    return Err(Error::new(
                        "invalid_arguments",
                        "Declared run inputs must be Hoot files inside the selected directory",
                    ));
                }
            }
        }
        let mut assignment = Assignment {
            session,
            recording: id(),
            label,
            run_directory,
        };
        self.recover_run_assignment(inputs, robot, &mut assignment, c)?;
        let mut files = Vec::new();
        let mut stopped: Option<Error> = None;
        for (index, path) in inputs.iter().enumerate() {
            if assignment.run_directory.is_none() {
                assignment.recording = id();
            }
            let outcome = if let Some(error) = &stopped {
                ImportFileOutcome::NotAttempted {
                    error: error.clone(),
                }
            } else {
                match self.import_assigned(path, robot, options, Some(&assignment), c, |phase| {
                    progress(index, phase)
                }) {
                    Ok(data) => ImportFileOutcome::Completed { data },
                    Err(error) => {
                        if matches!(
                            error.code.as_str(),
                            "cancelled" | "timeout" | "disk_full" | "indeterminate"
                        ) {
                            stopped = Some(error.clone());
                        }
                        ImportFileOutcome::Failed { error }
                    }
                }
            };
            files.push(ImportFileResult {
                path: path.clone(),
                outcome,
            });
        }
        Ok(ImportBatchOutcome {
            complete: files
                .iter()
                .all(|f| matches!(f.outcome, ImportFileOutcome::Completed { .. })),
            files,
        })
    }
    /// Resolve every committed anchor before importing any file: a repaired file
    /// may sort before the source that established this run on the first attempt.
    fn recover_run_assignment(
        &self,
        inputs: &[PathBuf],
        robot: &str,
        assignment: &mut Assignment,
        c: &Control,
    ) -> Result<()> {
        let Some(directory) = &assignment.run_directory else {
            return self.check_loose_destination(inputs, robot, assignment, c);
        };
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        let exists: i64 = conn.query_row("SELECT count(*) FROM information_schema.tables WHERE table_catalog='lake' AND table_schema='catalog' AND table_name='source_provenance'", [], |r| r.get(0))?;
        if exists == 0 {
            return Ok(());
        }
        let mut statement = conn.prepare("SELECT p.relative_path,s.sha256,s.byte_length,r.id,r.session_id FROM catalog.source_provenance p JOIN catalog.sources s ON s.id=p.source_id JOIN catalog.recordings r ON r.id=s.recording_id JOIN catalog.sessions session ON session.id=r.session_id WHERE p.run_directory=? AND p.robot_id=? AND s.robot_id=? AND session.robot_id=? AND p.format='hoot'")?;
        let anchors = statement
            .query_map(
                params![directory.to_string_lossy().as_ref(), robot, robot, robot],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                    ))
                },
            )?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut recovered: Option<(String, String)> = None;
        for path in inputs {
            c.check()?;
            let canonical = std::fs::canonicalize(path)?;
            let relative = canonical
                .strip_prefix(directory)
                .map_err(|e| Error::new("invalid_arguments", e))?
                .to_string_lossy();
            let candidates: Vec<_> = anchors.iter().filter(|a| a.0 == relative).collect();
            if candidates.is_empty() {
                continue;
            }
            let fingerprint = (|| -> Result<(String, i64)> {
                require_regular_file(path)?;
                let mut file = File::open(path)?;
                let mut hash = Sha256::new();
                let mut length = 0;
                let mut buffer = [0; 64 * 1024];
                loop {
                    c.check()?;
                    let n = file.read(&mut buffer)?;
                    if n == 0 {
                        break;
                    }
                    hash.update(&buffer[..n]);
                    length += n as i64;
                }
                Ok((format!("{:x}", hash.finalize()), length))
            })();
            let (digest, length) = match fingerprint {
                Ok(value) => value,
                Err(error) if matches!(error.code.as_str(), "cancelled" | "timeout") => {
                    return Err(error);
                }
                // The normal per-file importer reports unreadable inputs.
                Err(_) => continue,
            };
            for anchor in candidates
                .into_iter()
                .filter(|a| a.1 == digest && a.2 == length)
            {
                let found = (anchor.3.clone(), anchor.4.clone());
                if recovered.as_ref().is_some_and(|old| old != &found) {
                    return Err(Error::new(
                        "invalid_destination",
                        "Selected run contains committed sources from different recordings; choose a single run boundary",
                    ));
                }
                recovered = Some(found);
            }
        }
        if let Some((recording, session)) = recovered {
            if assignment.label.is_none() && assignment.session != session {
                return Err(Error::new(
                    "invalid_destination",
                    "This run was already partially imported into another session; retry with that session",
                ));
            }
            assignment.recording = recording;
            assignment.session = session;
            assignment.label = None;
        }
        Ok(())
    }
    fn check_loose_destination(
        &self,
        inputs: &[PathBuf],
        robot: &str,
        assignment: &Assignment,
        c: &Control,
    ) -> Result<()> {
        if assignment.label.is_none() {
            return Ok(());
        }
        let _life = self.lifecycle(c)?;
        let conn = self.connect(true, c)?;
        let mut fingerprints = Vec::new();
        for path in inputs {
            match review::fingerprint(path, c) {
                Ok(value) => fingerprints.push(value),
                Err(error) if matches!(error.code.as_str(), "cancelled" | "timeout") => {
                    return Err(error);
                }
                Err(_) => continue,
            }
        }
        if let Some(error) = loose_create_choice(&conn, robot, fingerprints.into_iter())? {
            return Err(error);
        }
        Ok(())
    }
    pub fn import_with_options_and_progress(
        &self,
        input: &Path,
        robot: &str,
        options: ImportOptions,
        c: &Control,
        progress: impl FnMut(ImportPhase) -> Result<()>,
    ) -> Result<ImportOutcome> {
        self.import_assigned(input, robot, options, None, c, progress)
    }
    fn import_assigned(
        &self,
        input: &Path,
        robot: &str,
        options: ImportOptions,
        assignment: Option<&Assignment>,
        c: &Control,
        mut progress: impl FnMut(ImportPhase) -> Result<()>,
    ) -> Result<ImportOutcome> {
        c.check()?;
        let hoot = is_hoot(input);
        if hoot && assignment.is_none() {
            let mut error = Error::new(
                "destination_required",
                "Hoot intake requires an explicit new session or existing session destination",
            );
            error.details = Some(hoot_evidence(input));
            return Err(error);
        }
        let extension = if hoot { "hoot" } else { "wpilog" };
        require_regular_file(input)?;
        let original_path = std::fs::canonicalize(input)?;
        let _life = self.lifecycle(c)?;
        if !self.root.join("catalog.sqlite").exists() {
            return Err(Error::new(
                "missing_library",
                "Create a robot before import",
            ));
        }
        let source = id();
        let staging = self
            .root
            .join("staging")
            .join(format!("{source}.{extension}"));
        let mut original = File::open(input)?;
        let mut staged = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staging)?;
        let mut hash = Sha256::new();
        let mut length = 0i64;
        let mut buffer = vec![0u8; 1024 * 1024];
        loop {
            c.check()?;
            progress(ImportPhase::Reading)?;
            let n = original.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            staged.write_all(&buffer[..n])?;
            hash.update(&buffer[..n]);
            length += n as i64;
        }
        staged.sync_all()?;
        drop(staged);
        let digest = format!("{:x}", hash.finalize());
        let bytes = std::fs::read(&staging)?;
        let reader = DataLogReader::new(&bytes);
        let mut fields = Vec::<Field>::new();
        let mut active = HashMap::new();
        let mut observations = 0i64;
        let mut identities: [MatchIdentity; 4] = std::array::from_fn(|_| MatchIdentity::default());
        let hoot_reader = if hoot {
            Some(hoot_reader::HootReader::with_options(
                &bytes,
                hoot_reader::DecodeOptions {
                    tail_policy: hoot_reader::TailPolicy::Lenient,
                    ..Default::default()
                },
            )?)
        } else {
            None
        };
        let hoot_report = hoot_reader
            .as_ref()
            .map(|reader| reader.infer_schema())
            .transpose()?;
        if let (Some(reader), Some(report)) = (&hoot_reader, &hoot_report) {
            for (index, signal) in report.schema.signals().enumerate() {
                fields.push(Field {
                    id: id(),
                    entry: signal.raw_id,
                    lifecycle: index as i64,
                    name: signal.name.clone(),
                    declared: signal.original_type.clone(),
                    metadata: serde_json::to_string(signal)
                        .map_err(|e| Error::new("serialization", e))?,
                    sql_type: sql_type(&signal.original_type),
                });
            }
            for update in reader.updates(&report.schema) {
                c.check()?;
                update?;
                observations += 1;
            }
        } else {
            for item in reader.records()? {
                c.check()?;
                let record = item?;
                if record.is_start() {
                    let s = record.get_start_data()?;
                    let index = fields.len();
                    fields.push(Field {
                        id: id(),
                        entry: s.entry,
                        lifecycle: index as i64,
                        name: s.name,
                        declared: s.type_name.clone(),
                        metadata: s.metadata,
                        sql_type: sql_type(&s.type_name),
                    });
                    active.insert(s.entry, index);
                } else if record.is_finish() {
                    active.remove(&record.get_finish_entry()?);
                } else if !record.is_control() {
                    let f = &fields[*active.get(&record.entry).ok_or_else(|| {
                        Error::new(
                            "decode",
                            format!("Observation references inactive entry {}", record.entry),
                        )
                    })?];
                    let value = decode_value(&record, &f.declared)?;
                    i64::try_from(record.timestamp).map_err(|_| {
                        Error::new("decode", "Timestamp exceeds signed microseconds")
                    })?;
                    if let Some((index, topic)) = metadata_topic(&f.name) {
                        let identity = &mut identities[index];
                        match (topic, &value) {
                            ("EventName", Value::Text(v)) if !v.is_empty() => {
                                retain_identity(&mut identity.event, v.clone())?
                            }
                            ("MatchNumber", Value::BigInt(v)) if *v > 0 => {
                                retain_identity(&mut identity.number, *v)?
                            }
                            ("MatchType", Value::BigInt(v)) if *v > 0 => {
                                retain_identity(&mut identity.kind, *v)?
                            }
                            _ => {}
                        }
                    }
                    observations += 1;
                }
            }
        }
        let mut agreed = MatchIdentity::default();
        for identity in &identities {
            if let Some(event) = &identity.event {
                retain_identity(&mut agreed.event, event.clone())?;
            }
            if let Some(number) = identity.number {
                retain_identity(&mut agreed.number, number)?;
            }
            if let Some(kind) = identity.kind {
                retain_identity(&mut agreed.kind, kind)?;
            }
        }
        // DriverStation and FMSInfo may supply complementary identity fields.
        // Combine only these authoritative values after checking agreement.
        let event = agreed.event.unwrap_or_default();
        let match_number = agreed.number.unwrap_or_default();
        let match_type = agreed.kind.unwrap_or_default();
        progress(ImportPhase::Prepared)?;
        let _writer = self.writer(c)?;
        c.check()?;
        let conn = self.connect(false, c)?;
        let exists: i64 = conn.query_row(
            "SELECT count(*) FROM catalog.robots WHERE id=?",
            [robot],
            |r| r.get(0),
        )?;
        if exists != 1 {
            return Err(Error::new(
                "missing_entity",
                "Destination robot does not exist; list catalog robots",
            ));
        }
        let prior = conn.query_row(
            "SELECT id,robot_id,observations FROM catalog.sources WHERE robot_id=? AND sha256=? AND byte_length=?",
            params![robot, digest, length],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            },
        );
        match prior {
            Ok((id, owner, count)) => {
                std::fs::remove_file(staging)?;
                return Ok(ImportOutcome {
                    status: "duplicate_skipped".into(),
                    source_id: id,
                    robot_id: owner,
                    observations: count,
                });
            }
            Err(duckdb::Error::QueryReturnedNoRows) => {}
            Err(e) => return Err(e.into()),
        }
        if !options.allow_additional_robot {
            let mut statement = conn.prepare(
                "SELECT id,robot_id FROM catalog.sources WHERE sha256=? AND byte_length=? ORDER BY robot_id,id",
            )?;
            let owners = statement.query_map(params![digest, length], |row| {
                Ok(serde_json::json!({"source_id": row.get::<_, String>(0)?, "robot_id": row.get::<_, String>(1)?}))
            })?.collect::<std::result::Result<Vec<_>, _>>()?;
            if !owners.is_empty() {
                let mut error = Error::new(
                    "required_choice",
                    "Identical content belongs to another robot; explicitly allow an additional robot to import it without changing existing assignments",
                );
                error.details =
                    Some(serde_json::json!({"destination_robot_id": robot, "owners": owners}));
                return Err(error);
            }
        }
        let relative = format!("originals/{source}.{extension}");
        let retained = self.root.join(&relative);
        promote_original(&staging, &retained)?;
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(&retained)?
            .sync_all()?;
        #[cfg(unix)]
        File::open(self.root.join("originals"))?.sync_all()?;
        conn.execute_batch(
            "BEGIN; UPDATE catalog.library SET modified_sequence=modified_sequence+1;",
        )?;
        let result = (|| -> Result<()> {
            progress(ImportPhase::Writing)?;
            let session = assignment.map(|a| a.session.clone()).unwrap_or_else(id);
            let recording = assignment.map(|a| a.recording.clone()).unwrap_or_else(id);
            let session_exists: i64 = conn.query_row(
                "SELECT count(*) FROM catalog.sessions WHERE id=? AND robot_id=?",
                params![session, robot],
                |r| r.get(0),
            )?;
            if session_exists == 0 {
                if assignment.is_some_and(|a| a.label.is_none()) {
                    return Err(Error::new(
                        "invalid_destination",
                        "Session does not belong to the destination robot",
                    ));
                }
                let label = assignment.and_then(|a| a.label.clone()).unwrap_or_else(|| {
                    input
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                });
                conn.execute("INSERT INTO catalog.sessions SELECT ?,?,?,?,?,?,?,modified_sequence FROM catalog.library",params![session,robot,if match_number>0 && !event.is_empty(){"match"}else{"practice"},event,match_number,match_type,label])?;
            }
            let clock = if hoot {
                "Hoot source microseconds; header Unix seconds retained separately"
            } else {
                "WPILog source microseconds"
            };
            conn.execute("INSERT INTO catalog.recordings SELECT ?,?,?,'unknown' WHERE NOT EXISTS (SELECT 1 FROM catalog.recordings WHERE id=?)",params![recording,session,clock,recording])?;
            let decoder = if hoot { HOOT_DECODER } else { DECODER };
            let version = hoot_reader
                .as_ref()
                .map(|r| r.header().compliancy as i64)
                .unwrap_or(reader.get_version() as i64);
            conn.execute("INSERT INTO catalog.sources SELECT ?,?,?,?,?,?,?,?,?,1,modified_sequence,?,? FROM catalog.library",params![source,robot,recording,digest,length,relative,original_path.to_string_lossy().as_ref(),decoder,version,id(),observations])?;
            conn.execute_batch("CREATE TABLE IF NOT EXISTS catalog.source_provenance (source_id VARCHAR, robot_id VARCHAR, recording_id VARCHAR, format VARCHAR, run_directory VARCHAR, relative_path VARCHAR, bus VARCHAR, header_json VARCHAR, diagnostics_json VARCHAR)")?;
            let run = assignment.and_then(|a| a.run_directory.as_ref());
            let relative_input = run
                .and_then(|run| original_path.strip_prefix(run).ok())
                .unwrap_or(input);
            let header = hoot_reader
                .as_ref()
                .map(|r| serde_json::to_string(r.header()))
                .transpose()
                .map_err(|e| Error::new("serialization", e))?;
            let diagnostics = hoot_report
                .as_ref()
                .map(serde_json::to_string)
                .transpose()
                .map_err(|e| Error::new("serialization", e))?;
            conn.execute(
                "INSERT INTO catalog.source_provenance VALUES (?,?,?,?,?,?,?,?,?)",
                params![
                    source,
                    robot,
                    recording,
                    extension,
                    run.map(|p| p.to_string_lossy().into_owned()),
                    relative_input.to_string_lossy().as_ref(),
                    hoot_reader.as_ref().map(|r| r.header().source.as_str()),
                    header,
                    diagnostics
                ],
            )?;
            conn.execute("UPDATE catalog.sessions SET modified_sequence=(SELECT modified_sequence FROM catalog.library) WHERE id=?", [&session])?;
            for f in &fields {
                conn.execute_batch(&format!(
                    "ALTER TABLE telemetry.robot_{robot} ADD COLUMN f_{} {}",
                    f.id, f.sql_type
                ))?;
                conn.execute(
                    "INSERT INTO catalog.fields VALUES (?,?,?,?,?,?,?,?,?)",
                    params![
                        f.id,
                        robot,
                        source,
                        f.entry,
                        f.lifecycle,
                        f.name,
                        f.declared,
                        format!("f_{}", f.id),
                        f.metadata
                    ],
                )?;
            }
            let table = format!("robot_{robot}");
            // Holding an appender for every field retains N wide sparse chunks,
            // causing quadratic memory growth. Buffer narrow values and open only
            // one telemetry appender at a time.
            let mut buffers: Vec<Vec<(i64, i64, Value)>> =
                (0..fields.len()).map(|_| Vec::new()).collect();
            let mut controls = conn.appender_to_catalog_and_db("controls", "lake", "catalog")?;
            let mut active = HashMap::new();
            let mut field_index = 0;
            let mut sequence = 0i64;
            if let (Some(reader), Some(report)) = (&hoot_reader, &hoot_report) {
                let indices: HashMap<_, _> = fields
                    .iter()
                    .enumerate()
                    .map(|(index, f)| (f.entry, index))
                    .collect();
                for (sequence, update) in reader.updates(&report.schema).enumerate() {
                    c.check()?;
                    let update = update?;
                    let index = indices[&update.raw_id];
                    buffers[index].push((
                        sequence as i64,
                        update.timestamp_us,
                        hoot_value(update.value),
                    ));
                    if buffers[index].len() >= 8192 {
                        flush_field(
                            &conn,
                            &table,
                            &source,
                            &fields[index],
                            &mut buffers[index],
                            c,
                        )?;
                    }
                }
            } else {
                for (record_sequence, item) in reader.records()?.enumerate() {
                    c.check()?;
                    let record = item?;
                    let time = i64::try_from(record.timestamp).map_err(|_| {
                        Error::new("decode", "Timestamp exceeds signed microseconds")
                    })?;
                    if record.is_control() {
                        controls.append_row(params![
                            source,
                            record_sequence as i64,
                            time,
                            record.data
                        ])?;
                        if record.is_start() {
                            active.insert(record.get_start_data()?.entry, field_index);
                            field_index += 1;
                        } else if record.is_finish() {
                            active.remove(&record.get_finish_entry()?);
                        }
                    } else {
                        let index = active[&record.entry];
                        buffers[index].push((
                            sequence,
                            time,
                            decode_value(&record, &fields[index].declared)?,
                        ));
                        if buffers[index].len() >= 8192 {
                            flush_field(
                                &conn,
                                &table,
                                &source,
                                &fields[index],
                                &mut buffers[index],
                                c,
                            )?;
                        }
                        sequence += 1;
                    }
                }
            }
            for (field, buffer) in fields.iter().zip(&mut buffers) {
                flush_field(&conn, &table, &source, field, buffer, c)?;
            }
            controls.flush()?;
            drop(controls);
            c.check()?;
            progress(ImportPhase::BeforeCommit)?;
            c.check()?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = conn.execute_batch("ROLLBACK");
            return Err(e);
        }
        if let Err(error) = c.check() {
            let _ = conn.execute_batch("ROLLBACK");
            return Err(error);
        }
        let commit = conn.execute_batch("COMMIT");
        drop(conn);
        if let Err(e) = commit {
            self.reconcile_commit(&source, &Error::from(e), &Control::default())?;
        }
        Ok(ImportOutcome {
            status: "imported".into(),
            source_id: source,
            robot_id: robot.into(),
            observations,
        })
    }
    fn reconcile_commit(&self, source: &str, cause: &Error, control: &Control) -> Result<()> {
        let recovered = self.connect(true, control).and_then(|conn| {
            conn.query_row(
                "SELECT count(*) FROM catalog.sources WHERE id=?",
                [source],
                |row| row.get::<_, i64>(0),
            )
            .map_err(Error::from)
        });
        match recovered {
            Ok(1) => Ok(()),
            Ok(0) => Err(if cause.code == "disk_full" {
                cause.clone()
            } else {
                Error::new("publication_failed", cause)
            }),
            _ => Err(Error::new(
                "indeterminate",
                format!(
                    "Commit could not be reconciled; retain source {source} and retry import: {cause}"
                ),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportPhase {
    Reading,
    Prepared,
    Writing,
    BeforeCommit,
}

fn promote_original(from: &Path, to: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let source: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
        let destination: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
        // Both nul-terminated paths live through the call. WRITE_THROUGH waits for
        // the filesystem move to reach storage before publishing catalog references.
        let ok = unsafe {
            windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                source.as_ptr(),
                destination.as_ptr(),
                windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    #[cfg(not(windows))]
    std::fs::rename(from, to)?;
    Ok(())
}

fn flush_field(
    conn: &duckdb::Connection,
    table: &str,
    source: &str,
    field: &Field,
    buffer: &mut Vec<(i64, i64, Value)>,
    control: &Control,
) -> Result<()> {
    if buffer.is_empty() {
        return Ok(());
    }
    let mut appender = conn.appender_with_columns_to_catalog_and_db(
        table,
        "lake",
        "telemetry",
        &[
            "source_id",
            "source_sequence",
            "source_time_us",
            &format!("f_{}", field.id),
        ],
    )?;
    for (sequence, time, value) in buffer.drain(..) {
        control.check()?;
        appender.append_row(appender_params_from_iter([
            Value::Text(source.to_owned()),
            Value::BigInt(sequence),
            Value::BigInt(time),
            value,
        ]))?;
    }
    appender.flush()?;
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/common/fixture.rs"]
mod test_fixture;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_traversal_cancellation_retains_discovered_members() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["a.hoot", "b.hoot"] {
            std::fs::write(temp.path().join(name), b"small").unwrap();
        }
        let c = Control::default();
        let mut files = Vec::new();
        let error = collect_run_files(temp.path(), &c, &mut files, &mut |_| {
            c.cancel();
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error.code, "cancelled");
        assert_eq!(files.len(), 1);
        assert!(files[0].is_file());
        let mut undiscovered = Vec::new();
        assert_eq!(
            collect_run_files(temp.path(), &c, &mut undiscovered, &mut |_| Ok(()))
                .unwrap_err()
                .code,
            "cancelled"
        );
        assert!(undiscovered.is_empty());
    }
    #[test]
    fn nonregular_inputs_are_rejected_before_content_reads() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("directory.hoot");
        std::fs::create_dir(&path).unwrap();
        assert_eq!(
            review::fingerprint(&path, &Control::default())
                .unwrap_err()
                .code,
            "invalid_arguments"
        );
        assert_eq!(
            hoot_evidence(&path)["header_error"]["code"],
            "invalid_arguments"
        );
    }
    #[test]
    #[cfg(any(unix, windows))]
    fn batch_serialization_preserves_outcomes_for_non_unicode_paths() {
        let path = |invalid| {
            #[cfg(windows)]
            {
                use std::os::windows::ffi::OsStringExt;
                PathBuf::from(std::ffi::OsString::from_wide(&[invalid]))
            }
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStringExt;
                PathBuf::from(std::ffi::OsString::from_vec(vec![invalid as u8]))
            }
        };
        #[cfg(windows)]
        let paths = [path(0xd800), path(0xd801), path(0xd802)];
        #[cfg(unix)]
        let paths = [path(0x80), path(0x81), path(0x82)];
        assert!(paths.iter().all(|path| path.to_str().is_none()));
        assert_ne!(paths[0], paths[1]);
        // Lossy labels can collide; the ordered array must retain each outcome.
        assert_eq!(
            paths[0].display().to_string(),
            paths[1].display().to_string()
        );
        let outcomes = [
            ImportFileOutcome::Completed {
                data: ImportOutcome {
                    status: "imported".into(),
                    source_id: "committed-source".into(),
                    robot_id: "robot".into(),
                    observations: 6,
                },
            },
            ImportFileOutcome::Failed {
                error: Error::new("io", "unavailable"),
            },
            ImportFileOutcome::NotAttempted {
                error: Error::new("cancelled", "cancelled"),
            },
        ];
        let batch = ImportBatchOutcome {
            complete: false,
            files: paths
                .into_iter()
                .zip(outcomes)
                .map(|(path, outcome)| ImportFileResult { path, outcome })
                .collect(),
        };
        let value = serde_json::to_value(batch).unwrap();
        let files = value["files"].as_array().unwrap();
        assert_eq!(files.len(), 3);
        assert_eq!(files[0]["status"], "completed");
        assert_eq!(files[0]["data"]["source_id"], "committed-source");
        assert_eq!(files[1]["status"], "failed");
        assert_eq!(files[1]["error"]["code"], "io");
        assert_eq!(files[2]["status"], "not_attempted");
        assert_eq!(files[2]["error"]["code"], "cancelled");
        assert!(files.iter().all(|file| file["path"] == "\u{fffd}"));
    }
    #[test]
    fn uncertain_commit_reconciles_durable_source_identity() {
        let temp = tempfile::tempdir().unwrap();
        let library = Library::open(temp.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Reconcile", 2026, None, &c).unwrap();
        let input = temp.path().join("input.wpilog");
        test_fixture::fixture(&input, false);
        let imported = library.import(&input, &robot, &c).unwrap();
        library
            .reconcile_commit(
                &imported.source_id,
                &Error::new("database", "lost acknowledgement"),
                &c,
            )
            .unwrap();
        assert_eq!(
            library
                .reconcile_commit(&id(), &Error::new("database", "lost acknowledgement"), &c)
                .unwrap_err()
                .code,
            "publication_failed"
        );
        // A different root with an unreadable catalog cannot prove either outcome.
        let unavailable = tempfile::tempdir().unwrap();
        let library = Library::open(unavailable.path()).unwrap();
        std::fs::write(unavailable.path().join("catalog.sqlite"), b"not a catalog").unwrap();
        assert_eq!(
            library
                .reconcile_commit(
                    &imported.source_id,
                    &Error::new("database", "lost acknowledgement"),
                    &c
                )
                .unwrap_err()
                .code,
            "indeterminate"
        );
    }
}
