mod common;
use common::{interpretation_fixture as base, readable_consumer_fixture as fixture};
use hawk_scope::core::{Library, query::Limits};
use serde_json::{Value, json};
use std::process::Command;

#[test]
fn readable_consumer_held_discovery_names_mapping_import_and_stale_errors() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let names = fixture::setup(&library, dir.path());
    let robot = &names.robots[0].entity_id;
    let held = library.snapshot(&base::control()).unwrap();
    let before = held.readable_names(Some(robot), &base::control()).unwrap();
    let examples = fixture::examples(&before);
    let signal = before
        .analytical
        .iter()
        .find(|s| s.signal_id.is_some())
        .unwrap();
    let run = |args: &[&str], success: bool| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(&library.root)
            .args(args)
            .output()
            .unwrap();
        let value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(output.status.success(), success, "{args:?}: {value}");
        value
    };
    // Independent writer processes commit naming, mapping and imported membership.
    run(
        &[
            "names",
            "edit",
            "robot",
            "--id",
            robot,
            "--expected-revision",
            "1",
            "--name",
            "renamed robot",
        ],
        true,
    );
    let mut args = vec![
        "robot",
        "signal",
        "--robot",
        robot,
        "edit",
        "--signal",
        signal.signal_id.as_ref().unwrap(),
        "--expected-revision",
        "1",
        "--name",
        "changed_speed",
        "--assert-equivalent",
    ];
    for field in &signal.field_ids {
        args.extend(["--field", field]);
    }
    run(&args, true);
    let path = dir.path().join("extra.wpilog");
    base::write(
        &path,
        &[("extra", "int64")],
        &[(1, 30, 99i64.to_le_bytes().to_vec())],
    );
    run(
        &[
            "import",
            "--robot",
            robot,
            "--new-session",
            "Extra",
            path.to_str().unwrap(),
        ],
        true,
    );
    assert_eq!(
        serde_json::to_value(held.readable_names(Some(robot), &base::control()).unwrap()).unwrap(),
        serde_json::to_value(before).unwrap()
    );
    for (sql, expected) in examples.iter().zip(fixture::expected()) {
        assert_eq!(
            json!(
                held.execute(sql, Limits::default(), &base::control())
                    .unwrap()
                    .rows
            ),
            expected
        );
    }
    let fresh = run(&["names", "discover", "--robot", robot], true);
    assert_eq!(fresh["data"]["robots"][0]["preferred"], "renamed robot");
    assert_eq!(fresh["data"]["sessions"].as_array().unwrap().len(), 3);
    assert!(
        fresh["data"]["analytical"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["column"] == "changed_speed")
    );
    let stale = run(&["query", "--sql", &examples[1]], false);
    assert_eq!(stale["error"]["code"], "invalid_sql");
    assert!(
        stale["error"]["message"]
            .as_str()
            .unwrap()
            .contains("refresh discovery")
    );
    let raw = run(&["query", "--sql", &examples[0]], true);
    assert_eq!(raw["data"]["rows"], fixture::expected()[0]);
}
