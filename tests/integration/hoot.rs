use hawk_scope::core::{
    Control, Library,
    import::{
        ImportDestination, ImportFileOutcome, ImportOptions, ImportPhase, ImportSelection,
        run_files,
    },
    query::Limits,
};
use hoot_polars::{DecodeOptions, HootReader, SignalValue, TailPolicy};
use serde_json::{Value, json};
use std::path::Path;

fn expected(value: SignalValue) -> Value {
    use base64::Engine;
    match value {
        SignalValue::Raw(v) => json!(base64::engine::general_purpose::STANDARD.encode(v)),
        SignalValue::Boolean(v) => json!(v),
        SignalValue::Int64(v) => json!(v.to_string()),
        SignalValue::Float32(v) => json!(v as f64),
        SignalValue::Float64(v) => json!(v),
        SignalValue::String(v) => json!(v),
        SignalValue::BooleanArray(v) => json!(v),
        SignalValue::Int64Array(v) => {
            json!(v.into_iter().map(|n| n.to_string()).collect::<Vec<_>>())
        }
        SignalValue::Float32Array(v) => json!(v.into_iter().map(f64::from).collect::<Vec<_>>()),
        SignalValue::Float64Array(v) => json!(v),
        SignalValue::StringArray(v) => json!(v),
    }
}
fn verify_observations(input: &Path) {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path()).unwrap();
    let c = Control::default();
    let robot = library.create_robot("Hoot", 2026, None, &c).unwrap();
    let selection = ImportSelection {
        destination: ImportDestination::CreateSession {
            label: "Explicit".into(),
        },
        run_directory: None,
    };
    let batch = library
        .import_selection_with_progress(
            &[input.to_owned()],
            &robot,
            ImportOptions::default(),
            &selection,
            &c,
            |_, _| Ok(()),
        )
        .unwrap();
    assert!(batch.complete, "{batch:?}");
    let source = match &batch.files[0].outcome {
        ImportFileOutcome::Completed { data } => &data.source_id,
        _ => panic!(),
    };
    let bytes = std::fs::read(input).unwrap();
    assert_eq!(
        bytes,
        std::fs::read(directory.path().join(format!("originals/{source}.hoot"))).unwrap()
    );
    let reader = HootReader::with_options(
        &bytes,
        DecodeOptions {
            tail_policy: TailPolicy::Lenient,
            ..Default::default()
        },
    )
    .unwrap();
    let report = reader.infer_schema().unwrap();
    let updates = reader
        .updates(&report.schema)
        .collect::<hoot_polars::Result<Vec<_>>>()
        .unwrap();
    let reopened = Library::open(directory.path()).unwrap();
    let fields = reopened
        .query(
            "SELECT entry_id,declared_type,column_name FROM catalog.fields ORDER BY entry_id",
            Limits::default(),
            &c,
        )
        .unwrap();
    for field in &fields.rows {
        let raw_id: u32 = field[0].as_str().unwrap().parse().unwrap();
        let signal = report.schema.get(raw_id).unwrap();
        assert_eq!(field[1], signal.original_type);
        let column = field[2].as_str().unwrap();
        let projected = reopened.query(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{column} FROM lake.raw.robot_{robot} WHERE {column} IS NOT NULL ORDER BY _hs_source_sequence"), Limits { rows: 20000, ..Limits::default() }, &c).unwrap();
        let expected: Vec<_> = updates
            .iter()
            .enumerate()
            .filter(|(_, u)| u.raw_id == raw_id)
            .map(|(sequence, u)| {
                vec![
                    json!(sequence.to_string()),
                    json!(u.timestamp_us.to_string()),
                    expected(u.value.clone()),
                ]
            })
            .collect();
        assert_eq!(projected.rows, expected, "{}", signal.name);
        assert!(projected.complete);
    }
    let diagnostics = reopened
        .query(
            "SELECT header_json,diagnostics_json FROM catalog.source_provenance",
            Limits::default(),
            &c,
        )
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(diagnostics.rows[0][0].as_str().unwrap()).unwrap(),
        serde_json::to_value(reader.header()).unwrap()
    );
    assert_eq!(
        serde_json::from_str::<Value>(diagnostics.rows[0][1].as_str().unwrap()).unwrap(),
        serde_json::to_value(&report).unwrap()
    );
}
#[test]
fn typed_collisions_and_projection_cross_flush_boundary() {
    verify_observations(Path::new("tests/fixtures/typed-collisions.hoot"));
}
#[test]
#[ignore = "requires small private Q48 rio 00-19-51 fixture via HAWK_SCOPE_SMALL_HOOT"]
fn small_real_hoot_matches_raw_reader() {
    let input = std::env::var_os("HAWK_SCOPE_SMALL_HOOT").expect("HAWK_SCOPE_SMALL_HOOT");
    assert_eq!(std::fs::metadata(&input).unwrap().len(), 81920);
    verify_observations(Path::new(&input));
}
#[test]
fn explicit_runs_replays_destinations_duplicates_and_cancellation() {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path().join("library")).unwrap();
    let c = Control::default();
    let robot = library.create_robot("A", 2026, None, &c).unwrap();
    let other = library.create_robot("B", 2026, None, &c).unwrap();
    let run = directory.path().join("run-a");
    std::fs::create_dir(&run).unwrap();
    let bytes = include_bytes!("../fixtures/synthetic-two-double.hoot");
    std::fs::write(run.join("rio.hoot"), bytes).unwrap();
    let mut bus = bytes.to_vec();
    bus[..64].fill(0);
    bus[..8].copy_from_slice(b"canivore");
    std::fs::write(run.join("canivore.hoot"), bus).unwrap();
    let files = run_files(&run).unwrap();
    assert_eq!(
        library.import(&files[0], &robot, &c).unwrap_err().code,
        "destination_required"
    );
    let mut selection = ImportSelection {
        destination: ImportDestination::CreateSession {
            label: "Match".into(),
        },
        run_directory: Some(run.clone()),
    };
    let import = |robot: &str, selection: &ImportSelection, options| {
        library
            .import_selection_with_progress(&files, robot, options, selection, &c, |_, _| Ok(()))
            .unwrap()
    };
    assert!(import(&robot, &selection, ImportOptions::default()).complete);
    let sessions = library.discover("sessions", Some(&robot), &c).unwrap();
    let session = sessions.rows[0][0].as_str().unwrap().to_owned();
    let query = |sql: &str| library.query(sql, Limits::default(), &c).unwrap();
    assert_eq!(
        query("SELECT count(*) FROM catalog.recordings").rows[0][0],
        "1"
    );
    assert_eq!(
        query("SELECT count(DISTINCT bus) FROM catalog.source_provenance").rows[0][0],
        "2"
    );
    let independent = query(
        "SELECT path,count(DISTINCT signal_id),count(DISTINCT bus) FROM catalog.recorded_signals GROUP BY path ORDER BY path",
    );
    assert!(!independent.rows.is_empty());
    assert!(independent.rows.iter().all(|r| r[1] == "2" && r[2] == "2"));
    assert!(import(&robot, &selection, ImportOptions::default()).complete);
    assert_eq!(
        query("SELECT count(*) FROM catalog.recordings").rows[0][0],
        "1"
    );
    let failed = import(&other, &selection, ImportOptions::default());
    assert!(!failed.complete);
    assert!(
        import(
            &other,
            &selection,
            ImportOptions {
                allow_additional_robot: true
            }
        )
        .complete
    );
    selection.destination = ImportDestination::AttachSession {
        session_id: session.clone(),
    };
    assert_eq!(
        library
            .import_selection_with_progress(
                &files,
                &other,
                ImportOptions::default(),
                &selection,
                &c,
                |_, _| Ok(())
            )
            .unwrap_err()
            .code,
        "invalid_destination"
    );
    let replay = directory.path().join("replay");
    std::fs::create_dir(&replay).unwrap();
    let mut changed = bytes.to_vec();
    changed[72] ^= 1;
    std::fs::write(replay.join("rio.hoot"), &changed).unwrap();
    let replay_files = run_files(&replay).unwrap();
    selection.run_directory = Some(replay);
    let stopped = library
        .import_selection_with_progress(
            &replay_files,
            &robot,
            ImportOptions::default(),
            &selection,
            &c,
            |_, phase| {
                if phase == ImportPhase::BeforeCommit {
                    Err(hawk_scope::core::Error::new("cancelled", "test"))
                } else {
                    Ok(())
                }
            },
        )
        .unwrap();
    assert!(!stopped.complete);
    assert_eq!(
        query("SELECT count(*) FROM catalog.recordings").rows[0][0],
        "2"
    );
    assert!(
        library
            .import_selection_with_progress(
                &replay_files,
                &robot,
                ImportOptions::default(),
                &selection,
                &c,
                |_, _| Ok(())
            )
            .unwrap()
            .complete
    );
    assert_eq!(
        query(&format!(
            "SELECT count(*) FROM catalog.recordings WHERE session_id='{session}'"
        ))
        .rows[0][0],
        "2"
    );
    let times = query(&format!(
        "SELECT DISTINCT _hs_source_time_us FROM lake.raw.robot_{robot} ORDER BY 1"
    ));
    assert_eq!(
        times.rows,
        vec![vec![json!("937511")], vec![json!("968018")]]
    );
    // Failed sources retain prior successes and never create an empty recording.
    let invalid = directory.path().join("invalid.hoot");
    std::fs::write(&invalid, b"invalid").unwrap();
    selection.run_directory = None;
    let partial = library
        .import_selection_with_progress(
            &[files[0].clone(), invalid],
            &robot,
            ImportOptions::default(),
            &selection,
            &c,
            |_, _| Ok(()),
        )
        .unwrap();
    assert!(!partial.complete);
    assert_eq!(
        query("SELECT count(*) FROM catalog.recordings").rows[0][0],
        "3"
    );
}
#[test]
fn partial_run_retry_recovers_assignment_before_repaired_first_file() {
    for attach in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let library = Library::open(directory.path().join("library")).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Retry", 2026, None, &c).unwrap();
        let run = directory.path().join("run");
        std::fs::create_dir(&run).unwrap();
        let first = run.join("a-repaired.hoot");
        let anchor = run.join("z-anchor.hoot");
        let bytes = include_bytes!("../fixtures/synthetic-two-double.hoot");
        std::fs::write(&first, b"invalid").unwrap();
        std::fs::write(&anchor, bytes).unwrap();
        let inputs = run_files(&run).unwrap();
        let mut selection = ImportSelection {
            destination: ImportDestination::CreateSession {
                label: "Retry".into(),
            },
            run_directory: Some(run.clone()),
        };
        let first_batch = library
            .import_selection_with_progress(
                &inputs,
                &robot,
                ImportOptions::default(),
                &selection,
                &c,
                |_, _| Ok(()),
            )
            .unwrap();
        assert!(!first_batch.complete);
        assert!(matches!(
            first_batch.files[0].outcome,
            ImportFileOutcome::Failed { .. }
        ));
        let before = library.discover("recordings", None, &c).unwrap();
        assert_eq!(before.rows.len(), 1);
        let recording = before.rows[0][0].clone();
        let session = before.rows[0][1].as_str().unwrap().to_owned();
        if attach {
            selection.destination = ImportDestination::AttachSession {
                session_id: session.clone(),
            };
        }
        let mut repaired = bytes.to_vec();
        repaired[0] = b'X';
        std::fs::write(&first, &repaired).unwrap();
        let retried = library
            .import_selection_with_progress(
                &inputs,
                &robot,
                ImportOptions::default(),
                &selection,
                &c,
                |_, _| Ok(()),
            )
            .unwrap();
        assert!(retried.complete, "{retried:?}");
        let sources = library.discover("sources", Some(&robot), &c).unwrap();
        assert_eq!(sources.rows.len(), 2);
        assert!(sources.rows.iter().all(|row| row[2] == recording));
        assert_eq!(
            library
                .discover("sessions", Some(&robot), &c)
                .unwrap()
                .rows
                .len(),
            1
        );
        assert_eq!(
            library.discover("recordings", None, &c).unwrap().rows,
            before.rows
        );
        // Reusing the directory without a matching content/provenance anchor
        // must not merge a new run into the old recording, even in that session.
        repaired[0] = b'Y';
        std::fs::write(&first, &repaired).unwrap();
        repaired[0] = b'Z';
        std::fs::write(&anchor, &repaired).unwrap();
        selection.destination = ImportDestination::AttachSession {
            session_id: session,
        };
        assert!(
            library
                .import_selection_with_progress(
                    &inputs,
                    &robot,
                    ImportOptions::default(),
                    &selection,
                    &c,
                    |_, _| Ok(())
                )
                .unwrap()
                .complete
        );
        assert_eq!(
            library.discover("recordings", None, &c).unwrap().rows.len(),
            2
        );
    }
}

