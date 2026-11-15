mod common;
use hawk_scope::core::{
    Control, Library,
    import::{ImportDestination, ImportOptions, ImportSelection},
    query::Limits,
};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
fn rows(l: &Library, sql: &str) -> Vec<Vec<Value>> {
    l.query(sql, Limits::default(), &Control::default())
        .unwrap()
        .rows
}
fn cli(l: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(l)
        .args(args)
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)))
}
#[test]
fn cli_recovers_mixed_library_without_source_or_inputs_and_regenerates() {
    let parent = tempfile::tempdir().unwrap();
    let source = parent.path().join("source");
    let c = Control::default();
    let l = Library::open(&source).unwrap();
    let robot = l.create_robot("Recover", 2026, Some(2713), &c).unwrap();
    let wp = parent.path().join("input.wpilog");
    common::fixture(&wp, false);
    l.import(&wp, &robot, &c).unwrap();
    let hp = parent.path().join("input.hoot");
    fs::copy("tests/fixtures/synthetic-two-double.hoot", &hp).unwrap();
    assert!(
        l.import_selection_with_progress(
            &[hp.clone()],
            &robot,
            ImportOptions::default(),
            &ImportSelection {
                destination: ImportDestination::CreateSession {
                    label: "Practice".into()
                },
                run_directory: None
            },
            &c,
            |_, _| Ok(())
        )
        .unwrap()
        .complete
    );
    let session = rows(&l, "SELECT id FROM catalog.sessions WHERE name='Practice'")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    l.update_practice(
        &robot,
        &session,
        "Recovered practice",
        &["recovery".into()],
        &c,
    )
    .unwrap();
    let names = [
        "library",
        "robots",
        "sessions",
        "practice_metadata",
        "recordings",
        "sources",
        "fields",
        "source_provenance",
        "controls",
    ];
    let sqls: Vec<_> = names
        .iter()
        .map(|name| format!("SELECT * FROM catalog.{name} ORDER BY ALL"))
        .chain([format!(
            "SELECT * FROM memory.raw.robot_{robot} ORDER BY _hs_source_id,_hs_source_sequence"
        )])
        .collect();
    let expected: Vec<_> = sqls.iter().map(|q| rows(&l, q)).collect();
    let search = l.search_sessions("recovery", None, &c).unwrap().rows;
    let archive = parent.path().join("backup");
    let restored = parent.path().join("restored");
    let result = cli(
        &source,
        &["backup", "--destination", archive.to_str().unwrap()],
    );
    assert_eq!(result["ok"], true, "{result}");
    fs::remove_file(wp).unwrap();
    fs::remove_file(hp).unwrap();
    fs::remove_dir_all(source).unwrap();
    let result = cli(
        &restored,
        &["restore", "--backup", archive.to_str().unwrap()],
    );
    assert_eq!(result["ok"], true, "{result}");
    fs::remove_dir_all(archive).unwrap();
    assert!(fs::read_dir(parent.path()).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".hawk-archive-")
    }));
    let l = Library::open(&restored).unwrap();
    for (q, want) in sqls.iter().zip(&expected) {
        assert_eq!(&rows(&l, q), want, "{q}");
    }
    assert_eq!(
        l.search_sessions("recovery", None, &c).unwrap().rows,
        search
    );
    for row in rows(&l, "SELECT id FROM catalog.sources") {
        l.regenerate(row[0].as_str().unwrap(), &c).unwrap();
    }
    let l = Library::open(&restored).unwrap();
    assert_eq!(rows(&l, sqls.last().unwrap()), *expected.last().unwrap());
    l.create_robot("Subsequent write", 2027, None, &c).unwrap();
    assert_eq!(
        rows(
            &Library::open(restored).unwrap(),
            "SELECT count(*) FROM catalog.robots"
        )[0][0],
        "2"
    );
}
#[test]
fn invalid_archives_and_conflicts_never_publish_or_replace() {
    let parent = tempfile::tempdir().unwrap();
    let c = Control::default();
    let l = Library::open(parent.path().join("source")).unwrap();
    l.initialize(&c).unwrap();
    let archive = parent.path().join("backup");
    l.backup(&archive, &c).unwrap();
    assert_eq!(
        l.backup(&archive, &c).unwrap_err().code,
        "destination_exists"
    );
    assert_eq!(
        l.backup(l.root.join("nested"), &c).unwrap_err().code,
        "invalid_destination"
    );
    let manifest_path = archive.join("manifest.json");
    let original = fs::read(&manifest_path).unwrap();
    let m: Value = serde_json::from_slice(&original).unwrap();
    let target = parent.path().join("restored");
    for change in 0..7 {
        let mut changed = m.clone();
        match change {
            0 => changed["format_version"] = json!(999),
            1 => changed["tables"][0]["file"]["path"] = json!("../outside"),
            2 => changed["tables"][0]["file"]["bytes"] = json!(0),
            3 => changed["tables"][0]["file"]["sha256"] = json!("bad"),
            4 => {
                changed["tables"].as_array_mut().unwrap().remove(0);
            }
            5 => changed["schema_version"] = json!(999),
            _ => changed["runtime"] = json!("unsupported"),
        }
        fs::write(&manifest_path, serde_json::to_vec(&changed).unwrap()).unwrap();
        let result = cli(&target, &["restore", "--backup", archive.to_str().unwrap()]);
        assert_eq!(result["ok"], false, "{result}");
        assert!(!target.exists());
    }
    fs::write(&manifest_path, &original).unwrap();
    let file = archive.join(m["tables"][0]["file"]["path"].as_str().unwrap());
    let content = fs::read(&file).unwrap();
    fs::remove_file(&file).unwrap();
    assert!(Library::restore(&archive, &target, &c).is_err());
    assert!(!target.exists());
    fs::write(file, content).unwrap();
    fs::create_dir(&target).unwrap();
    fs::write(target.join("sentinel"), b"keep").unwrap();
    let result = cli(&target, &["restore", "--backup", archive.to_str().unwrap()]);
    assert_eq!(result["error"]["code"], "destination_exists");
    assert_eq!(fs::read(target.join("sentinel")).unwrap(), b"keep");
}
#[test]
fn cancellation_and_competing_writer_leave_reader_and_recovery_point_intact() {
    let parent = tempfile::tempdir().unwrap();
    let l = Library::open(parent.path().join("source")).unwrap();
    let c = Control::default();
    l.create_robot("Before", 2026, None, &c).unwrap();
    let snapshot = l.snapshot(&c).unwrap();
    let archive = parent.path().join("backup");
    let cancel = Control::default();
    assert_eq!(
        l.backup_with_progress(&archive, &cancel, || {
            cancel.cancel();
            Ok(())
        })
        .unwrap_err()
        .code,
        "cancelled"
    );
    assert!(!archive.exists());
    let mut attempted = false;
    l.backup_with_progress(&archive, &c, || {
        if !attempted {
            attempted = true;
            let result = cli(
                &l.root,
                &[
                    "--timeout-seconds",
                    "1",
                    "robot",
                    "create",
                    "--name",
                    "Blocked",
                    "--season",
                    "2026",
                ],
            );
            assert_eq!(result["ok"], false, "{result}");
        }
        Ok(())
    })
    .unwrap();
    assert!(attempted);
    let target = parent.path().join("restored");
    let cancel = Control::default();
    assert_eq!(
        Library::restore_with_progress(&archive, &target, &cancel, || {
            cancel.cancel();
            Ok(())
        })
        .unwrap_err()
        .code,
        "cancelled"
    );
    assert!(!target.exists());
    Library::restore(&archive, &target, &c).unwrap();
    assert_eq!(
        rows(
            &Library::open(target).unwrap(),
            "SELECT name FROM catalog.robots"
        )[0][0],
        "Before"
    );
    assert_eq!(
        snapshot
            .execute("SELECT name FROM catalog.robots", Limits::default(), &c)
            .unwrap()
            .rows[0][0],
        "Before"
    );
}
#[test]
fn linked_archive_directory_is_rejected() {
    let parent = tempfile::tempdir().unwrap();
    let c = Control::default();
    let l = Library::open(parent.path().join("source")).unwrap();
    l.initialize(&c).unwrap();
    let archive = parent.path().join("backup");
    l.backup(&archive, &c).unwrap();
    let tables = archive.join("tables");
    let moved = parent.path().join("outside");
    fs::rename(&tables, &moved).unwrap();
    #[cfg(windows)]
    {
        let out = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&tables)
            .arg(&moved)
            .output()
            .unwrap();
        assert!(out.status.success());
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&moved, &tables).unwrap();
    let target = parent.path().join("restored");
    assert_eq!(
        Library::restore(&archive, &target, &c).unwrap_err().code,
        "invalid_backup"
    );
    assert!(!target.exists());
    fs::remove_dir(&tables).unwrap();
}

