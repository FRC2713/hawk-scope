mod common;
use std::process::Command;

#[test]
fn cli_rejects_legacy_library_without_automatic_upgrade() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("old");
    let library = hawk_scope::core::Library::open(&root).unwrap();
    let robot = library
        .create_robot("CLI legacy", 2026, None, &Default::default())
        .unwrap();
    let conn = duckdb::Connection::open_in_memory_with_flags(
        duckdb::Config::default()
            .allow_unsigned_extensions()
            .unwrap(),
    )
    .unwrap();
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
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("runtime")
                .join(platform)
        });
    let quoted = |p: std::path::PathBuf| {
        format!(
            "'{}'",
            p.to_string_lossy().replace('\\', "/").replace('\'', "''")
        )
    };
    for extension in ["sqlite_scanner", "ducklake"] {
        conn.execute_batch(&format!(
            "LOAD {}",
            quoted(runtime.join(format!("{extension}.duckdb_extension")))
        ))
        .unwrap();
    }
    conn.execute_batch(&format!("ATTACH 'ducklake:sqlite:{}' AS lake (DATA_PATH {}, AUTOMATIC_MIGRATION false); USE lake; BEGIN; DROP TABLE telemetry.robot_{robot}; CREATE TABLE telemetry.robot_{robot} (source_id VARCHAR,source_sequence BIGINT,source_time_us BIGINT); DROP TABLE catalog.raw_columns; DROP TABLE catalog.storage_layout; UPDATE catalog.library SET schema_version=1; COMMIT",root.join("catalog.sqlite").to_string_lossy().replace('\\',"/").replace('\'',"''"),quoted(root.join("data")))).unwrap();
    drop(conn);
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(&root)
        .args([
            "query",
            "--sql",
            "SELECT schema_version FROM catalog.library",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "unsupported_schema");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("Updating"));
    assert!(!root.join("history-recovery").exists());
    assert!(!std::fs::read_dir(&root).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("history-owner-")
    }));
}
#[test]
fn cli_structured_journey() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
            panic!(
                "args={args:?}, status={}, stdout={}, stderr={}, error={e}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        (output.status, value)
    };
    let (status, created) = run(&["robot", "create", "--name", "CLI", "--season", "2026"]);
    assert!(status.success(), "{created}");
    let robot = created["data"]["robot_id"].as_str().unwrap();
    let p = dir.path().join("input.wpilog");
    common::fixture(&p, false);
    let (status, result) = run(&["import", "--robot", robot, "input.wpilog"]);
    assert!(status.success(), "{result}");
    assert_eq!(result["data"]["status"], "imported");
    let source = result["data"]["source_id"].as_str().unwrap();
    std::fs::remove_file(&p).unwrap();
    let (status, regenerated) = run(&["regenerate", "--source", source]);
    assert!(status.success(), "{regenerated}");
    assert_eq!(regenerated["data"]["status"], "regenerated");
    assert_eq!(regenerated["data"]["revision"], 2);
    let (status, missing) = run(&["regenerate", "--source", "missing"]);
    assert!(!status.success());
    assert_eq!(missing["error"]["code"], "missing_entity");
    let (_, provenance) = run(&[
        "query",
        "--sql",
        "SELECT original_path FROM catalog.sources",
    ]);
    assert!(std::path::Path::new(provenance["data"]["rows"][0][0].as_str().unwrap()).is_absolute());
    let (status, result) = run(&["query", "--sql", "SELECT count(*) FROM catalog.sources"]);
    assert!(status.success(), "{result}");
    assert_eq!(result["data"]["rows"][0][0], "1");
    let (status, result) = run(&["query", "--sql", "DELETE FROM catalog.sources"]);
    assert!(!status.success());
    assert_eq!(result["error"]["code"], "read_only_violation");
}
#[test]
fn packaged_cli_uses_adjacent_runtime() {
    let dir = tempfile::tempdir().unwrap();
    let executable = dir.path().join(if cfg!(windows) {
        "hawk-scope.exe"
    } else {
        "hawk-scope"
    });
    std::fs::copy(env!("CARGO_BIN_EXE_hawk-scope"), &executable).unwrap();
    let platform = if cfg!(windows) {
        "windows_amd64"
    } else if cfg!(target_os = "macos") {
        "osx_arm64"
    } else {
        "linux_amd64"
    };
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("runtime")
        .join(platform);
    let destination = dir.path().join("runtime").join(platform);
    std::fs::create_dir_all(&destination).unwrap();
    for name in [
        "ducklake.duckdb_extension",
        "sqlite_scanner.duckdb_extension",
        "manifest.json",
    ] {
        std::fs::copy(source.join(name), destination.join(name)).unwrap();
    }
    let run = |args: &[&str]| {
        Command::new(&executable)
            .current_dir(dir.path())
            .arg("--library")
            .arg(dir.path().join("library"))
            .env_remove("HAWK_SCOPE_RUNTIME")
            .env("HTTP_PROXY", "http://127.0.0.1:1")
            .env("HTTPS_PROXY", "http://127.0.0.1:1")
            .args(args)
            .output()
            .unwrap()
    };
    let created = run(&["robot", "create", "--name", "Packaged", "--season", "2026"]);
    assert!(
        created.status.success(),
        "{}",
        String::from_utf8_lossy(&created.stdout)
    );
    let created: serde_json::Value = serde_json::from_slice(&created.stdout).unwrap();
    let robot = created["data"]["robot_id"].as_str().unwrap();
    let fixture = dir.path().join("packaged.wpilog");
    common::fixture(&fixture, false);
    let imported = run(&["import", "--robot", robot, fixture.to_str().unwrap()]);
    assert!(
        imported.status.success(),
        "{}",
        String::from_utf8_lossy(&imported.stdout)
    );
    let imported: serde_json::Value = serde_json::from_slice(&imported.stdout).unwrap();
    assert_eq!(imported["data"]["status"], "imported");
    let sources = run(&["catalog", "sources"]);
    assert!(sources.status.success());
    let sources: serde_json::Value = serde_json::from_slice(&sources.stdout).unwrap();
    assert_eq!(sources["data"]["rows"].as_array().unwrap().len(), 1);
    let schema = run(&["schema", "--robot", robot]);
    assert!(schema.status.success());
    let schema: serde_json::Value = serde_json::from_slice(&schema.stdout).unwrap();
    let fields = &schema["data"]["fields"];
    let columns = fields["columns"].as_array().unwrap();
    let field_name = columns.iter().position(|c| c["name"] == "name").unwrap();
    let column_name = columns
        .iter()
        .position(|c| c["name"] == "column_name")
        .unwrap();
    let field = fields["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[field_name] == "/value")
        .unwrap();
    let column = field[column_name].as_str().unwrap();
    let relation = schema["data"]["relation"].as_str().unwrap();
    let sql = format!(
        "SELECT {column} FROM {relation} WHERE {column} IS NOT NULL ORDER BY _hs_source_sequence"
    );
    let queried = run(&["query", "--sql", &sql]);
    assert!(queried.status.success());
    let queried: serde_json::Value = serde_json::from_slice(&queried.stdout).unwrap();
    assert_eq!(
        queried["data"]["rows"],
        serde_json::json!([["9007199254740993"], ["42"]])
    );
    let rejected = run(&["query", "--sql", "DELETE FROM catalog.sources"]);
    assert!(!rejected.status.success());
    let rejected: serde_json::Value = serde_json::from_slice(&rejected.stdout).unwrap();
    assert_eq!(rejected["error"]["code"], "read_only_violation");
    let runtime = run(&["runtime"]);
    assert!(runtime.status.success());
    let value: serde_json::Value = serde_json::from_slice(&runtime.stdout).unwrap();
    assert_eq!(value["data"]["sqlite_version"], "3.54.1");
    assert_eq!(value["data"]["journal_mode"], "wal");
    // The adjacent package is authoritative, even when the build workspace has
    // another usable runtime. A broken installation must not pass via fallback.
    std::fs::remove_file(destination.join("sqlite_scanner.duckdb_extension")).unwrap();
    let missing = run(&["runtime"]);
    assert!(!missing.status.success());
    let missing: serde_json::Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(missing["error"]["code"], "runtime_missing");
    // Removing the entire runtime must not make a copied package resolve the
    // compile-time workspace path either.
    std::fs::rename(
        dir.path().join("runtime"),
        dir.path().join("runtime-unavailable"),
    )
    .unwrap();
    let missing = run(&["runtime"]);
    assert!(!missing.status.success());
    let missing: serde_json::Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(missing["error"]["code"], "runtime_missing");
}

#[test]
fn cli_bounds_sql_input_and_waits_cancellably() {
    use std::{
        io::Write,
        process::Stdio,
        time::{Duration, Instant},
    };
    let dir = tempfile::tempdir().unwrap();
    let command = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_hawk-scope"));
        command.arg("--library").arg(dir.path());
        command
    };
    let mut child = command()
        .args(["--timeout-seconds", "1", "query"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let open_pipe = child.stdin.take().unwrap();
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if started.elapsed() > Duration::from_secs(8) {
            let _ = child.kill();
            panic!("Open stdin ignored the operation deadline");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    drop(open_pipe);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "timeout"
    );
    let oversized = vec![b' '; 1024 * 1024 + 1];
    let sql_file = dir.path().join("oversized.sql");
    std::fs::write(&sql_file, &oversized).unwrap();
    let output = command()
        .args(["query", "--file"])
        .arg(&sql_file)
        .output()
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "invalid_sql"
    );
    let mut child = command()
        .arg("query")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(&oversized).unwrap();
    // Keep the producer open: the overflow sentinel suffices without EOF.
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if started.elapsed() > Duration::from_secs(8) {
            let _ = child.kill();
            panic!("Oversized stdin waited for EOF");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    drop(input);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "invalid_sql"
    );
    let output = command()
        .args([
            "--timeout-seconds",
            "18446744073709551615",
            "query",
            "--sql",
            "SELECT 1",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "invalid_arguments"
    );
}

#[test]
fn cli_mixed_batch_and_explicit_additional_robot() {
    let (dir, library, a) = common::setup();
    let c = Default::default();
    let b = library.create_robot("B", 2026, None, &c).unwrap();
    let shared = dir.path().join("shared.wpilog");
    let fresh = dir.path().join("fresh.wpilog");
    let invalid = dir.path().join("invalid.wpilog");
    common::fixture(&shared, false);
    common::fixture(&fresh, true);
    std::fs::write(&invalid, b"invalid").unwrap();
    library.import(&shared, &a, &c).unwrap();
    let run = |extra: &[&str], paths: &[&std::path::Path]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["import", "--robot", &b])
            .args(extra)
            .args(paths)
            .output()
            .unwrap();
        (
            output.status.code(),
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
        )
    };
    let paths = [
        fresh.as_path(),
        invalid.as_path(),
        fresh.as_path(),
        shared.as_path(),
    ];
    let (code, result) = run(&[], &paths);
    assert_eq!(code, Some(1));
    assert_eq!(result["error"]["code"], "batch_incomplete");
    let files = &result["error"]["details"]["files"];
    assert_eq!(files[0]["data"]["status"], "imported");
    assert_eq!(files[1]["error"]["code"], "decode");
    assert_eq!(files[2]["data"]["status"], "duplicate_skipped");
    assert_eq!(files[3]["error"]["code"], "required_choice");
    let (_, retry) = run(&[], &paths);
    assert_eq!(
        retry["error"]["details"]["files"][0]["data"]["source_id"],
        files[0]["data"]["source_id"]
    );
    assert_eq!(
        retry["error"]["details"]["files"][0]["data"]["status"],
        "duplicate_skipped"
    );
    let (code, allowed) = run(&["--allow-additional-robot"], &[shared.as_path()]);
    assert_eq!(code, Some(0));
    let (code, retry) = run(&[], &[shared.as_path()]);
    assert_eq!(code, Some(0));
    assert_eq!(retry["data"]["source_id"], allowed["data"]["source_id"]);
    assert_eq!(retry["data"]["status"], "duplicate_skipped");
}

