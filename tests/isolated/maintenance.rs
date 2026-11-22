use crate::common;
use crate::common::maintenance::{cli, cli_timeout};
use hawk_scope::core::{Control, query::Limits};
use std::{fs, process::Command};

#[test]
fn held_reader_defers_separate_process_cleanup() {
    let _alone = crate::alone();
    let (dir, l, _) = common::setup();
    let c = Control::default();
    let snapshot = l.snapshot(&c).unwrap();
    let result = cli_timeout(dir.path(), "1");
    assert_eq!(result["ok"], false);
    assert_eq!(result["error"]["code"], "timeout");
    assert_eq!(
        snapshot
            .execute("SELECT count(*) FROM catalog.robots", Limits::default(), &c)
            .unwrap()
            .rows[0][0],
        "1"
    );
    drop(snapshot);
    assert_eq!(cli(dir.path())["ok"], true);
}

#[test]
fn child_lock_owner() {
    let _alone = crate::alone();
    let Some(root) = std::env::var_os("HAWK_MAINTENANCE_LOCK_CHILD") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    let _lock = hawk_scope::core::locking::Lock::acquire(
        &root,
        "lifecycle.lock",
        true,
        &Control::default(),
    )
    .unwrap();
    fs::write(root.join("owner-ready"), b"ready").unwrap();
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

#[test]
fn crashed_owner_releases_os_lock_and_cancel_preserves_staging() {
    let _alone = crate::alone();
    let (dir, l, _) = common::setup();
    let abandoned = dir
        .path()
        .join("staging/0123456789abcdef0123456789abcdef.hoot");
    fs::write(&abandoned, b"keep until cleanup").unwrap();
    let c = Control::default();
    c.cancel();
    assert_eq!(l.maintain(&c).unwrap_err().code, "cancelled");
    assert!(abandoned.exists());
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "maintenance::child_lock_owner", "--nocapture"])
        .env("HAWK_MAINTENANCE_LOCK_CHILD", dir.path())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !dir.path().join("owner-ready").exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let ready = dir.path().join("owner-ready").exists();
    if ready {
        assert_eq!(cli_timeout(dir.path(), "1")["error"]["code"], "timeout");
    }
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(ready, "child did not acquire lifecycle lock");
    assert_eq!(cli(dir.path())["ok"], true);
    assert!(!abandoned.exists());
    assert!(dir.path().join("lifecycle.lock").exists());
}

#[test]
fn active_writer_defers_cleanup() {
    let _alone = crate::alone();
    let (dir, _, _) = common::setup();
    let lock = hawk_scope::core::locking::Lock::acquire(
        dir.path(),
        "writer.lock",
        true,
        &Control::default(),
    )
    .unwrap();
    assert_eq!(cli_timeout(dir.path(), "1")["error"]["code"], "timeout");
    drop(lock);
    assert_eq!(cli(dir.path())["ok"], true);
}
