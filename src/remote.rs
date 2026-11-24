//! Client for a shared library served by `hawk-scope serve`.
use crate::core::{
    Control, Error, Library, Result,
    sync::{ChangeSet, Operation, OperationOutcome, OperationStatus, PullOutcome},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{io::Write, path::Path, time::Duration};

/// Largest JSON response accepted, matching the largest query result.
const MAX_JSON_BYTES: u64 = 80 << 20;

pub struct Remote {
    agent: ureq::Agent,
    base: String,
    authorization: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PushOutcome {
    pub applied: usize,
    pub conflicts: usize,
    pub rejected: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct SyncOutcome {
    pub push: PushOutcome,
    pub pull: PullOutcome,
}

#[derive(Deserialize)]
struct Envelope {
    ok: bool,
    data: Option<Value>,
    error: Option<Error>,
}
#[derive(Deserialize)]
struct PushResult {
    operation_id: String,
    #[serde(flatten)]
    outcome: OperationOutcome,
}
#[derive(Deserialize)]
struct PushResponse {
    results: Vec<PushResult>,
    stopped: Option<Error>,
}
#[derive(Deserialize)]
struct Changes {
    change_id: String,
    change_set: ChangeSet,
}

fn unreachable(error: impl std::fmt::Display) -> Error {
    Error::new(
        "offline",
        format!("Can't reach the shared library: {error}. Check the address and your connection"),
    )
}

impl Remote {
    /// `base` is the server address, such as `https://scope.example.org`.
    pub fn new(base: &str, token: &str) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .build()
            .into();
        Self {
            agent,
            base: base.trim_end_matches('/').to_owned(),
            authorization: format!("Bearer {token}"),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn read<T: DeserializeOwned>(mut response: ureq::http::Response<ureq::Body>) -> Result<T> {
        let envelope: Envelope = response
            .body_mut()
            .with_config()
            .limit(MAX_JSON_BYTES)
            .read_json()
            .map_err(|e| Error::new("invalid_response", e))?;
        match (envelope.ok, envelope.data, envelope.error) {
            (true, Some(data), _) => {
                serde_json::from_value(data).map_err(|e| Error::new("invalid_response", e))
            }
            (false, _, Some(error)) => Err(error),
            _ => Err(Error::new("invalid_response", "Unexpected server response")),
        }
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self
            .agent
            .get(self.url(path))
            .header("Authorization", &self.authorization)
            .call()
            .map_err(unreachable)?;
        Self::read(response)
    }

    fn post<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T> {
        let response = self
            .agent
            .post(self.url(path))
            .header("Authorization", &self.authorization)
            .send_json(body)
            .map_err(unreachable)?;
        Self::read(response)
    }

    /// The shared library's sync status, including its identity.
    pub fn status(&self) -> Result<crate::core::sync::SyncStatus> {
        self.get("/v1/status")
    }

    /// Make an empty folder into a copy of the shared library and pull everything.
    pub fn create_copy(&self, library: &Library, c: &Control) -> Result<PullOutcome> {
        let status = self.status()?;
        library.initialize_replica(&status.library_id, c)?;
        self.pull(library, c)
    }

    /// Push this copy's edits in order, uploading each imported log first.
    pub fn push(&self, library: &Library, c: &Control) -> Result<PushOutcome> {
        let mut outcome = PushOutcome::default();
        for pending in library.pending_operations(c)? {
            c.check()?;
            if let (Operation::Import(import), Some(original)) =
                (&pending.operation, &pending.original)
            {
                let file = std::fs::File::open(original)?;
                let response = self
                    .agent
                    .put(self.url(&format!("/v1/originals/{}", import.sha256)))
                    .header("Authorization", &self.authorization)
                    .send(file)
                    .map_err(unreachable)?;
                Self::read::<Value>(response)?;
            }
            let response: PushResponse = self.post(
                "/v1/operations",
                &json!({"operations":[{"operation_id": pending.operation_id, "operation": pending.operation}]}),
            )?;
            if let Some(error) = response.stopped {
                return Err(error);
            }
            let Some(result) = response
                .results
                .into_iter()
                .find(|r| r.operation_id == pending.operation_id)
            else {
                return Err(Error::new("invalid_response", "The server skipped an edit"));
            };
            library.mark_operation(&pending.operation_id, &result.outcome, c)?;
            match result.outcome.status {
                OperationStatus::Applied => outcome.applied += 1,
                OperationStatus::Conflict => outcome.conflicts += 1,
                OperationStatus::Rejected => outcome.rejected += 1,
            }
        }
        Ok(outcome)
    }

    /// Download the changes since this copy's last pull and apply them.
    pub fn pull(&self, library: &Library, c: &Control) -> Result<PullOutcome> {
        let cursor = library.sync_status(c)?.cursor;
        let path = match cursor {
            Some(cursor) => format!("/v1/changes?after={cursor}"),
            None => "/v1/changes".to_owned(),
        };
        let changes: Changes = self.get(&path)?;
        let directory = tempfile::tempdir()?;
        for name in ["catalog", "telemetry", "originals"] {
            std::fs::create_dir(directory.path().join(name))?;
        }
        let mut files = Vec::new();
        for table in &changes.change_set.tables {
            for (kind, rows) in [("inserted", table.inserted), ("deleted", table.deleted)] {
                if rows > 0 {
                    files.push(format!("catalog/{}.{kind}.parquet", table.name));
                }
            }
        }
        for source in &changes.change_set.sources {
            files.push(format!("telemetry/{}.parquet", source.source_id));
            let original = Path::new(&source.original)
                .file_name()
                .ok_or_else(|| Error::new("invalid_response", "Invalid original path"))?;
            let original = format!("originals/{}", original.to_string_lossy());
            // A copy keeps originals it already has.
            if !library.root.join(&original).is_file() {
                files.push(original);
            }
        }
        for file in files {
            c.check()?;
            self.download(&changes.change_id, &file, &directory.path().join(&file))?;
        }
        std::fs::write(
            directory.path().join("manifest.json"),
            serde_json::to_vec(&changes.change_set).map_err(|e| Error::new("serialization", e))?,
        )?;
        library.apply_changes(directory.path(), c)
    }

    fn download(&self, change: &str, file: &str, target: &Path) -> Result<()> {
        let mut response = self
            .agent
            .get(self.url(&format!("/v1/changes/{change}/{file}")))
            .header("Authorization", &self.authorization)
            .call()
            .map_err(unreachable)?;
        if !response.status().is_success() {
            return Self::read::<Value>(response).map(drop);
        }
        let mut output = std::fs::File::create(target)?;
        std::io::copy(&mut response.body_mut().as_reader(), &mut output).map_err(unreachable)?;
        output.flush()?;
        Ok(())
    }

    /// Push, then pull.
    pub fn sync(&self, library: &Library, c: &Control) -> Result<SyncOutcome> {
        let push = self.push(library, c)?;
        let pull = self.pull(library, c)?;
        Ok(SyncOutcome { push, pull })
    }
}