#[test]
fn cli_hoot_requires_destination_and_accepts_declared_run() {
    let directory = tempfile::tempdir().unwrap();
    let run = directory.path().join("run");
    std::fs::create_dir(&run).unwrap();
    let input = run.join("rio.hoot");
    std::fs::write(&input, include_bytes!("fixtures/synthetic-two-double.hoot")).unwrap();
    let command = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(directory.path().join("library"))
            .args(args)
            .output()
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        (output.status, value)
    };
    let (_, created) = command(&["robot", "create", "--name", "Hoot", "--season", "2026"]);
    let robot = created["data"]["robot_id"].as_str().unwrap();
    let (status, missing) = command(&["import", "--robot", robot, input.to_str().unwrap()]);
    assert!(!status.success());
    assert_eq!(missing["error"]["code"], "destination_required");
    assert!(missing["error"]["details"]["header_evidence"].is_object());
    let (status, imported) = command(&[
        "import",
        "--robot",
        robot,
        "--new-session",
        "Practice",
        "--run-directory",
        run.to_str().unwrap(),
    ]);
    assert!(status.success(), "{imported}");
    assert_eq!(imported["data"]["complete"], true);
    let (_, provenance) = command(&["catalog", "source_provenance", "--robot", robot]);
    assert_eq!(provenance["data"]["rows"].as_array().unwrap().len(), 1);
}