#[test]
fn loose_create_repaired_first_retry_requires_explicit_attachment() {
    let directory = tempfile::tempdir().unwrap();
    let library = Library::open(directory.path().join("library")).unwrap();
    let c = Control::default();
    let robot = library.create_robot("Loose", 2026, None, &c).unwrap();
    let first = directory.path().join("a-repaired.hoot");
    let anchor = directory.path().join("z-anchor.hoot");
    let mut bytes = include_bytes!("../fixtures/synthetic-two-double.hoot").to_vec();
    std::fs::write(&first, b"invalid").unwrap();
    std::fs::write(&anchor, &bytes).unwrap();
    let inputs = vec![first.clone(), anchor];
    let selection = ImportSelection {
        destination: ImportDestination::CreateSession {
            label: "Loose".into(),
        },
        run_directory: None,
    };
    let partial = library
        .import_selection_with_progress(
            &inputs,
            &robot,
            ImportOptions::default(),
            &selection,
            &c,
            |_, _| Ok(()),
        )
        .unwrap();
    assert!(!partial.complete);
    let sources = library.discover("sources", None, &c).unwrap().rows;
    let sessions = library.discover("sessions", None, &c).unwrap().rows;
    assert_eq!(sources.len(), 1);
    bytes[0] = b'X';
    std::fs::write(&first, bytes).unwrap();
    let error = library
        .import_selection_with_progress(
            &inputs,
            &robot,
            ImportOptions::default(),
            &selection,
            &c,
            |_, _| panic!("choice required before publication"),
        )
        .unwrap_err();
    assert_eq!(error.code, "required_choice");
    assert_eq!(library.discover("sources", None, &c).unwrap().rows, sources);
    assert_eq!(
        library.discover("sessions", None, &c).unwrap().rows,
        sessions
    );
}
