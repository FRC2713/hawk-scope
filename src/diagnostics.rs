//! Bounded application diagnostics, separate from managed telemetry and JSON stdout.
use crate::core::{
    Result,
    import::{ImportOutcome, ImportPhase},
};
use std::{
    collections::{BTreeMap, VecDeque},
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const MAX_ENTRIES: usize = 1000;
const MAX_LINE: usize = 8192;
const MAX_FILE: u64 = 4 * 1024 * 1024;
const RETAIN_FILES: usize = 12;

pub struct Snapshot {
    pub entries: Vec<String>,
    pub path: Option<PathBuf>,
    pub error: Option<String>,
}
struct Logger {
    entries: VecDeque<String>,
    path: Option<PathBuf>,
    file: Option<File>,
    size: u64,
    error: Option<String>,
}
impl Logger {
    fn open(directory: Option<PathBuf>) -> Self {
        let mut logger = Self {
            entries: VecDeque::new(),
            path: None,
            file: None,
            size: 0,
            error: None,
        };
        let result = (|| -> std::io::Result<()> {
            let directory = directory.ok_or_else(|| {
                std::io::Error::other("Cannot locate the application log directory")
            })?;
            std::fs::create_dir_all(&directory)?;
            let mut old: Vec<_> = std::fs::read_dir(&directory)?
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.file_name().to_string_lossy().starts_with("hawkscope-")
                        && e.file_type().is_ok_and(|t| t.is_file())
                })
                .collect();
            old.sort_by_key(|e| e.file_name());
            let remove = old.len().saturating_sub(RETAIN_FILES - 2);
            for entry in old.into_iter().take(remove) {
                // Best-effort pruning: an open Windows log may not be removable.
                let _ = std::fs::remove_file(entry.path());
            }
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let path = directory.join(format!("hawkscope-{stamp}-{}.log", std::process::id()));
            logger.path = Some(path.clone());
            logger.file = Some(OpenOptions::new().write(true).create_new(true).open(path)?);
            Ok(())
        })();
        if let Err(error) = result {
            logger.error = Some(error.to_string());
        }
        logger
    }
    fn append(&mut self, level: &str, message: &str) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let message: String = if message.len() > MAX_LINE {
            let mut end = MAX_LINE;
            while !message.is_char_boundary(end) {
                end -= 1;
            }
            format!("{}…", &message[..end])
        } else {
            message.to_owned()
        };
        let line = format!(
            "{}.{:03} {level} {}",
            timestamp.as_secs(),
            timestamp.subsec_millis(),
            message.replace('\n', "\\n").replace('\r', "\\r")
        );
        if self.entries.len() == MAX_ENTRIES {
            self.entries.pop_front();
        }
        self.entries.push_back(line.clone());
        let result = (|| -> std::io::Result<()> {
            if self.file.is_none() {
                return Ok(());
            }
            if self.size + line.len() as u64 + 1 > MAX_FILE {
                self.file.take();
                let path = self.path.as_ref().unwrap();
                let previous = path.with_extension("previous.log");
                if previous.exists() {
                    std::fs::remove_file(&previous)?;
                }
                std::fs::rename(path, previous)?;
                self.file = Some(OpenOptions::new().write(true).create_new(true).open(path)?);
                self.size = 0;
            }
            if let Some(file) = &mut self.file {
                writeln!(file, "{line}")?;
                self.size += line.len() as u64 + 1;
            }
            Ok(())
        })();
        if let Err(error) = result {
            self.error = Some(error.to_string());
            self.file = None;
        }
    }
}
fn logger() -> &'static Mutex<Logger> {
    static LOGGER: OnceLock<Mutex<Logger>> = OnceLock::new();
    LOGGER.get_or_init(|| {
        Mutex::new(Logger::open(dirs::data_local_dir().map(|p| {
            p.join(if cfg!(any(target_os = "windows", target_os = "macos")) {
                "HawkScope"
            } else {
                "hawkscope"
            })
            .join("logs")
        })))
    })
}
pub fn init(mode: &str) {
    log(
        "INFO",
        format!("startup version={} mode={mode}", env!("CARGO_PKG_VERSION")),
    );
}
pub fn log(level: &str, message: impl Into<String>) {
    logger()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .append(level, &message.into());
}
pub fn snapshot() -> Snapshot {
    let logger = logger().lock().unwrap_or_else(|e| e.into_inner());
    Snapshot {
        entries: logger.entries.iter().cloned().collect(),
        path: logger.path.clone(),
        error: logger.error.clone(),
    }
}

/// A selected input that never entered the importer has no processing statistics.
pub(crate) fn import_not_attempted(path: &Path, error: &crate::core::Error) {
    log("ERROR", serde_json::json!({
        "event": "import_finished", "file": path.display().to_string().chars().take(512).collect::<String>(),
        "outcome": "not_attempted", "bytes": null, "observations": null,
        "written_observations": null, "fields": null, "counts_complete": false,
        "elapsed_seconds": null, "phase_seconds": null, "observations_per_second": null,
        "error": {"code": error.code, "message": error.message.chars().take(512).collect::<String>()},
    }).to_string());
}