#[test]
fn cli_manifest_reviews_resolves_and_retries_mixed_groups() {
    let (dir, library, robot) = common::setup();
    let control = Default::default();
    let other = library.create_robot("Other", 2026, None, &control).unwrap();
    let wpilog = dir.path().join("input.wpilog");
    common::fixture(&wpilog, false);
    library.import(&wpilog, &other, &control).unwrap();
    let hoot = dir.path().join("loose.hoot");
    std::fs::write(&hoot, include_bytes!("fixtures/synthetic-two-double.hoot")).unwrap();
    let excluded = dir.path().join("notes.txt");
    std::fs::write(&excluded, "keep excluded").unwrap();
    let manifest = dir.path().join("batch.json");
    let mut request = serde_json::json!({"groups": [
        {"inputs": [wpilog], "robot_id": robot},
        {"inputs": [hoot], "robot_id": robot},
        {"inputs": [excluded], "robot_id": robot, "excluded": true}
    ]});
    let run = |command: &str, request: &serde_json::Value| {
        std::fs::write(&manifest, serde_json::to_vec(request).unwrap()).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .arg(command)
            .arg("--manifest")
            .arg(&manifest)
            .output()
            .unwrap();
        (
            output.status,
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
        )
    };
    let (status, review) = run("import-review", &request);
    assert!(status.success(), "{review}");
    assert_eq!(review["data"]["groups"][0]["state"], "decision");
    assert_eq!(review["data"]["groups"][1]["state"], "decision");
    assert_eq!(review["data"]["groups"][2]["state"], "excluded");
    assert_eq!(
        library
            .discover("sources", None, &control)
            .unwrap()
            .rows
            .len(),
        1
    );
    let (status, unresolved) = run("import-execute", &request);
    assert!(!status.success(), "{unresolved}");
    assert_eq!(
        library
            .discover("sources", Some(&robot), &control)
            .unwrap()
            .rows
            .len(),
        0
    );
    request["groups"][0]["allow_additional_robot_for"] = serde_json::json!(robot);
    request["groups"][1]["destination"] =
        serde_json::json!({"kind":"create_session", "label":"Practice"});
    let (_, review) = run("import-review", &request);
    assert_eq!(review["data"]["groups"][0]["state"], "ready");
    assert_eq!(review["data"]["groups"][1]["state"], "ready");
    let (status, imported) = run("import-execute", &request);
    assert_eq!(status.code(), Some(1));
    assert_eq!(imported["error"]["code"], "batch_incomplete");
    let files = &imported["error"]["details"]["files"];
    assert_eq!(files[0]["data"]["status"], "imported", "{imported}");
    assert_eq!(files[1]["data"]["status"], "imported", "{imported}");
    assert_eq!(files.as_array().unwrap().len(), 3);
    assert_eq!(files[2]["status"], "not_attempted");
    assert_eq!(files[2]["error"]["code"], "excluded");
    let (_, retry) = run("import-execute", &request);
    let files = &retry["error"]["details"]["files"];
    assert_eq!(files[0]["data"]["status"], "duplicate_skipped", "{retry}");
    assert_eq!(files[1]["data"]["status"], "duplicate_skipped", "{retry}");
    assert_eq!(
        library
            .discover("sources", Some(&robot), &control)
            .unwrap()
            .rows
            .len(),
        2
    );
    // A permission copied to a different target is not authorization for it.
    let third = library.create_robot("Third", 2026, None, &control).unwrap();
    request["groups"][0]["robot_id"] = serde_json::json!(third);
    let (_, review) = run("import-review", &request);
    assert_eq!(review["data"]["groups"][0]["state"], "decision");
}

#[test]
fn cli_manifest_rejects_malformed_and_oversized_input() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("batch.json");
    for content in [
        b"{broken".to_vec(),
        vec![b' '; 1024 * 1024 + 1],
        br#"{"groups":[{"inputs":["ignored.wpilog"],"exclude":true}]}"#.to_vec(),
        br#"{"groups":[]}"#.to_vec(),
        br#"{"groups":[{"inputs":[],"robot_id":"robot"}]}"#.to_vec(),
    ] {
        std::fs::write(&manifest, content).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["import-execute", "--manifest"])
            .arg(&manifest)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["error"]["code"], "invalid_arguments");
    }
}

#[test]
fn cli_manifest_attaches_hoot_to_existing_session_with_separate_recording() {
    let (dir, library, robot) = common::setup();
    let c = Default::default();
    let original = dir.path().join("original.wpilog");
    common::fixture(&original, false);
    library.import(&original, &robot, &c).unwrap();
    let sessions = library.discover("sessions", None, &c).unwrap().rows;
    let session = sessions[0][0].as_str().unwrap();
    let hoot = dir.path().join("attached.hoot");
    std::fs::write(&hoot, include_bytes!("fixtures/synthetic-two-double.hoot")).unwrap();
    let manifest = dir.path().join("attached.json");
    std::fs::write(
        &manifest,
        serde_json::to_vec(&serde_json::json!({"groups": [{
            "inputs": [hoot], "robot_id": robot,
            "destination": {"kind": "attach_session", "session_id": session}
        }]}))
        .unwrap(),
    )
    .unwrap();
    for command in ["import-review", "import-execute"] {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .arg(command)
            .arg("--manifest")
            .arg(&manifest)
            .output()
            .unwrap();
        let response: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(output.status.success(), "{response}");
        if command == "import-review" {
            assert_eq!(response["data"]["groups"][0]["state"], "ready");
            assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 1);
        } else {
            assert_eq!(response["data"]["files"][0]["data"]["status"], "imported");
        }
    }
    let recordings = library.discover("recordings", None, &c).unwrap().rows;
    assert_eq!(recordings.len(), 2);
    assert!(recordings.iter().all(|r| r[1] == session));
    assert_ne!(recordings[0][0], recordings[1][0]);
    assert_eq!(
        library.discover("sessions", None, &c).unwrap().rows.len(),
        1
    );
}

