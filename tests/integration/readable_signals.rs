use crate::common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, mappings::SignalInput, query::Limits};
use serde_json::{Value, json};

#[test]
fn readable_signals_alignment_and_mapping_commits_preserve_held_snapshots() {
    use common::query_consistency_fixture::Fixture;
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Consistency", 2026, None, &fixture::control())
        .unwrap();
    let mut f = Fixture::new(&library, dir.path(), &robot);
    let sql = &f.sql();
    let eager = library.snapshot(&fixture::control()).unwrap();
    let lazy = library.snapshot(&fixture::control()).unwrap();
    let before = eager
        .execute(sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(before.rows, f.expected(false));
    assert_eq!(before.rows[2][2], Value::Null);
    f.publish(&library);
    for snapshot in [&eager, &lazy] {
        assert_eq!(
            snapshot
                .execute(sql, Limits::default(), &fixture::control())
                .unwrap()
                .rows,
            before.rows
        );
    }
    let after = library
        .query(sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(after.rows, f.expected(true));
    assert_ne!(after.rows, before.rows);
    assert_eq!(after.rows.len(), 6);
    assert_eq!(after.rows[2][2], "10");
    assert!(after.rows[4][2].is_null());
    f.assert_rejected_writes(&library);
}

#[test]
fn readable_signals_reserved_prefixes_quotes_isolation_and_hoot() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Names", 2026, None, &fixture::control())
        .unwrap();
    let path = dir.path().join("names.wpilog");
    fixture::write(
        &path,
        &[("x", "int64[]"), ("y", "int64")],
        &[
            (
                1,
                10,
                [9007199254740993i64.to_le_bytes(), (-2i64).to_le_bytes()].concat(),
            ),
            (2, 10, 7i64.to_le_bytes().to_vec()),
            (2, 10, 7i64.to_le_bytes().to_vec()),
        ],
    );
    fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Same label".into(),
        },
    );
    let initial = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let x = initial.fields.iter().find(|f| f.preferred == "x").unwrap();
    library
        .set_query_name(
            "field",
            &x.entity_id,
            x.revision,
            "SiGnAl:field:\"array\"",
            &fixture::control(),
        )
        .unwrap();
    let y = initial.fields.iter().find(|f| f.preferred == "y").unwrap();
    library
        .create_signal(
            &robot,
            &SignalInput {
                name: "FIELD:signal:quoted \"value\"".into(),
                aliases: vec!["SIGNAL:nested".into()],
                field_ids: vec![y.entity_id.clone()],
            },
            &fixture::control(),
        )
        .unwrap();
    let d = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert!(
        d.analytical
            .iter()
            .any(|b| b.column == "field:SiGnAl:field:\"array\"")
    );
    assert!(
        d.analytical
            .iter()
            .any(|b| b.column == "signal:FIELD:signal:quoted \"value\"")
    );
    let result = library
        .query(
            "SELECT * FROM signals.names ORDER BY source_time_us",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    let columns = result
        .columns
        .iter()
        .map(|c| c.name.to_ascii_lowercase())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(columns.len(), result.columns.len());
    // Three values logged at one time form one epoch.
    assert_eq!(result.rows.len(), 1);
    let array=library.query("SELECT \"field:SiGnAl:field:\"\"array\"\"\",\"signal:FIELD:signal:quoted \"\"value\"\"\" FROM signals.names",Limits::default(),&fixture::control()).unwrap();
    assert_eq!(
        json!(array.rows),
        json!([[["9007199254740993", "-2"], "7"]])
    );
    for b in &d.analytical {
        library
            .query(&b.session_example, Limits::default(), &fixture::control())
            .unwrap();
        library
            .query(
                &b.comparison_example,
                Limits::default(),
                &fixture::control(),
            )
            .unwrap();
    }
    let other = library
        .create_robot("Other", 2026, None, &fixture::control())
        .unwrap();
    let path = dir.path().join("other.wpilog");
    fixture::write(&path, &[("y", "string")], &[(1, 10, b"text".to_vec())]);
    fixture::import(
        &library,
        &path,
        &other,
        ImportDestination::CreateSession {
            label: "Same label".into(),
        },
    );
    let od = library
        .readable_names(Some(&other), &fixture::control())
        .unwrap();
    assert_eq!(
        library
            .query(
                "SELECT y FROM signals.other",
                Limits::default(),
                &fixture::control()
            )
            .unwrap()
            .rows,
        vec![vec![json!("text")]]
    );
    assert!(
        library
            .create_signal(
                &robot,
                &SignalInput {
                    name: "cross robot".into(),
                    field_ids: vec![y.entity_id.clone(), od.fields[0].entity_id.clone()],
                    ..Default::default()
                },
                &fixture::control()
            )
            .is_err()
    );
    assert!(
        library
            .create_signal(
                &robot,
                &SignalInput {
                    name: "wrong type".into(),
                    field_ids: vec![x.entity_id.clone(), y.entity_id.clone()],
                    ..Default::default()
                },
                &fixture::control()
            )
            .is_err()
    );
    fixture::import(
        &library,
        std::path::Path::new("tests/fixtures/synthetic-two-double.hoot"),
        &robot,
        ImportDestination::CreateSession {
            label: "Hoot".into(),
        },
    );
    let d = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let public = library
        .query(
            "SELECT count(*) FROM signals.names WHERE session_key='Hoot'",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    // One row per distinct Hoot timestamp.
    let session = d.sessions.iter().find(|s| s.key == "Hoot").unwrap();
    let observed = library
        .query(
            &format!(
                "SELECT count(DISTINCT t.source_time_us) FROM telemetry.robot_{robot} t JOIN catalog.sources s ON s.id=t.source_id JOIN catalog.recordings r ON r.id=s.recording_id WHERE r.session_id='{}'",
                session.entity_id
            ),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(public.rows, observed.rows);
    assert_ne!(public.rows[0][0], "0");
    for sql in [
        "DELETE FROM signals.names",
        "SELECT missing FROM signals.names",
    ] {
        assert!(
            library
                .query(sql, Limits::default(), &fixture::control())
                .is_err()
        );
    }
}
#[test]
fn readable_signals_competing_origins_remain_null() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Ambiguous", 2026, None, &fixture::control())
        .unwrap();
    let mut session = String::new();
    let mut fields = Vec::new();
    for (index, shift) in [0, 100, 200].into_iter().enumerate() {
        let path = dir.path().join(format!("anchors-{index}.wpilog"));
        if index < 2 {
            common::alignment_fixture::anchors(&path, shift, 0, true);
        } else {
            // The same clock evidence, with values that differ from the second log's.
            fixture::write(
                &path,
                &[
                    ("/SystemStats/SystemTimeValid", "boolean"),
                    ("/SystemStats/EpochTimeMicros", "int64"),
                    ("x", "int64"),
                ],
                &[
                    (1, 10 + shift, vec![1]),
                    (2, 11 + shift, 1000011i64.to_le_bytes().to_vec()),
                    (3, 15 + shift, 52i64.to_le_bytes().to_vec()),
                    (2, 20 + shift, 1000020i64.to_le_bytes().to_vec()),
                    (3, 30 + shift, 53i64.to_le_bytes().to_vec()),
                ],
            );
        }
        let source = fixture::import(
            &library,
            &path,
            &robot,
            if index == 0 {
                ImportDestination::CreateSession {
                    label: "Anchors".into(),
                }
            } else {
                ImportDestination::AttachSession {
                    session_id: session.clone(),
                }
            },
        );
        if index == 0 {
            session = library
                .readable_names(Some(&robot), &fixture::control())
                .unwrap()
                .sessions[0]
                .entity_id
                .clone();
        } else {
            fields.push(fixture::declaration(&library, &source, "x"));
        }
    }
    library
        .create_signal(
            &robot,
            &SignalInput {
                name: "combined".into(),
                field_ids: fields,
                ..Default::default()
            },
            &fixture::control(),
        )
        .unwrap();
    // All three sources share x's typed column, so each fills the mapping from its own values.
    let own = library
        .query(
            "SELECT combined,x FROM signals.ambiguous WHERE source_key='anchors-0'",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert!(own.rows.iter().any(|row| !row[0].is_null()));
    assert!(own.rows.iter().all(|row| row[0] == row[1]));
    // From other sources, both log different values at the same aligned times.
    let session_key = library
        .query(
            "SELECT session_key FROM discovery.sessions",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap()
        .rows[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let actual = library
        .query(
            &fixture::cross_source_sql("Ambiguous", &session_key, "anchors-0", "combined"),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(actual.rows.len(), 5);
    assert!(
        actual
            .rows
            .iter()
            .all(|row| row[2].is_null() && row[3].is_null())
    );
}
#[test]
fn readable_signals_explicit_rename_mapping_and_session_comparison() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Renamed", 2026, None, &fixture::control())
        .unwrap();
    let mut fields = Vec::new();
    for (name, value) in [("Old/Speed", 3i64), ("New/Speed", 5i64)] {
        let path = dir.path().join(format!("{}.wpilog", value));
        fixture::write(
            &path,
            &[(name, "int64")],
            &[(1, 10, value.to_le_bytes().to_vec())],
        );
        let source = fixture::import(
            &library,
            &path,
            &robot,
            ImportDestination::CreateSession {
                label: "Duplicate label".into(),
            },
        );
        fields.push(fixture::declaration(&library, &source, name));
    }
    // These sessions sort before the mapped sessions but contain no mapped fields.
    for (label, value) in [("A unrelated", 11i64), ("B unrelated", 12i64)] {
        let path = dir.path().join(format!("unrelated-{value}.wpilog"));
        fixture::write(
            &path,
            &[("Unrelated", "int64")],
            &[(1, 10, value.to_le_bytes().to_vec())],
        );
        fixture::import(
            &library,
            &path,
            &robot,
            ImportDestination::CreateSession {
                label: label.into(),
            },
        );
    }
    let mapped = library
        .create_signal(
            &robot,
            &SignalInput {
                name: "speed".into(),
                field_ids: fields.clone(),
                ..Default::default()
            },
            &fixture::control(),
        )
        .unwrap();
    library
        .update_signal(
            &robot,
            &mapped.id,
            mapped.revision,
            &SignalInput {
                name: "speed".into(),
                aliases: vec!["old speed".into()],
                field_ids: fields,
            },
            &fixture::control(),
        )
        .unwrap();
    let d = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let b = d.analytical.iter().find(|b| b.signal_id.is_some()).unwrap();
    assert_eq!(d.sessions.len(), 4);
    let mapped_sessions = d
        .sessions
        .iter()
        .filter(|s| s.label == "Duplicate label")
        .collect::<Vec<_>>();
    assert_eq!(mapped_sessions.len(), 2);
    assert_ne!(mapped_sessions[0].key, mapped_sessions[1].key);
    for sql in [&b.session_example, &b.comparison_example, &b.rename_example] {
        assert!(!sql.contains("A unrelated"), "{sql}");
        assert!(!sql.contains("B unrelated"), "{sql}");
    }
    let selected = library
        .query(&b.session_example, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(selected.rows.len(), 1);
    assert_eq!(selected.rows[0].last().unwrap(), "3");
    let renamed = library
        .query(&b.rename_example, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(renamed.rows.len(), 2);
    assert_eq!(
        renamed
            .rows
            .iter()
            .map(|r| r.last().unwrap().clone())
            .collect::<Vec<_>>(),
        vec![json!("3"), json!("5")]
    );
    // Each example selects only sessions where the typed column was declared.
    for binding in d.analytical.iter().filter(|b| b.signal_id.is_none()) {
        let field = d
            .fields
            .iter()
            .find(|f| {
                f.declarations
                    .iter()
                    .any(|decl| binding.field_ids.contains(&decl.id))
            })
            .unwrap();
        let mut session_keys: Vec<_> = field
            .declarations
            .iter()
            .map(|decl| {
                d.sessions
                    .iter()
                    .find(|s| s.entity_id == decl.session_id)
                    .unwrap()
                    .key
                    .clone()
            })
            .collect();
        session_keys.sort();
        session_keys.dedup();
        for (sql, keys) in [
            (&binding.session_example, &session_keys[..1]),
            (&binding.comparison_example, session_keys.as_slice()),
            (&binding.rename_example, session_keys.as_slice()),
        ] {
            let result = library
                .query(sql, Limits::default(), &fixture::control())
                .unwrap();
            assert_eq!(result.rows.len(), keys.len(), "{sql}");
            for (row, key) in result.rows.iter().zip(keys) {
                assert_eq!(row[1], key.as_str(), "{sql}");
                assert!(!row.last().unwrap().is_null(), "{sql}");
            }
        }
    }
    let rows = library
        .query(
            &b.comparison_example,
            Limits::default(),
            &fixture::control(),
        )
        .unwrap()
        .rows;
    assert_eq!(rows.len(), 2);
    let mut means = rows
        .iter()
        .map(|r| r[2].as_f64().unwrap())
        .collect::<Vec<_>>();
    means.sort_by(f64::total_cmp);
    assert_eq!(means, vec![3., 5.]);
    let rows = library
        .query(
            "SELECT speed,\"old speed\",\"Old/Speed\",\"New/Speed\" FROM signals.renamed WHERE speed IS NOT NULL ORDER BY speed",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap()
        .rows;
    assert_eq!(
        rows,
        vec![
            vec![json!("3"), json!("3"), json!("3"), Value::Null],
            vec![json!("5"), json!("5"), Value::Null, json!("5")]
        ]
    );
}
