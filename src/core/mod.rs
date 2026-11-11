use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
pub mod import;
pub mod locking;
pub mod query;
pub mod storage;
pub use storage::Library;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Serialize)]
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
        Self::new("io", e)
    }
}
impl From<duckdb::Error> for Error {
    fn from(e: duckdb::Error) -> Self {
        Self::new("database", e)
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
}
impl Default for Control {
    fn default() -> Self {
        Self::new(Duration::from_secs(120))
    }
}
impl Control {
    pub fn new(timeout: Duration) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            deadline: Instant::now() + timeout,
        }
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
pub(crate) fn id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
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
    let p = std::env::current_exe()?
        .parent()
        .unwrap()
        .join("runtime")
        .join(platform);
    if p.is_dir() {
        Ok(p)
    } else {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("runtime")
            .join(platform))
    }
}
