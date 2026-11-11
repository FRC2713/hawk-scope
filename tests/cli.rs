use hawk_scope::data::{self, Cancellation};
use std::process::Command;
fn cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn catalog_matches_shared_service_over_pipe() {
    let output = cli(&["catalog"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected = data::query(data::CATALOG_SQL, Cancellation::default()).unwrap();
    assert_eq!(result["rows"], serde_json::to_value(expected.rows).unwrap());
    assert_eq!(result["synthetic"], true);
}
#[test]
fn errors_empty_results_and_help() {
    assert_eq!(cli(&["no-such-command"]).status.code(), Some(2));
    let error = cli(&["query", "not SQL"]);
    assert_eq!(error.status.code(), Some(1));
    assert!(error.stdout.is_empty());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&error.stderr).unwrap()["kind"],
        "sql"
    );
    let empty = cli(&["query", "SELECT * FROM telemetry WHERE 0"]);
    assert!(empty.status.success());
    let result: serde_json::Value = serde_json::from_slice(&empty.stdout).unwrap();
    assert_eq!(result["rows"].as_array().unwrap().len(), 0);
    assert!(cli(&["--help"]).status.success());
}
