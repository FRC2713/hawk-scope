mod common;
use fs2::FileExt;
use hawk_scope::core::{Control, Library, query::Limits};
use std::{
    fs::OpenOptions,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
fn assert_complete_source(
    library: &Library,
    robot: &str,
    source: &str,
    original: &[u8],
    changed: bool,
    extra: usize,
) {
    assert_eq!(
        std::fs::read(library.root.join(format!("originals/{source}.wpilog"))).unwrap(),
        original
    );
    let fields = library
        .discover("fields", Some(robot), &Control::default())
        .unwrap();
    assert!(fields.complete);
    let bound: Vec<_> = fields.rows.iter().filter(|row| row[2] == source).collect();
    assert_eq!(bound.len(), 5);
    let mut columns = Vec::new();
    for (name, kind) in [
        ("/value", "int64"),
        ("/array", "int64[]"),
        ("/opaque", "struct:Missing"),
        ("/.schema/Example", "structschema"),
        ("/reused", "double"),
    ] {
        let field = bound.iter().find(|row| row[5] == name).unwrap();
        assert_eq!(field[1], robot);
        assert_eq!(field[6], kind);
        columns.push(field[7].as_str().unwrap());
    }
    let data = library.query(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{} FROM memory.raw.robot_{robot} WHERE _hs_source_id='{source}' ORDER BY _hs_source_sequence", columns.join(",")), Limits { rows: 1_000_000, bytes: 64 * 1024 * 1024 }, &Control::default()).unwrap();
    assert!(data.complete);
    assert_eq!(data.rows.len(), 6 + extra);
    let expected = serde_json::json!([
        ["0", "10", "9007199254740993", null, null, null, null],
        [
            "1",
            "10",
            if changed { "43" } else { "42" },
            null,
            null,
            null,
            null
        ],
        [
            "2",
            "11",
            null,
            ["1", "9223372036854775807"],
            null,
            null,
            null
        ],
        ["3", "12", null, null, "AP8B", null, null],
        ["4", "12", null, null, null, "aW50NjQgdmFsdWU7", null],
        ["5", "14", null, null, null, null, 1.5]
    ]);
    assert_eq!(serde_json::json!(&data.rows[..6]), expected);
    for (sequence, row) in data.rows.iter().enumerate().skip(6) {
        assert_eq!(
            serde_json::json!(row),
            serde_json::json!([sequence.to_string(), "100", null, null, null, null, 2.0])
        );
    }
}
#[test]
fn snapshot_survives_other_process_publication() {
    let (dir, l, r) = common::setup();
    let p = dir.path().join("a.wpilog");
    common::fixture(&p, false);
    let first = l.import(&p, &r, &Default::default()).unwrap();
    let first_bytes = std::fs::read(&p).unwrap();
    let snapshot = l.snapshot(&Default::default()).unwrap();
    let raw = format!("SELECT * FROM memory.raw.robot_{r} ORDER BY _hs_source_sequence");
    let before = snapshot
        .execute(&raw, Limits::default(), &Control::default())
        .unwrap();
    assert!(before.complete);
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
    let imported: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let second = imported["data"]["source_id"].as_str().unwrap();
    assert_eq!(
        snapshot
            .execute(&raw, Limits::default(), &Control::default())
            .unwrap()
            .rows,
        before.rows
    );
    assert_complete_source(&l, &r, &first.source_id, &first_bytes, false, 0);
    assert_complete_source(&l, &r, second, &std::fs::read(&p).unwrap(), true, 0);
    let later = l
        .query(
            &format!("SELECT * FROM memory.raw.robot_{r}"),
            Limits::default(),
            &Control::default(),
        )
        .unwrap();
    assert!(later.complete);
    assert_eq!(later.rows.len(), 12);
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

#[test]
fn simultaneous_distinct_and_additional_robot_publications_preserve_snapshot() {
    let (dir, library, a) = common::setup();
    let c = Control::default();
    let b = library.create_robot("B", 2026, None, &c).unwrap();
    let shared = dir.path().join("shared.wpilog");
    let distinct = dir.path().join("distinct.wpilog");
    common::fixture(&shared, false);
    common::fixture(&distinct, true);
    let original = library.import(&shared, &a, &c).unwrap();
    let snapshot = library.snapshot(&c).unwrap();
    let sql = format!("SELECT * FROM memory.raw.robot_{a} ORDER BY _hs_source_sequence");
    let before = snapshot.execute(&sql, Limits::default(), &c).unwrap().rows;
    // Start contenders while holding the writer gate; release it after all spawn.
    let gate = OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.path().join("writer.lock"))
        .unwrap();
    gate.lock_exclusive().unwrap();
    let spawn = |robot: &str, path: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["import", "--robot", robot, "--allow-additional-robot"])
            .arg(path)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let children = [
        spawn(&b, &shared),
        spawn(&b, &shared),
        spawn(&a, &distinct),
        spawn(&b, &distinct),
    ];
    FileExt::unlock(&gate).unwrap();
    let mut statuses = Vec::new();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        statuses.push(value["data"]["status"].as_str().unwrap().to_owned());
    }
    statuses.sort();
    assert_eq!(
        statuses,
        ["duplicate_skipped", "imported", "imported", "imported"]
    );
    assert_eq!(
        snapshot.execute(&sql, Limits::default(), &c).unwrap().rows,
        before
    );
    assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 4);
    assert_complete_source(
        &library,
        &a,
        &original.source_id,
        &std::fs::read(&shared).unwrap(),
        false,
        0,
    );
    for robot in [&a, &b] {
        for (path, changed) in [(&shared, false), (&distinct, true)] {
            let retry = library.import(path, robot, &c).unwrap();
            assert_eq!(retry.status, "duplicate_skipped");
            assert_complete_source(
                &library,
                robot,
                &retry.source_id,
                &std::fs::read(path).unwrap(),
                changed,
                0,
            );
        }
    }
}
