//! Tests that depend on timing or change process-wide state. Cargo runs this program
//! separately, and every test holds `alone()` so that only one runs at a time.
#[path = "../common/mod.rs"]
mod common;

mod backup;
mod catalog;
mod cli;
mod concurrency;
mod diagnostics;
mod external_maintenance;
mod maintenance;
mod readable_signals;
mod writer_recovery;

fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // One failed test must not fail the rest.
    ALONE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