/// One event per source; native engine/decoder allocations are measured separately.
pub(crate) fn observation_writer(
    source: &str,
    batches: u64,
    peak_reserved_bytes: usize,
    peak_arrow_bytes: usize,
    oversized_observations: u64,
) {
    log("DEBUG", serde_json::json!({"event":"observation_writer", "source_id":source,
        "batches":batches, "peak_reserved_bytes":peak_reserved_bytes, "peak_arrow_bytes":peak_arrow_bytes,
        "oversized_observations":oversized_observations, "writer_budget_bytes":64*1024*1024,
        "conversion_reserve_bytes":64*1024*1024}).to_string());
}

pub(crate) struct ImportTrace {
    path: PathBuf,
    started: Instant,
    phase_started: Instant,
    phase: &'static str,
    phases: BTreeMap<&'static str, f64>,
    bytes: Option<u64>,
    observations: u64,
    written: u64,
}
impl ImportTrace {
    pub(crate) fn new(path: &Path) -> Self {
        log("DEBUG", format!("import_started file={}", path.display()));
        Self {
            path: path.into(),
            started: Instant::now(),
            phase_started: Instant::now(),
            phase: "checking",
            phases: BTreeMap::new(),
            bytes: std::fs::metadata(path)
                .ok()
                .filter(|m| m.is_file())
                .map(|m| m.len()),
            observations: 0,
            written: 0,
        }
    }
    pub(crate) fn phase(&mut self, phase: ImportPhase) {
        let next = match phase {
            ImportPhase::Reading | ImportPhase::Copying { .. } => "copying",
            ImportPhase::Decoding { observations } => {
                self.observations = observations;
                "decoding"
            }
            ImportPhase::Prepared => "waiting_for_writer",
            ImportPhase::Writing => "catalog",
            ImportPhase::CreatingFields { .. } => "creating_fields",
            ImportPhase::Buffering { .. } | ImportPhase::WritingRows { .. } => {
                if let ImportPhase::WritingRows { completed, .. } = phase {
                    self.written = completed;
                }
                "writing_telemetry"
            }
            ImportPhase::Flushing => "flushing",
            ImportPhase::Aligning => "alignment",
            ImportPhase::UpdatingColumns { .. } => "publication",
            ImportPhase::BeforeCommit => "commit",
            _ => "checking",
        };
        if next != self.phase {
            *self.phases.entry(self.phase).or_default() +=
                self.phase_started.elapsed().as_secs_f64();
            self.phase = next;
            self.phase_started = Instant::now();
            log(
                "DEBUG",
                format!("import_phase file={} phase={next}", self.path.display()),
            );
        }
    }
    pub(crate) fn finish(mut self, fields: Option<usize>, result: &Result<ImportOutcome>) {
        *self.phases.entry(self.phase).or_default() += self.phase_started.elapsed().as_secs_f64();
        let elapsed = self.started.elapsed().as_secs_f64();
        let (status, error) = match result {
            Ok(value) => {
                self.observations = value.observations as u64;
                (value.status.as_str(), None)
            }
            Err(error) => (
                error.code.as_str(),
                Some(
                    serde_json::json!({"code": error.code, "message": error.message.chars().take(512).collect::<String>()}),
                ),
            ),
        };
        log(if error.is_some() { "ERROR" } else { "INFO" }, serde_json::json!({
            "event": "import_finished", "file": self.path.display().to_string().chars().take(512).collect::<String>(), "outcome": status,
            "bytes": self.bytes, "observations": self.observations, "written_observations": self.written,
            "fields": fields, "counts_complete": result.is_ok(), "elapsed_seconds": elapsed, "phase_seconds": self.phases,
            "observations_per_second": self.written as f64 / elapsed.max(f64::EPSILON), "error": error,
        }).to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_memory_rotation_and_visible_io_failure() {
        let temp = tempfile::tempdir().unwrap();
        let mut logger = Logger::open(Some(temp.path().into()));
        for _ in 0..MAX_ENTRIES + 2 {
            logger.append("DEBUG", "small");
        }
        assert_eq!(logger.entries.len(), MAX_ENTRIES);
        let path = logger.path.clone().unwrap();
        logger.size = MAX_FILE;
        logger.append("INFO", "rotated");
        assert!(path.with_extension("previous.log").exists());
        assert!(std::fs::read_to_string(path).unwrap().contains("rotated"));
        let blocked = temp.path().join("file");
        std::fs::write(&blocked, b"file").unwrap();
        let mut logger = Logger::open(Some(blocked));
        logger.append("ERROR", "still visible");
        assert!(logger.error.is_some());
        assert!(logger.entries[0].contains("still visible"));
    }
}