#[test]
fn publication_race_never_replaces_a_new_destination() {
    let root = tempfile::tempdir().unwrap();
    let c = Control::default();
    let l = Library::open(root.path().join("source")).unwrap();
    l.initialize(&c).unwrap();
    let backup = root.path().join("backup");
    let conflict = root.path().join("conflict");
    let mut created = false;
    assert!(
        l.backup_with_progress(&conflict, &c, || {
            if !created {
                fs::create_dir(&conflict)?;
                fs::write(conflict.join("sentinel"), b"keep")?;
                created = true;
            }
            Ok(())
        })
        .is_err()
    );
    assert_eq!(fs::read(conflict.join("sentinel")).unwrap(), b"keep");
    l.backup(&backup, &c).unwrap();
    let restored = root.path().join("restored");
    let mut created = false;
    assert!(
        Library::restore_with_progress(&backup, &restored, &c, || {
            if !created {
                fs::create_dir(&restored)?;
                fs::write(restored.join("sentinel"), b"keep")?;
                created = true;
            }
            Ok(())
        })
        .is_err()
    );
    assert_eq!(fs::read(restored.join("sentinel")).unwrap(), b"keep");
}

#[test]
fn backup_history_roundtrip_preserves_links_context_and_retry_and_rejects_corruption() {
    use hawk_scope::core::history::{Search, Submission};
    let dir = tempfile::tempdir().unwrap();
    let c = Control::default();
    let library = Library::open(dir.path().join("source")).unwrap();
    let robot = library
        .create_robot("Captured robot", 2026, None, &c)
        .unwrap();
    let mut request = Submission::new(
        "SELECT 9007199254740993::BIGINT".into(),
        "cli",
        Limits::default(),
    );
    request.name = Some("Exact value".into());
    request.requested_context.robot_id = Some(robot.clone());
    let first = library.submit_query(request.clone(), &c).unwrap();
    request.origin = "desktop".into();
    request.source_history_id = Some(first.run_id.clone());
    let second = library.submit_query(request, &c).unwrap();
    let before = library.history_get(&second.run_id, &c).unwrap();
    assert_eq!(
        before.requested_context.robot_label.as_deref(),
        Some("Captured robot")
    );
    let archive = dir.path().join("archive");
    library.backup(&archive, &c).unwrap();
    let destination = dir.path().join("restored");
    Library::restore(&archive, &destination, &c).unwrap();
    let restored = Library::open(&destination).unwrap();
    let after = restored.history_get(&second.run_id, &c).unwrap();
    assert_eq!(
        serde_json::to_value(&before).unwrap(),
        serde_json::to_value(&after).unwrap()
    );
    let operation = second.history_save.unwrap().operation_id;
    assert_eq!(
        restored.history_retry(&operation, &c).unwrap().id,
        second.run_id
    );
    assert_eq!(
        restored
            .history_search(
                &Search {
                    robot_id: Some(robot),
                    limit: 10,
                    ..Default::default()
                },
                &c
            )
            .unwrap()
            .records
            .len(),
        2
    );
    let recovery = archive
        .join("history-recovery")
        .join(format!("{operation}.json"));
    fs::write(&recovery, "corrupt").unwrap();
    let rejected = dir.path().join("must-not-publish");
    assert!(Library::restore(&archive, &rejected, &c).is_err());
    assert!(!rejected.exists());
    assert_eq!(
        library.history_get(&first.run_id, &c).unwrap().outcome,
        "success"
    );
}
