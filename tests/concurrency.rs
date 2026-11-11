mod common;
use fs2::FileExt;
use hawk_scope::core::{Control, query::Limits};
use std::{
    fs::OpenOptions,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
#[test]
fn snapshot_survives_other_process_publication() {
    let (dir, l, r) = common::setup();
    let p = dir.path().join("a.wpilog");
    common::fixture(&p, false);
    l.import(&p, &r, &Default::default()).unwrap();
    let snapshot = l.snapshot(&Default::default()).unwrap();
    common::fixture(&p, true);
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["import", "--robot", &r])
        .arg(&p)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let sql = "SELECT count(*) FROM catalog.sources";
    assert_eq!(
        snapshot
            .execute(sql, Limits::default(), &Control::default())
            .unwrap()
            .rows[0][0],
        "1"
    );
    assert_eq!(
        l.query(sql, Limits::default(), &Default::default())
            .unwrap()
            .rows[0][0],
        "2"
    );
}
#[test]
fn writer_wait_is_bounded_across_processes() {
    let (dir, _l, _r) = common::setup();
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.path().join("writer.lock"))
        .unwrap();
    f.lock_exclusive().unwrap();
    let start = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["robot", "create", "--name", "Blocked", "--season", "2026"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let v: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(v["error"]["code"], "busy");
    assert!(start.elapsed() < Duration::from_secs(12));
}
#[test]
fn termination_during_publication_does_not_publish_partial_source() {
    let (dir, l, r) = common::setup();
    let p = dir.path().join("a.wpilog");
    common::fixture(&p, false);
    l.import(&p, &r, &Default::default()).unwrap();
    // Large single-field fixture keeps the publication window observable without production hooks.
    let mut bytes = std::fs::read(&p).unwrap();
    bytes.truncate(bytes.len() - 3);
    let mut record = vec![0x7f];
    record.extend(1u32.to_le_bytes());
    record.extend(8u32.to_le_bytes());
    record.extend(100u64.to_le_bytes());
    record.extend(2.0f64.to_le_bytes());
    for _ in 0..200_000 {
        bytes.extend(&record)
    }
    std::fs::write(&p, bytes).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["import", "--robot", &r])
        .arg(&p)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut observed = false;
    while Instant::now() < deadline {
        let count = std::fs::read_dir(dir.path().join("originals"))
            .unwrap()
            .count();
        if count >= 2 {
            observed = true;
            break;
        }
        if child.try_wait().unwrap().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    assert!(observed, "Publication stage was not observed");
    let _ = child.kill();
    let _ = child.wait();
    let sources = l.discover("sources", None, &Default::default()).unwrap();
    assert!(sources.rows.len() == 1 || sources.rows.len() == 2);
    let retry = l.import(&p, &r, &Default::default()).unwrap();
    assert!(retry.status == "imported" || retry.status == "duplicate_skipped");
    assert_eq!(
        l.discover("sources", None, &Default::default())
            .unwrap()
            .rows
            .len(),
        2
    );
}
#[test]
fn simultaneous_identical_imports_publish_once() {
    let (dir, l, r) = common::setup();
    let p = dir.path().join("a.wpilog");
    common::fixture(&p, false);
    let spawn = || {
        Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["import", "--robot", &r])
            .arg(&p)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let a = spawn();
    let b = spawn();
    let mut statuses = vec![];
    for child in [a, b] {
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let v: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        statuses.push(v["data"]["status"].as_str().unwrap().to_owned());
    }
    statuses.sort();
    assert_eq!(statuses, ["duplicate_skipped", "imported"]);
    assert_eq!(
        l.discover("sources", None, &Default::default())
            .unwrap()
            .rows
            .len(),
        1
    );
}
