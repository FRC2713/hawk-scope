use crate::common;
use crate::common::publication::assert_complete_source;
use fs2::FileExt;
use std::{
    fs::OpenOptions,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[test]
fn writer_wait_is_bounded_across_processes() {
    let _alone = crate::alone();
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
    let _alone = crate::alone();
    let (dir, l, r) = common::setup();
    let p = dir.path().join("a.wpilog");
    common::fixture(&p, false);
    let first = l.import(&p, &r, &Default::default()).unwrap();
    let first_bytes = std::fs::read(&p).unwrap();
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
    std::fs::write(&p, &bytes).unwrap();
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
    assert!(sources.complete);
    assert!(sources.rows.len() == 1 || sources.rows.len() == 2);
    assert_complete_source(&l, &r, &first.source_id, &first_bytes, false, 0);
    for source in sources.rows.iter().filter(|row| row[0] != first.source_id) {
        assert_complete_source(&l, &r, source[0].as_str().unwrap(), &bytes, false, 200_000);
    }
    let retry = l.import(&p, &r, &Default::default()).unwrap();
    assert!(retry.status == "imported" || retry.status == "duplicate_skipped");
    assert_complete_source(&l, &r, &first.source_id, &first_bytes, false, 0);
    assert_complete_source(&l, &r, &retry.source_id, &bytes, false, 200_000);
    assert_eq!(
        l.discover("sources", None, &Default::default())
            .unwrap()
            .rows
            .len(),
        2
    );
}