#[test]
fn cli_repeated_path_failures_retain_requested_group_and_robot() {
    let (dir, library, robot) = common::setup();
    let c = Default::default();
    let other = library.create_robot("Other", 2026, None, &c).unwrap();
    let path = dir.path().join("broken.wpilog");
    std::fs::write(&path, b"broken").unwrap();
    let manifest = dir.path().join("batch.json");
    let groups: Vec<_> = [&robot, &other]
        .into_iter()
        .map(|robot| {
            serde_json::json!({
                "inputs": [path], "robot_id": robot, "allow_additional_robot_for": robot
            })
        })
        .collect();
    std::fs::write(
        &manifest,
        serde_json::to_vec(&serde_json::json!({"groups": groups})).unwrap(),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["import-execute", "--manifest"])
        .arg(&manifest)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let response: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = response["error"]["details"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    for (index, file) in files.iter().enumerate() {
        assert_eq!(file["status"], "failed");
        assert_eq!(file["error"]["details"]["group_index"], index);
        assert_eq!(
            file["error"]["details"]["requested_robot"],
            [&robot, &other][index].as_str()
        );
    }
}

#[test]
fn cli_practice_discovery_and_storage() {
    let (dir, library, robot) = common::setup();
    let input = dir.path().join("practice.wpilog");
    common::fixture(&input, false);
    let imported = library.import(&input, &robot, &Default::default()).unwrap();
    let session = library
        .discover("sessions", Some(&robot), &Default::default())
        .unwrap()
        .rows[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(args)
            .output()
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        (output.status.success(), value)
    };
    let (ok, value) = run(&[
        "practice",
        "--robot",
        &robot,
        "--session",
        &session,
        "--name",
        "Drive tuning",
        "--tag",
        "PID",
        "--tag",
        " pid ",
    ]);
    assert!(ok, "{value}");
    let (ok, value) = run(&["search", "pid", "--robot", &robot]);
    assert!(ok, "{value}");
    assert_eq!(value["data"]["rows"][0][0], session);
    assert_eq!(value["data"]["rows"][0][8], "[\"pid\"]");
    let (ok, value) = run(&["catalog", "recordings", "--robot", &robot]);
    assert!(ok, "{value}");
    assert_eq!(value["data"]["rows"][0][1], session);
    let (ok, value) = run(&["catalog", "source_provenance", "--robot", &robot]);
    assert!(ok, "{value}");
    assert_eq!(value["data"]["rows"][0][0], imported.source_id);
    let (ok, value) = run(&[
        "practice",
        "--robot",
        "wrong",
        "--session",
        &session,
        "--name",
        "No",
    ]);
    assert!(!ok);
    assert_eq!(value["error"]["code"], "ownership_mismatch");
    std::fs::write(library.root.join("additional-managed-data"), [0; 100]).unwrap();
    let (ok, value) = run(&["storage"]);
    assert!(ok, "{value}");
    assert_eq!(value["data"]["path"], library.root.to_str().unwrap());
    assert!(
        value["data"]["total_bytes"].as_u64().unwrap()
            > std::fs::metadata(input).unwrap().len() + 100
    );
}

#[test]
fn cli_matches_independent_two_session_raw_and_analytical_oracles() {
    use common::interpretation_fixture as f;
    use hawk_scope::core::import::ImportDestination;
    let (dir, library, robot) = common::setup();
    let a = dir.path().join("interpretation-session-a.wpilog");
    let b = dir.path().join("interpretation-session-b.wpilog");
    f::session_a(&a);
    f::session_b(&b);
    let sources = [
        f::import(
            &library,
            &a,
            &robot,
            ImportDestination::CreateSession { label: "S1".into() },
        ),
        f::import(
            &library,
            &b,
            &robot,
            ImportDestination::CreateSession { label: "S2".into() },
        ),
    ];
    for (sql, expected) in [
        (
            f::raw_comparison(&library, &robot, &sources),
            f::raw_expected(),
        ),
        (f::comparison(&library, &robot, &sources), f::expected()),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["--timeout-seconds", "30", "query", "--sql", &sql])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["data"]["rows"], serde_json::json!(expected));
        assert_eq!(result["data"]["complete"], true);
    }
}

