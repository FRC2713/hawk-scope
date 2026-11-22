use crate::common;
use hawk_scope::{core::Control, diagnostics};

#[test]
fn unattempted_batch_and_review_inputs_are_logged_once_with_unknown_counts() {
    let _alone = crate::alone();
    use hawk_scope::core::{
        Library,
        import::{
            ImportDestination, ImportOptions, ImportSelection,
            review::{ImportBatchRequest, ImportGroupRequest},
        },
    };
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path()).unwrap();
    let paths: Vec<_> = ["batch.wpilog", "review.wpilog", "selection.wpilog"]
        .into_iter()
        .map(|name| directory.path().join(name))
        .collect();
    let cancelled = Control::default();
    cancelled.cancel();
    let batch = library.import_batch(&paths[..1], "robot", ImportOptions::default(), &cancelled);
    assert!(!batch.complete);
    let review = library.execute_reviewed_batch_with_progress(
        &ImportBatchRequest {
            groups: vec![ImportGroupRequest {
                inputs: vec![paths[1].clone()],
                robot_id: "robot".into(),
                ..Default::default()
            }],
        },
        &cancelled,
        |_, _| Ok(()),
    );
    assert!(!review.complete);
    assert!(
        library
            .import_selection_with_progress(
                &paths[2..],
                "robot",
                ImportOptions::default(),
                &ImportSelection {
                    destination: ImportDestination::CreateSession {
                        label: String::new()
                    },
                    run_directory: None,
                },
                &Control::default(),
                |_, _| Ok(())
            )
            .is_err()
    );
    let snapshot = diagnostics::snapshot();
    let summaries: Vec<serde_json::Value> = snapshot
        .entries
        .iter()
        .filter_map(|line| {
            line.find('{')
                .and_then(|start| serde_json::from_str(&line[start..]).ok())
        })
        .collect();
    for path in paths {
        let entries: Vec<_> = summaries
            .iter()
            .filter(|v| v["event"] == "import_finished" && v["file"] == path.display().to_string())
            .collect();
        assert_eq!(entries.len(), 1, "{}", path.display());
        assert_eq!(entries[0]["outcome"], "not_attempted");
        assert!(entries[0]["observations"].is_null());
        assert!(entries[0]["elapsed_seconds"].is_null());
        assert!(entries[0]["error"]["code"].is_string());
    }
}

#[test]
fn import_summaries_reach_memory_and_disk_on_success_duplicate_and_failure() {
    let _alone = crate::alone();
    let (directory, library, robot) = common::setup();
    let input = directory.path().join("diagnostic.wpilog");
    common::fixture(&input, false);
    let bytes = std::fs::metadata(&input).unwrap().len();
    library.import(&input, &robot, &Control::default()).unwrap();
    library.import(&input, &robot, &Control::default()).unwrap();
    let missing = directory.path().join("missing.wpilog");
    assert!(
        library
            .import(&missing, &robot, &Control::default())
            .is_err()
    );
    let cancelled = Control::default();
    cancelled.cancel();
    assert!(library.import(&input, &robot, &cancelled).is_err());
    let snapshot = diagnostics::snapshot();
    assert!(snapshot.error.is_none(), "{:?}", snapshot.error);
    let disk = std::fs::read_to_string(snapshot.path.unwrap()).unwrap();
    let summaries: Vec<serde_json::Value> = snapshot
        .entries
        .iter()
        .filter_map(|line| line.find('{').map(|start| &line[start..]))
        .filter_map(|json| serde_json::from_str::<serde_json::Value>(json).ok())
        .filter(|v| v["event"] == "import_finished")
        // The log is process-wide, so assert only on this test's files.
        .filter(|v| {
            [&input, &missing]
                .iter()
                .any(|p| v["file"] == p.display().to_string())
        })
        .collect();
    let success = summaries
        .iter()
        .find(|v| v["outcome"] == "imported")
        .unwrap();
    assert_eq!(success["bytes"], bytes);
    assert_eq!(success["observations"], 6);
    assert_eq!(success["fields"], 5);
    assert_eq!(success["written_observations"], 6);
    assert!(success["phase_seconds"]["writing_telemetry"].is_number());
    assert!(
        summaries
            .iter()
            .any(|v| v["outcome"] == "duplicate_skipped")
    );
    assert!(
        summaries
            .iter()
            .any(|v| v["error"]["code"] == "io" && v["bytes"].is_null())
    );
    assert!(
        summaries
            .iter()
            .any(|v| v["outcome"] == "cancelled" && v["fields"].is_null())
    );
    for line in snapshot
        .entries
        .iter()
        .filter(|line| line.contains("import_finished"))
    {
        assert!(disk.contains(line));
    }
}
