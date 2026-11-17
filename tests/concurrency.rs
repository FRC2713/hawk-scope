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
    struct Publisher(Option<std::process::Child>);
    impl Publisher {
        fn finish(mut self) -> std::process::Output {
            let deadline = Instant::now() + Duration::from_secs(60);
            while self.0.as_mut().unwrap().try_wait().unwrap().is_none() {
                assert!(Instant::now() < deadline, "publisher exceeded 60 seconds");
                thread::sleep(Duration::from_millis(10));
            }
            self.0.take().unwrap().wait_with_output().unwrap()
        }
    }
    impl Drop for Publisher {
        fn drop(&mut self) {
            if let Some(child) = &mut self.0 {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
    let requests = [
        (&b, &shared),
        (&b, &shared),
        (&a, &distinct),
        (&b, &distinct),
    ];
    let children: Vec<_> = requests
        .iter()
        .map(|(robot, path)| Publisher(Some(spawn(robot, path))))
        .collect();
    FileExt::unlock(&gate).unwrap();
    // Collect every child before examining outcomes; failures cannot leave live children behind.
    let outputs: Vec<_> = children.into_iter().map(Publisher::finish).collect();
    let mut statuses = Vec::new();
    let mut retry = Vec::new();
    let mut successful = std::collections::BTreeSet::new();
    for ((robot, path), output) in requests.iter().zip(outputs) {
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        if output.status.success() {
            statuses.push(value["data"]["status"].as_str().unwrap().to_owned());
            successful.insert((
                (*robot).clone(),
                (*path).clone(),
                value["data"]["source_id"].as_str().unwrap().to_owned(),
            ));
        } else {
            assert_eq!(value["error"]["code"], "busy", "{value}");
            retry.push((*robot, *path));
        }
    }
    // Before retries, each successful identity is complete and no failed writer added a partial source.
    assert_eq!(
        snapshot.execute(&sql, Limits::default(), &c).unwrap().rows,
        before
    );
    assert_eq!(
        library.discover("sources", None, &c).unwrap().rows.len(),
        1 + successful.len()
    );
    assert_complete_source(
        &library,
        &a,
        &original.source_id,
        &std::fs::read(&shared).unwrap(),
        false,
        0,
    );
    for (robot, path, source) in &successful {
        assert_complete_source(
            &library,
            robot,
            source,
            &std::fs::read(path).unwrap(),
            path == &distinct,
            0,
        );
    }
    assert_eq!(
        std::fs::read_dir(dir.path().join("originals"))
            .unwrap()
            .count(),
        1 + successful.len()
    );
    // A writer that times out leaves only its complete unpublished input in staging.
    let staged: Vec<_> = std::fs::read_dir(dir.path().join("staging"))
        .unwrap()
        .map(|entry| std::fs::read(entry.unwrap().path()).unwrap())
        .collect();
    assert_eq!(staged.len(), retry.len());
    for bytes in staged {
        assert!(
            bytes == std::fs::read(&shared).unwrap() || bytes == std::fs::read(&distinct).unwrap()
        );
    }
    for (robot, path) in retry {
        let output = Publisher(Some(spawn(robot, path))).finish();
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
#[test]
fn combined_publication_preserves_eager_and_lazy_interpretation() {
    use common::{interpretation_fixture::control, query_consistency_fixture::Fixture};
    let (dir, lib, robot) = common::setup();
    let mut fixture = Fixture::new(&lib, dir.path(), &robot);
    let sql = fixture.sql();
    let eager = lib.snapshot(&control()).unwrap();
    let lazy = lib.snapshot(&control()).unwrap();
    let old = eager.execute(&sql, Limits::default(), &control()).unwrap();
    assert_eq!(old.rows, fixture.expected(false));
    let stale = lib
        .preview_alignment_candidate(&fixture.request(), &control())
        .unwrap();
    // Real executable writer, bounded independently from fixture setup.
    let started = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args([
            "--timeout-seconds",
            "30",
            "import",
            "--robot",
            &robot,
            "--session",
            &fixture.session,
        ])
        .arg(&fixture.extra)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("CLI import exceeded 30 seconds");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let source = envelope["data"]["files"][0]["data"]["source_id"]
        .as_str()
        .unwrap()
        .to_owned();
    fixture.finish_publication(&lib, source);
    let published = lib.query(&sql, Limits::default(), &control()).unwrap();
    assert_eq!(
        lib.apply_alignment_candidate(&stale.html, &stale.digest, &control())
            .unwrap_err()
            .code,
        "stale_candidate"
    );
    let after_rejection = lib.query(&sql, Limits::default(), &control()).unwrap();
    assert_eq!(published.rows, after_rejection.rows);
    assert_eq!(published.snapshot_id, after_rejection.snapshot_id);
    for held in [&eager, &lazy] {
        let result = held.execute(&sql, Limits::default(), &control()).unwrap();
        assert_eq!(result.rows, fixture.expected(false));
        assert_eq!(result.snapshot_id, old.snapshot_id);
        assert_ne!(result.run_id, old.run_id);
        held.execute(
            &format!("SELECT old_speed FROM memory.analytical.robot_{robot}"),
            Limits::default(),
            &control(),
        )
        .unwrap();
        assert_eq!(
            held.execute(
                "SELECT count(*) FROM catalog.fields",
                Limits::default(),
                &control()
            )
            .unwrap()
            .rows[0][0],
            "4"
        );
        let error = held
            .execute(
                &format!("SELECT new_speed FROM memory.analytical.robot_{robot}"),
                Limits::default(),
                &control(),
            )
            .unwrap_err();
        assert_eq!(error.code, "invalid_sql");
        let details = error.details.unwrap();
        assert_eq!(details["snapshot_id"], old.snapshot_id);
        assert!(details["run_id"].as_str().is_some_and(|id| !id.is_empty()));
    }
    let new = lib.query(&sql, Limits::default(), &control()).unwrap();
    assert_eq!(new.rows, fixture.expected(true));
    assert_ne!(new.snapshot_id, old.snapshot_id);
    assert_ne!(new.run_id, old.run_id);
    assert!(
        lib.query(
            &format!("SELECT old_speed FROM memory.analytical.robot_{robot}"),
            Limits::default(),
            &control()
        )
        .is_err()
    );
    lib.query(
        &format!("SELECT new_speed FROM memory.analytical.robot_{robot}"),
        Limits::default(),
        &control(),
    )
    .unwrap();
    assert_eq!(
        lib.query(
            "SELECT count(*) FROM catalog.fields",
            Limits::default(),
            &control()
        )
        .unwrap()
        .rows[0][0],
        "7"
    );
    fixture.assert_rejected_writes(&lib);
    drop(eager);
    drop(lazy);
    let _exclusive =
        hawk_scope::core::locking::Lock::acquire(dir.path(), "lifecycle.lock", true, &control())
            .unwrap();
}