#[test]
fn cli_shared_names_across_sessions_and_confirmed_removal() {
    use hawk_scope::core::{mappings::SignalInput, query::Limits};
    let (dir, library, robot) = common::setup();
    let mut fields = vec![];
    let mut sources = vec![];
    for (name, value) in [("old", 9007199254740993i64), ("new", 42)] {
        let path = dir.path().join(format!("{name}.wpilog"));
        common::interpretation_fixture::write(
            &path,
            &[(name, "int64")],
            &[(1, 10, value.to_le_bytes().to_vec())],
        );
        let source = common::interpretation_fixture::import(
            &library,
            &path,
            &robot,
            hawk_scope::core::import::ImportDestination::CreateSession { label: name.into() },
        );
        fields.push(common::interpretation_fixture::declaration(
            &library, &source, name,
        ));
        sources.push(source);
    }
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["--timeout-seconds", "30"])
            .args(args)
            .output()
            .unwrap();
        serde_json::from_slice::<serde_json::Value>(&output.stdout)
            .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&output.stderr)))
    };
    let mut args = vec![
        "robot", "signal", "--robot", &robot, "create", "--name", "speed", "--field", &fields[0],
        "--field", &fields[1],
    ];
    let aliases = (0..10).map(|i| format!("alias{i}")).collect::<Vec<_>>();
    for alias in &aliases {
        args.extend(["--alias", alias]);
    }
    let created = run(&args);
    assert_eq!(created["ok"], true, "{created}");
    let signal = created["data"]["id"].as_str().unwrap();
    let columns = aliases
        .iter()
        .flat_map(|a| {
            [
                a.clone(),
                format!("{a}_origin_field_id"),
                format!("{a}_origin_sequence"),
                format!("{a}_origin_time_us"),
            ]
        })
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT {columns} FROM lake.analytical.robot_{robot} ORDER BY CASE WHEN _hs_source_id='{}' THEN 0 ELSE 1 END",
        sources[0]
    );
    let result = run(&["query", "--sql", &sql]);
    assert_eq!(result["ok"], true, "{result}");
    for (i, value) in ["9007199254740993", "42"].into_iter().enumerate() {
        for alias in 0..10 {
            let offset = alias * 4;
            assert_eq!(result["data"]["rows"][i][offset], value);
            assert_eq!(result["data"]["rows"][i][offset + 1], fields[i]);
            assert_eq!(result["data"]["rows"][i][offset + 2], "0");
            assert_eq!(result["data"]["rows"][i][offset + 3], "10");
        }
    }
    assert_eq!(
        run(&["schema", "--robot", &robot])["data"]["signal_names"]["rows"]
            .as_array()
            .unwrap()
            .len(),
        11
    );
    assert_eq!(
        run(&[
            "robot",
            "signal",
            "--robot",
            &robot,
            "remove",
            "--signal",
            signal,
            "--expected-revision",
            "1"
        ])["error"]["code"],
        "confirmation_required"
    );
    let update = SignalInput {
        name: "speed".into(),
        aliases: vec![],
        field_ids: fields,
    };
    library
        .update_signal(
            &robot,
            signal,
            1,
            &update,
            &common::interpretation_fixture::control(),
        )
        .unwrap();
    assert_eq!(
        run(&[
            "robot",
            "signal",
            "--robot",
            &robot,
            "remove",
            "--signal",
            signal,
            "--expected-revision",
            "1",
            "--confirm",
            signal
        ])["error"]["code"],
        "stale_revision"
    );
    assert_eq!(
        run(&[
            "robot",
            "signal",
            "--robot",
            &robot,
            "remove",
            "--signal",
            signal,
            "--expected-revision",
            "2",
            "--confirm",
            signal
        ])["ok"],
        true
    );
    assert_eq!(
        library
            .query(
                &format!("SELECT count(*) FROM lake.raw.robot_{robot}"),
                Limits::default(),
                &common::interpretation_fixture::control()
            )
            .unwrap()
            .rows[0][0],
        "2"
    );
}
#[test]
fn cli_alignment_discovery_reference_and_stale_request() {
    use common::{alignment_fixture as f, interpretation_fixture as b};
    use hawk_scope::core::import::ImportDestination;
    let (dir, lib, robot) = common::setup();
    let a = dir.path().join("alignment-cli-reference.wpilog");
    f::anchors(&a, 0, 0, true);
    let reference = b::import(
        &lib,
        &a,
        &robot,
        ImportDestination::CreateSession {
            label: "Clock".into(),
        },
    );
    let session = lib.discover("sessions", None, &b::control()).unwrap().rows[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let a = dir.path().join("alignment-cli-target.wpilog");
    f::anchors(&a, 100, 0, true);
    let target = b::import(
        &lib,
        &a,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["--timeout-seconds", "30"])
            .args(args)
            .output()
            .unwrap();
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    for case in f::adapter_cases(&lib, dir.path(), &robot, &session, &reference, &target) {
        let result = run(&["query", "--sql", &case.sql]);
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(
            result["data"]["rows"],
            serde_json::json!(case.rows),
            "{}",
            case.status
        );
    }
    let discovery = run(&["catalog", "alignments", "--robot", &robot]);
    assert_eq!(discovery["ok"], true, "{discovery}");
    let revision = discovery["data"]["snapshot_id"].as_str().unwrap();
    let sql = format!(
        "SELECT _hs_session_time_us,_hs_offset_us,_hs_alignment_method,_hs_residual_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{target}' ORDER BY _hs_source_sequence"
    );
    let before = run(&["query", "--sql", &sql]);
    assert_eq!(
        before["data"]["rows"][0],
        serde_json::json!(["10", "-100", "clock_anchor", "0"])
    );
    assert_eq!(
        run(&[
            "alignment",
            "--session",
            &session,
            "--reference",
            &target,
            "--expected-revision",
            revision
        ])["ok"],
        true
    );
    assert_eq!(
        run(&[
            "alignment",
            "--session",
            &session,
            "--expected-revision",
            revision
        ])["error"]["code"],
        "stale_revision"
    );
    assert_eq!(
        run(&["query", "--sql", &sql])["data"]["rows"][0],
        serde_json::json!(["110", "0", "source_reference", null])
    );
}

#[test]
fn cli_candidate_preview_apply_and_exact_rows() {
    use common::{alignment_fixture as f, interpretation_fixture as b};
    let (dir, lib, robot) = common::setup();
    let reports = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["--timeout-seconds", "30"])
            .args(args)
            .output()
            .unwrap();
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    for (index, request) in f::candidate_requests(&lib, dir.path(), &robot)
        .into_iter()
        .enumerate()
    {
        let input = reports.path().join(format!("request-{index}.json"));
        let output = reports.path().join(format!("review-{index}.html"));
        std::fs::write(&input, serde_json::to_vec(&request).unwrap()).unwrap();
        let preview = run(&[
            "alignment-preview",
            "--request",
            input.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
        ]);
        assert_eq!(preview["ok"], true, "{preview}");
        let digest = preview["data"]["digest"].as_str().unwrap();
        assert_eq!(
            run(&[
                "alignment-apply",
                "--artifact",
                output.to_str().unwrap(),
                "--digest",
                digest
            ])["ok"],
            true
        );
        let method = ["manual_offset", "manual_event", "correlation"][index];
        let sql = format!(
            "SELECT _hs_session_time_us,_hs_alignment_method,_hs_uncertainty_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{}' ORDER BY _hs_source_sequence",
            request.source
        );
        let expected = serde_json::json!([
            ["10", method, null],
            ["20", method, null],
            ["30", method, null],
            ["40", method, null],
            ["50", method, null],
            ["60", method, null]
        ]);
        assert_eq!(run(&["query", "--sql", &sql])["data"]["rows"], expected);
        assert_eq!(
            run(&[
                "alignment-apply",
                "--artifact",
                output.to_str().unwrap(),
                "--digest",
                digest
            ])["error"]["code"],
            "stale_candidate"
        );
        assert!(lib.snapshot(&b::control()).is_ok());
    }
}
#[path = "../src/cli.rs"]
#[allow(dead_code)]
mod cli_dispatch;

#[test]
fn dispatched_cli_query_retains_starting_interpretation_and_cancel_identity() {
    use common::{interpretation_fixture::control, query_consistency_fixture::Fixture};
    use std::{sync::mpsc, thread, time::Duration};
    let (dir, lib, robot) = common::setup();
    let mut fixture = Fixture::new(&lib, dir.path(), &robot);
    let args = || {
        vec![
            "hawk-scope".into(),
            "--library".into(),
            dir.path().to_string_lossy().into_owned(),
            "query".into(),
            "--sql".into(),
            fixture.sql(),
        ]
    };
    let arguments = args();
    let (pinned, ready) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let worker = thread::spawn(move || {
        cli_dispatch::dispatch_for_test(arguments, control(), move |library, sql, limits, c| {
            let snapshot = library.snapshot(c)?;
            pinned.send(snapshot.snapshot_id.clone()).unwrap();
            loop {
                c.check()?;
                match resume.recv_timeout(Duration::from_millis(10)) {
                    Ok(()) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(error) => panic!("{error}"),
                }
            }
            snapshot.execute(sql, limits, c)
        })
    });
    let snapshot = ready.recv_timeout(Duration::from_secs(30)).unwrap();
    fixture.publish(&lib);
    release.send(()).unwrap();
    let (old, code) = worker.join().unwrap();
    assert_eq!(code, 0);
    assert_eq!(old["api_version"], 1);
    assert_eq!(old["ok"], true);
    assert_eq!(old["data"]["snapshot_id"], snapshot);
    assert_eq!(
        old["data"]["rows"],
        serde_json::json!(fixture.expected(false))
    );
    // Subsequent query uses the actual executable, with a process deadline too.
    let started = std::time::Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["--timeout-seconds", "30", "query", "--sql", &fixture.sql()])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("CLI query exceeded 30 seconds");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let new: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        new["data"]["rows"],
        serde_json::json!(fixture.expected(true))
    );
    assert_ne!(old["data"]["snapshot_id"], new["data"]["snapshot_id"]);
    assert_ne!(old["data"]["run_id"], new["data"]["run_id"]);
    let arguments = vec![
        "hawk-scope".into(),
        "--library".into(),
        dir.path().to_string_lossy().into_owned(),
        "query".into(),
        "--sql".into(),
        fixture.sql(),
    ];
    let cancelled = control();
    let worker_control = cancelled.clone();
    let (pinned, ready) = mpsc::channel();
    let (done, result) = mpsc::channel();
    let worker = thread::spawn(move || {
        done.send(cli_dispatch::dispatch_for_test(
            arguments,
            worker_control,
            move |library, _, _, c| {
                let _snapshot = library.snapshot(c)?;
                pinned.send(()).unwrap();
                loop {
                    c.check()?;
                    thread::sleep(Duration::from_millis(10));
                }
            },
        ))
        .unwrap();
    });
    ready.recv_timeout(Duration::from_secs(30)).unwrap();
    cancelled.cancel();
    let (error, code) = result.recv_timeout(Duration::from_secs(2)).unwrap();
    worker.join().unwrap();
    assert_eq!(code, 130);
    assert_eq!(error["api_version"], 1);
    assert_eq!(error["ok"], false);
    assert_eq!(error["error"]["code"], "cancelled");
    let _exclusive =
        hawk_scope::core::locking::Lock::acquire(dir.path(), "lifecycle.lock", true, &control())
            .unwrap();
}

