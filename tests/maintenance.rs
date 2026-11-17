mod common;
use hawk_scope::core::{Control, Library, query::Limits};
use std::{fs, process::Command};
fn cli(root: &std::path::Path) -> serde_json::Value {
    cli_timeout(root, "120")
}
fn cli_timeout(root: &std::path::Path, timeout: &str) -> serde_json::Value {
    let out = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(root)
        .args(["--timeout-seconds", timeout, "maintenance"])
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap()
}
// Test-only writable attachment for manufacturing compatibility/physical-file fixtures.
fn fixture_connection(root: &std::path::Path) -> duckdb::Connection {
    let config = duckdb::Config::default()
        .allow_unsigned_extensions()
        .unwrap();
    let conn = duckdb::Connection::open_in_memory_with_flags(config).unwrap();
    conn.execute_batch("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET checkpoint_on_detach=DISABLED; PRAGMA disable_checkpoint_on_shutdown;").unwrap();
    let platform = if cfg!(windows) {
        "windows_amd64"
    } else if cfg!(target_os = "macos") {
        "osx_arm64"
    } else {
        "linux_amd64"
    };
    let runtime = std::env::var_os("HAWK_SCOPE_RUNTIME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("runtime")
                .join(platform)
        });
    let quote = |p: &std::path::Path| {
        format!(
            "'{}'",
            p.to_string_lossy().replace('\\', "/").replace('\'', "''")
        )
    };
    for extension in ["sqlite_scanner", "ducklake"] {
        conn.execute_batch(&format!(
            "LOAD {}",
            quote(&runtime.join(format!("{extension}.duckdb_extension")))
        ))
        .unwrap();
    }
    let catalog = root
        .join("catalog.sqlite")
        .to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "''");
    conn.execute_batch(&format!("ATTACH 'ducklake:sqlite:{catalog}' AS lake (DATA_PATH {}, AUTOMATIC_MIGRATION false); USE lake;", quote(&root.join("data")))).unwrap();
    conn
}
#[test]
fn retains_obsolete_files_preserving_current_data_and_unknown_entries() {
    let (dir, l, robot) = common::setup();
    let c = Control::default();
    let input = dir.path().join("input.wpilog");
    common::fixture(&input, false);
    let imported = l.import(&input, &robot, &c).unwrap();
    fixture_connection(&l.root)
        .execute_batch("CALL ducklake_flush_inlined_data('lake')")
        .unwrap();
    l.regenerate(&imported.source_id, &c).unwrap();
    let sql = format!("SELECT * FROM memory.raw.robot_{robot} ORDER BY _hs_source_sequence");
    let before = l.query(&sql, Limits::default(), &c).unwrap().rows;
    let tables = [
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
    let records: Vec<_> = tables
        .iter()
        .map(|t| {
            l.query(&format!("SELECT * FROM catalog.{t}"), Limits::default(), &c)
                .unwrap()
                .rows
        })
        .collect();
    let abandoned = dir
        .path()
        .join("staging/0123456789abcdef0123456789abcdef.wpilog");
    fs::write(&abandoned, b"abandoned").unwrap();
    let unknown = dir.path().join("staging/unknown.wpilog");
    fs::write(&unknown, b"preserve").unwrap();
    let directory = dir
        .path()
        .join("staging/0123456789abcdef0123456789abcdef.hoot");
    fs::create_dir(&directory).unwrap();
    let unreferenced = dir.path().join("originals/unreferenced.wpilog");
    fs::write(&unreferenced, b"preserve").unwrap();
    let originals: Vec<_> = fs::read_dir(dir.path().join("originals"))
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let bytes = fs::read(&p).unwrap();
            (p, bytes)
        })
        .collect();
    let mut pending = vec![l.root.join("data")];
    let mut retained = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                retained.push((path.clone(), fs::read(path).unwrap()));
            }
        }
    }
    let snapshots = fixture_connection(&l.root)
        .query_row("SELECT count(*) FROM ducklake_snapshots('lake')", [], |r| {
            r.get::<_, u64>(0)
        })
        .unwrap();
    let report = cli(dir.path());
    assert_eq!(report["ok"], true, "{report}");
    assert_eq!(report["data"]["removed_staging_files"], 1);
    assert_eq!(report["data"]["removed_derived_files"], 0);
    assert_eq!(report["data"]["expired_snapshots"], 0);
    assert_eq!(report["data"]["reclaimed_bytes"], 9);
    assert!(report["data"]["retained_derived_files"].as_u64().unwrap() > 0);
    assert!(report["data"]["retained_derived_bytes"].as_u64().unwrap() > 0);
    assert!(report["data"]["retained_snapshots"].as_u64().unwrap() > 1);
    assert_eq!(report["data"]["retained_snapshots"], snapshots);
    assert_eq!(report["data"]["retained_derived_files"], retained.len());
    assert_eq!(
        report["data"]["retained_derived_bytes"],
        retained.iter().map(|(_, b)| b.len() as u64).sum::<u64>()
    );
    for (path, bytes) in retained {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
    assert!(!abandoned.exists());
    assert!(unknown.exists() && directory.is_dir());
    for (path, bytes) in originals {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
    let reopened = Library::open(dir.path()).unwrap();
    assert_eq!(
        reopened.query(&sql, Limits::default(), &c).unwrap().rows,
        before
    );
    for (t, rows) in tables.iter().zip(records) {
        assert_eq!(
            reopened
                .query(&format!("SELECT * FROM catalog.{t}"), Limits::default(), &c)
                .unwrap()
                .rows,
            rows
        );
    }
    assert_eq!(cli(dir.path())["ok"], true);
}
#[test]
fn held_reader_defers_separate_process_cleanup() {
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
        .args(["--exact", "child_lock_owner", "--nocapture"])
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

#[test]
fn cli_rejects_unsupported_version_without_committed_changes() {
    let (dir, l, robot) = common::setup();
    fixture_connection(&l.root)
        .execute_batch("UPDATE catalog.library SET schema_version=99")
        .unwrap();
    let before = fs::read(dir.path().join("catalog.sqlite")).unwrap();
    // A missing and an empty WAL both contain no committed frames.
    let wal = fs::read(dir.path().join("catalog.sqlite-wal")).unwrap_or_default();
    let input = dir.path().join("input.wpilog");
    common::fixture(&input, false);
    for args in [
        vec!["catalog", "robots"],
        vec!["robot", "create", "--name", "No", "--season", "2026"],
        vec!["import", "--robot", &robot, input.to_str().unwrap()],
        vec!["maintenance"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(args)
            .output()
            .unwrap();
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["error"]["code"], "unsupported_schema", "{result}");
        assert!(
            result["error"]["details"]["metadata_version"]
                .as_str()
                .unwrap()
                .contains("99")
        );
        assert_eq!(fs::read(dir.path().join("catalog.sqlite")).unwrap(), before);
        assert_eq!(
            fs::read(dir.path().join("catalog.sqlite-wal")).unwrap_or_default(),
            wal
        );
    }
    assert_eq!(fs::read_dir(dir.path().join("staging")).unwrap().count(), 0);
}
