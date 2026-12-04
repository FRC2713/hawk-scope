use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
pub mod access;
pub mod alignment;
pub mod alignment_candidates;
pub mod field_search;
pub mod history;
pub mod import;
pub mod knowledge;
pub mod locking;
pub mod maintenance;
pub mod mappings;
pub mod names;
mod publication;
pub mod query;
pub mod recovery;
pub mod storage;
pub mod sync;
pub use storage::Library;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Error {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}
impl Error {
    pub fn new(code: &str, message: impl ToString) -> Self {
        Self {
            code: code.into(),
            message: message.to_string(),
            details: None,
        }
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::new(
            if e.kind() == std::io::ErrorKind::StorageFull {
                "disk_full"
            } else {
                "io"
            },
            e,
        )
    }
}
impl From<duckdb::Error> for Error {
    fn from(e: duckdb::Error) -> Self {
        let message = e.to_string();
        let lower = message.to_ascii_lowercase();
        let disk_full = [
            "no space left on device",
            "database or disk is full",
            "disk full",
            "not enough space on the disk",
        ]
        .iter()
        .any(|needle| lower.contains(needle));
        Self::new(if disk_full { "disk_full" } else { "database" }, message)
    }
}
impl From<wpilog_polars::error::WpilogError> for Error {
    fn from(e: wpilog_polars::error::WpilogError) -> Self {
        Self::new("decode", e)
    }
}
#[derive(Clone)]
pub struct Control {
    pub cancelled: Arc<AtomicBool>,
    pub deadline: Instant,
    pub timeout: Duration,
}
impl Default for Control {
    fn default() -> Self {
        Self::new(Duration::from_secs(120))
    }
}
impl Control {
    pub fn new(timeout: Duration) -> Self {
        Self::try_new(timeout).expect("Control timeout must fit the platform clock")
    }
    pub fn try_new(timeout: Duration) -> Result<Self> {
        Ok(Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            timeout,
            deadline: Instant::now().checked_add(timeout).ok_or_else(|| {
                Error::new(
                    "invalid_arguments",
                    "Timeout exceeds the platform clock range",
                )
            })?,
        })
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst)
    }
    pub fn check(&self) -> Result<()> {
        if self.cancelled.load(Ordering::SeqCst) {
            Err(Error::new("cancelled", "Operation cancelled"))
        } else if Instant::now() >= self.deadline {
            Err(Error::new("timeout", "Operation deadline exceeded"))
        } else {
            Ok(())
        }
    }
}
/// Owns the interrupt worker so every return (including errors) stops and joins it.
pub(crate) struct InterruptGuard {
    done: std::sync::mpsc::Sender<()>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl InterruptGuard {
    pub(crate) fn start(conn: &duckdb::Connection, control: &Control) -> Result<Self> {
        control.check()?;
        let interrupt = conn.interrupt_handle();
        let control = control.clone();
        let (done, receiver) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            loop {
                match receiver.recv_timeout(Duration::from_millis(10)) {
                    Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                }
                if control.check().is_err() {
                    interrupt.interrupt();
                    break;
                }
            }
        });
        Ok(Self {
            done,
            worker: Some(worker),
        })
    }
}
impl Drop for InterruptGuard {
    fn drop(&mut self) {
        let _ = self.done.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
pub(crate) fn id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
/// A stable identity derived from length-delimited parts, so every library that
/// sees the same content assigns the same ID.
pub(crate) fn derived_id(parts: &[&str]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())[..32].to_owned()
}
pub(crate) fn literal(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
pub(crate) fn path_sql(p: &Path) -> String {
    literal(&p.to_string_lossy().replace('\\', "/"))
}
pub(crate) fn runtime_dir() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("HAWK_SCOPE_RUNTIME") {
        return Ok(p.into());
    }
    let platform = if cfg!(target_os = "windows") {
        "windows_amd64"
    } else if cfg!(target_os = "macos") {
        "osx_arm64"
    } else {
        "linux_amd64"
    };
    let executable = std::env::current_exe()?.canonicalize()?;
    let directory = executable.parent().unwrap();
    let p = directory.join("runtime").join(platform);
    if p.is_dir() {
        Ok(p)
    } else if ["debug", "release"].iter().any(|profile| {
        let target = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(profile);
        [target.clone(), target.join("deps"), target.join("examples")]
            .iter()
            .any(|candidate| {
                candidate
                    .canonicalize()
                    .is_ok_and(|candidate| candidate == directory)
            })
    }) {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("runtime")
            .join(platform))
    } else {
        Ok(p)
    }
}

impl From<hoot_polars::HootError> for Error {
    fn from(e: hoot_polars::HootError) -> Self {
        Self::new("decode", e)
    }
}
pub mod backup;