#[test]
fn knowledge_cli_contract() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(args)
            .output()
            .unwrap();
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    assert_eq!(
        run(&["robot", "create", "--name", "Knowledge", "--season", "2026"])["ok"],
        true
    );
    let request = serde_json::json!({"operation_id":"cli-op","note":{"title":"Definition","claim":"All fixture speed labels mean wheel speed","limits":"Fixture only","scope":{"kind":"global"},"applicability_basis":"Explicit universal fixture definition","status":"inferred","confirmation":null,"evidence":[{"kind":"user_statement","excerpt":"All fixture speed labels mean wheel speed","attribution":"User","captured_at":"2026-11-15","limits":"Fixture only","reference":null,"telemetry":null}]}});
    let path = dir.path().join("request.json");
    std::fs::write(&path, serde_json::to_vec(&request).unwrap()).unwrap();
    let path = path.to_str().unwrap();
    let saved = run(&["knowledge", "create", "--request", path]);
    assert_eq!(saved["ok"], true, "{saved}");
    let id = saved["data"]["id"].as_str().unwrap();
    assert_eq!(
        run(&["knowledge", "create", "--request", path])["data"],
        saved["data"]
    );
    assert_eq!(
        run(&["knowledge", "update", "--request", path])["error"]["code"],
        "invalid_arguments"
    );
    assert_eq!(
        run(&["knowledge", "search"])["error"]["code"],
        "invalid_arguments"
    );
    assert_eq!(
        run(&[
            "knowledge",
            "search",
            "--season",
            "2026",
            "--text",
            "absent"
        ])["data"]["records"],
        serde_json::json!([])
    );
    assert_eq!(
        run(&["knowledge", "get", "--id", "absent"])["error"]["code"],
        "missing_entity"
    );
    assert_eq!(
        run(&["knowledge", "get", "--id", id])["data"],
        saved["data"]
    );
    let mut update = request.clone();
    update["id"] = id.into();
    update["expected_revision"] = 1.into();
    update["operation_id"] = "cli-update".into();
    update["note"]["claim"] = "Refined".into();
    std::fs::write(path, serde_json::to_vec(&update).unwrap()).unwrap();
    assert_eq!(
        run(&["knowledge", "update", "--request", path])["data"]["revision"],
        2
    );
    update["operation_id"] = "cli-stale".into();
    update["note"]["claim"] = "Recover me".into();
    std::fs::write(path, serde_json::to_vec(&update).unwrap()).unwrap();
    let stale = run(&["knowledge", "update", "--request", path]);
    assert_eq!(stale["error"]["details"]["current_revision"], 2);
    assert_eq!(
        run(&["knowledge", "operation", "--operation-id", "cli-stale"])["data"]["request"],
        update
    );
}

