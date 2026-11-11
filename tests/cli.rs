mod common;
use std::process::Command;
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
    let runtime = run(&["runtime"]);
    assert!(runtime.status.success());
    let value: serde_json::Value = serde_json::from_slice(&runtime.stdout).unwrap();
    assert_eq!(value["data"]["sqlite_version"], "3.54.1");
    assert_eq!(value["data"]["journal_mode"], "wal");
}