#[test]
fn history_cli_literal_ledger_export_and_explicit_linked_rerun() {
    use serde_json::Value;
    let dir = tempfile::tempdir().unwrap();
    let library = hawk_scope::core::Library::open(dir.path()).unwrap();
    library.initialize(&Default::default()).unwrap();
    let run = |args: &[&str]| -> (i32, Value) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(args)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while child.try_wait().unwrap().is_none() {
            if std::time::Instant::now() > deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("History CLI deadline");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        (
            output.status.code().unwrap(),
            serde_json::from_slice(&output.stdout).unwrap(),
        )
    };
    assert_eq!(run(&["history", "search"]).1["data"]["has_history"], false);
    let exact = "SELECT 'literal_%' AS label, 9007199254740993::BIGINT AS exact";
    let success = run(&["query", "--sql", exact, "--name", "First literal_%"]);
    assert_eq!(success.0, 0);
    let original = success.1["data"]["run_id"].as_str().unwrap();
    let rejected = run(&["query", "--sql", "DELETE FROM catalog.robots"]);
    assert_eq!(rejected.0, 1);
    let timeout = run(&["--timeout-seconds", "0", "query", "--sql", "SELECT 99"]);
    assert_eq!(timeout.0, 1);
    assert_eq!(timeout.1["error"]["code"], "timeout");
    let unreadable = dir.path().join("missing.sql");
    assert_ne!(run(&["query", "--file", unreadable.to_str().unwrap()]).0, 0);
    let page = run(&["history", "search", "--limit", "2"]).1;
    assert_eq!(page["data"]["records"].as_array().unwrap().len(), 2);
    assert_eq!(page["data"]["more"], true);
    let next = page["data"]["next"].as_str().unwrap();
    let older = run(&["history", "search", "--limit", "2", "--before", next]).1;
    assert_eq!(older["data"]["records"].as_array().unwrap().len(), 1);
    let mut records = page["data"]["records"].as_array().unwrap().clone();
    records.extend(older["data"]["records"].as_array().unwrap().clone());
    for (sql, outcome, snapshot) in [
        (exact, "success", true),
        ("DELETE FROM catalog.robots", "failure", false),
        ("SELECT 99", "timeout", false),
    ] {
        let r = records.iter().find(|r| r["sql"] == sql).unwrap();
        assert_eq!(r["outcome"], outcome);
        assert_eq!(!r["snapshot_id"].is_null(), snapshot);
    }
    assert_eq!(
        run(&["history", "search", "--text", "LITERAL_%"]).1["data"]["records"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        run(&["history", "search", "--text", "no matches"]).1["data"]["has_history"],
        true
    );
    let export = dir.path().join("export.sql");
    assert_eq!(
        run(&[
            "history",
            "export-sql",
            "--id",
            original,
            "--output",
            export.to_str().unwrap()
        ])
        .0,
        0
    );
    assert_eq!(std::fs::read_to_string(export).unwrap(), exact);
    let rerun = run(&["history", "rerun", "--id", original]);
    assert_eq!(rerun.0, 0);
    let new = rerun.1["data"]["run_id"].as_str().unwrap();
    assert_ne!(new, original);
    assert_eq!(
        run(&["history", "get", "--id", new]).1["data"]["source_history_id"],
        original
    );
    let operation = rerun.1["history_save"]["operation_id"].as_str().unwrap();
    assert_eq!(run(&["history", "retry", "--operation-id", operation]).0, 0);
    assert_eq!(
        run(&["history", "search"]).1["data"]["records"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        run(&["history", "get", "--id", "00000000000000000000000000000000"]).1["error"]["code"],
        "missing_entity"
    );
}

#[test]
fn history_cli_live_process_is_not_interrupted_and_killed_owner_recovers_unknown() {
    use hawk_scope::core::{Control, Library, history::Search};
    use std::{
        process::Stdio,
        time::{Duration, Instant},
    };
    struct Child(std::process::Child);
    impl Drop for Child {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    library.initialize(&Control::default()).unwrap();
    let sql = "SELECT sum(i * 0.123456789) FROM range(1000000000000) t(i)";
    let mut child = Child(
        Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["--timeout-seconds", "120", "query", "--sql", sql])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    let record = loop {
        assert!(
            Instant::now() < deadline,
            "Child never reached running history"
        );
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "Child exited before recovery check"
        );
        let page = library
            .history_search(
                &Search {
                    outcome: Some("running".into()),
                    limit: 10,
                    ..Default::default()
                },
                &Control::default(),
            )
            .unwrap();
        if let Some(record) = page.records.into_iter().next() {
            break record;
        }
        std::thread::sleep(Duration::from_millis(30));
    };
    assert_eq!(library.history_recover(&Control::default()).unwrap(), 0);
    assert_eq!(
        library
            .history_get(&record.id, &Control::default())
            .unwrap()
            .outcome,
        "running"
    );
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    assert_eq!(library.history_recover(&Control::default()).unwrap(), 1);
    let recovered = library
        .history_get(&record.id, &Control::default())
        .unwrap();
    assert_eq!(recovered.sql, sql);
    assert_eq!(recovered.outcome, "interrupted");
    assert_eq!(recovered.snapshot_id, record.snapshot_id);
    assert!(recovered.ended_ms.is_none());
    assert_eq!(recovered.error.unwrap().code, "outcome_unknown");
}

#[test]
fn history_cli_cancelled_submission_keeps_exit_and_inspectable_identity() {
    use hawk_scope::core::{
        Control, Library,
        history::{Search, Submission},
    };
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    library.initialize(&Control::default()).unwrap();
    let c = Control::default();
    c.cancel();
    let (envelope, code) = cli_dispatch::dispatch_for_test(
        vec![
            "hawk-scope".into(),
            "--library".into(),
            dir.path().to_string_lossy().into_owned(),
            "query".into(),
            "--sql".into(),
            "SELECT 'cancelled before snapshot'".into(),
        ],
        c,
        |library, sql, limits, c| {
            library.submit_query(Submission::new(sql.into(), "cli", limits), c)
        },
    );
    assert_eq!(code, 130);
    assert_eq!(envelope["error"]["code"], "cancelled");
    let id = envelope["error"]["details"]["run_id"].as_str().unwrap();
    let record = library.history_get(id, &Control::default()).unwrap();
    assert_eq!(record.outcome, "cancelled");
    assert!(record.snapshot_id.is_none());
    assert_eq!(record.sql, "SELECT 'cancelled before snapshot'");
    assert_eq!(
        library
            .history_search(
                &Search {
                    limit: 20,
                    ..Default::default()
                },
                &Control::default()
            )
            .unwrap()
            .records
            .len(),
        1
    );
}

#[test]
fn history_cli_failed_start_retains_sql_and_retry_does_not_run() {
    use hawk_scope::core::{Control, Library, history::Search, locking::Lock};
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let c = Control::default();
    library.initialize(&c).unwrap();
    let writer = Lock::acquire(dir.path(), "writer.lock", true, &c).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["query", "--sql", "SELECT 'not executed'"])
        .output()
        .unwrap();
    drop(writer);
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(!output.status.success());
    assert_eq!(envelope["error"]["code"], "history_not_run");
    assert_eq!(envelope["error"]["details"]["sql"], "SELECT 'not executed'");
    assert!(
        library
            .history_search(
                &Search {
                    limit: 20,
                    ..Default::default()
                },
                &c
            )
            .unwrap()
            .records
            .is_empty()
    );
    let operation = envelope["error"]["details"]["history_save"]["operation_id"]
        .as_str()
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["history", "retry", "--operation-id", operation])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let page = library
        .history_search(
            &Search {
                limit: 20,
                ..Default::default()
            },
            &c,
        )
        .unwrap();
    assert_eq!(page.records.len(), 1);
    assert_eq!(page.records[0].outcome, "not_run");
    assert!(page.records[0].snapshot_id.is_none());
}

#[test]
fn cli_readable_discovery_executes_emitted_sql_and_retains_aliases() {
    use common::interpretation_fixture as fixture;
    use hawk_scope::core::{Library, import::ImportDestination};
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path().join("library")).unwrap();
    let robot = library
        .create_robot("Tracer", 2026, None, &fixture::control())
        .unwrap();
    let path = directory.path().join("trace.wpilog");
    fixture::session_a(&path);
    fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Exact session".into(),
        },
    );
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(&library.root)
            .args(["--timeout-seconds", "30"])
            .args(args)
            .output()
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&output.stderr)));
        assert!(output.status.success(), "{json}");
        json
    };
    let discovery = run(&["names", "discover", "--robot", &robot]);
    for binding in discovery["data"]["analytical"].as_array().unwrap() {
        for key in ["session_example", "comparison_example", "rename_example"] {
            let sql = binding[key].as_str().unwrap();
            for forbidden in [
                &robot,
                "SELECT *",
                "_hs_",
                "raw.robot_",
                "analytical.robot_",
            ] {
                assert!(!sql.contains(forbidden), "{sql}");
            }
            let result = run(&["query", "--sql", sql]);
            assert!(!result["data"]["rows"].as_array().unwrap().is_empty());
        }
    }
    let fields = discovery["data"]["fields"].as_array().unwrap();
    let field = fields.iter().find(|f| f["original_path"] == "x").unwrap();
    let sql = field["raw_example"].as_str().unwrap();
    assert!(sql.contains("observations.\"Tracer\""));
    assert!(sql.contains("session_key='Exact session'"));
    assert!(sql.contains("source_key='trace'"));
    for forbidden in [&robot, "SELECT *", "_hs_", "raw.robot_"] {
        assert!(!sql.contains(forbidden));
    }
    let result = run(&["query", "--sql", sql]);
    assert_eq!(
        result["data"]["rows"],
        serde_json::json!([["10", "9007199254740993"], ["10", "42"], ["3", "5"]])
    );
    let full = run(&[
        "query",
        "--sql",
        field["full_history_example"].as_str().unwrap(),
    ]);
    assert_eq!(full["data"]["rows"].as_array().unwrap().len(), 6);
    run(&[
        "names",
        "edit",
        "robot",
        "--id",
        &robot,
        "--expected-revision",
        "1",
        "--name",
        "select ' robot",
    ]);
    run(&[
        "names",
        "edit",
        "field",
        "--id",
        field["entity_id"].as_str().unwrap(),
        "--expected-revision",
        "1",
        "--name",
        "x \" raw",
    ]);
    let after = run(&["names", "discover", "--robot", &robot]);
    let renamed = after["data"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["entity_id"] == field["entity_id"])
        .unwrap();
    assert_eq!(
        run(&["query", "--sql", renamed["raw_example"].as_str().unwrap()])["data"]["rows"],
        result["data"]["rows"]
    );
    assert_eq!(
        run(&["query", "--sql", sql])["data"]["rows"],
        result["data"]["rows"]
    );
}

#[test]
fn cli_readable_competing_writers_allocate_unique_names() {
    use std::process::Stdio;
    let (_dir, library, _) = common::setup();
    let children = (0..2)
        .map(|_| {
            Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
                .arg("--library")
                .arg(&library.root)
                .args([
                    "--timeout-seconds",
                    "30",
                    "robot",
                    "create",
                    "--name",
                    "Competing",
                    "--season",
                    "2026",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect::<Vec<_>>();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let names = library
        .readable_names(None, &common::interpretation_fixture::control())
        .unwrap();
    let keys = names
        .robots
        .iter()
        .filter(|r| r.label == "Competing")
        .map(|r| r.key.as_str())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(
        keys,
        std::collections::HashSet::from(["Competing", "Competing_2026"])
    );
}

#[test]
fn cli_help_omits_removed_preparation_and_upgrade_commands() {
    let help = std::process::Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(!String::from_utf8_lossy(&help.stdout).contains("upgrade"));
    let help = std::process::Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .args(["names", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(!String::from_utf8_lossy(&help.stdout).contains("prepare"));
}

#[test]
fn readable_consumer_cli_examples_history_and_native_recipe() {
    use common::{interpretation_fixture as base, readable_consumer_fixture as fixture};
    use hawk_scope::core::{Library, names::Discovery};
    use serde_json::{Value, json};
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let names = fixture::setup(&library, dir.path());
    let run = |args: &[&str]| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(&library.root)
            .args(args)
            .output()
            .unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(output.status.success(), "{args:?}: {value}");
        value
    };
    let discovered = run(&["names", "discover", "--robot", &names.robots[0].entity_id]);
    let discovered: Discovery = serde_json::from_value(discovered["data"].clone()).unwrap();
    fixture::inspect(&discovered);
    assert_eq!(fixture::examples(&names), fixture::examples(&discovered));
    let mut executions = Vec::new();
    for (sql, expected) in fixture::examples(&discovered)
        .iter()
        .zip(fixture::expected())
    {
        let result = run(&["query", "--sql", sql]);
        assert_eq!(result["data"]["rows"], expected, "{sql}");
        executions.push((
            sql.clone(),
            result["data"]["run_id"].as_str().unwrap().to_owned(),
        ));
    }
    let raw = names
        .fields
        .iter()
        .find(|f| f.preferred == "old speed")
        .unwrap();
    let old = format!(
        "SELECT _hs_source_time_us, f_{} FROM raw.robot_{} WHERE _hs_source_id='{}' ORDER BY _hs_source_sequence",
        raw.entity_id,
        names.robots[0].entity_id,
        raw.source_id.as_ref().unwrap()
    );
    let result = run(&["query", "--sql", &old]);
    assert_eq!(result["data"]["rows"], json!([["10", "10"], ["20", null]]));
    executions.push((old, result["data"]["run_id"].as_str().unwrap().to_owned()));
    // A current input change cannot rewrite old SQL or silently rerun it.
    library
        .update_practice(
            &names.robots[0].entity_id,
            &names.sessions[0].entity_id,
            "Renamed label",
            &[],
            &base::control(),
        )
        .unwrap();
    for (index, (sql, id)) in executions.iter().enumerate() {
        let before = run(&["history", "get", "--id", id]);
        assert_eq!(before["data"]["sql"], *sql);
        let export = dir.path().join(format!("query-{index}.sql"));
        run(&[
            "history",
            "export-sql",
            "--id",
            id,
            "--output",
            export.to_str().unwrap(),
        ]);
        assert_eq!(std::fs::read_to_string(&export).unwrap(), *sql);
        let rerun = run(&["history", "rerun", "--id", id]);
        let new_id = rerun["data"]["run_id"].as_str().unwrap();
        assert_ne!(new_id, id);
        assert_eq!(
            run(&["history", "get", "--id", new_id])["data"]["source_history_id"],
            *id
        );
        assert_eq!(run(&["history", "get", "--id", id]), before);
        assert_ne!(rerun["data"]["snapshot_id"], before["data"]["snapshot_id"]);
    }
    // A new ordinary process executes the packaged companion; no Hawk Scope process/connection is held.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let native_script = dir.path().join("packaged-read-native.py");
    std::fs::copy(
        root.join("skills/hawk-scope/scripts/read_native.py"),
        &native_script,
    )
    .unwrap();
    for (index, (sql, expected)) in fixture::examples(&names)
        .iter()
        .zip(fixture::expected())
        .enumerate()
    {
        let path = dir.path().join(format!("native-{index}.sql"));
        std::fs::write(&path, sql).unwrap();
        let output = Command::new("python")
            .arg(&native_script)
            .arg("--library")
            .arg(&library.root)
            .arg("--runtime")
            .arg(root.join("runtime/windows_amd64"))
            .arg("--file")
            .arg(path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let native: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(native["result"]["rows"], expected);
        let identities = native["discovery"]["identities"]["rows"]
            .as_array()
            .unwrap();
        let expected_identities = names
            .robots
            .iter()
            .chain(&names.sessions)
            .chain(&names.sources)
            .chain(&names.fields)
            .flat_map(|binding| {
                binding.aliases.iter().map(|alias| {
                    json!([
                        binding.kind,
                        binding.scope,
                        binding.entity_id,
                        binding.key,
                        binding.preferred,
                        alias
                    ])
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(identities.len(), expected_identities.len());
        for identity in expected_identities {
            assert!(identities.contains(&identity), "{identity}");
        }
        let table = &native["discovery"]["columns"];
        let index = |name: &str| {
            table["columns"]
                .as_array()
                .unwrap()
                .iter()
                .position(|c| c["name"] == name)
                .unwrap()
        };
        let column_name = index("column_name");
        let field_id = index("field_id");
        let source_id = index("source_id");
        let signal_id = index("signal_id");
        let columns = table["rows"].as_array().unwrap();
        for field in &names.fields {
            assert!(
                columns.iter().any(|row| row[column_name] == field.preferred
                    && row[field_id] == field.entity_id
                    && row[source_id] == *field.source_id.as_ref().unwrap()
                    && row[signal_id] == *field.recorded_signal_id.as_ref().unwrap()),
                "{}",
                field.preferred
            );
        }
    }
}
