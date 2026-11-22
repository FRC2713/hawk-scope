mod common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{
    Library, import::ImportDestination, mappings::SignalInput, names::quote_identifier as q,
    query::Limits,
};
use serde_json::{Value, json};

#[test]
fn readable_signals_manifest_mapping_origins_and_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Competition Robot", 2026, None, &fixture::control())
        .unwrap();
    let path = dir.path().join("sensor-samples.wpilog");
    fixture::session_a(&path);
    fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Qualification test".into(),
        },
    );
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/readable-signals-expected.json")).unwrap();
    let discovery = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(discovery.robots[0].key, expected["robot_key"]);
    assert_eq!(discovery.sessions[0].key, expected["session_key"]);
    assert_eq!(discovery.sources[0].key, expected["source_key"]);
    assert_eq!(
        json!(
            discovery
                .analytical
                .iter()
                .map(|f| &f.column)
                .collect::<Vec<_>>()
        ),
        expected["field_names"]
    );
    let x = discovery
        .fields
        .iter()
        .find(|f| f.preferred == "x")
        .unwrap();
    let signal = library
        .create_signal(
            &robot,
            &SignalInput {
                name: "signal:session_key".into(),
                aliases: vec!["drive speed".into()],
                field_ids: vec![x.entity_id.clone()],
            },
            &fixture::control(),
        )
        .unwrap();
    let held = library.snapshot(&fixture::control()).unwrap();
    let lazy = library.snapshot(&fixture::control()).unwrap();
    let sql = "SELECT source_sequence,source_time_us,\"signal:signal:session_key\",y,\"signal:signal:session_key_origin_sequence\",y_origin_sequence FROM signals.\"Competition Robot\" WHERE session_key='Qualification test' ORDER BY source_sequence";
    let actual = held
        .execute(sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(json!(actual.rows), expected["rows"]);
    let durable_before = held
        .execute(
            &format!("SELECT * FROM analytical.robot_{robot} ORDER BY _hs_source_sequence"),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    let discovery = held
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let mapped = discovery
        .analytical
        .iter()
        .find(|f| f.signal_id.is_some())
        .unwrap();
    assert_eq!(mapped.column, expected["mapped_name"]);
    assert_eq!(
        mapped.aliases,
        json!([expected["mapped_alias"]])
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    );
    let suffixes = [
        "",
        "_origin_field_id",
        "_origin_source_id",
        "_origin_sequence",
        "_origin_time_us",
        "_origin_session_time_us",
    ];
    for binding in &discovery.analytical {
        for name in std::iter::once(&binding.column).chain(binding.aliases.iter()) {
            let public = suffixes
                .iter()
                .map(|s| q(&format!("{name}{s}")))
                .collect::<Vec<_>>()
                .join(",");
            let source_column = if let Some(signal) = &binding.signal_id {
                held.execute(
                    &format!("SELECT name FROM catalog.signals WHERE id='{signal}'"),
                    Limits::default(),
                    &fixture::control(),
                )
                .unwrap()
                .rows[0][0]
                    .as_str()
                    .unwrap()
                    .to_owned()
            } else {
                held.execute(
                    &format!(
                        "SELECT column_name FROM catalog.fields WHERE id='{}'",
                        binding.field_ids[0]
                    ),
                    Limits::default(),
                    &fixture::control(),
                )
                .unwrap()
                .rows[0][0]
                    .as_str()
                    .unwrap()
                    .to_owned()
            };
            let durable = suffixes
                .iter()
                .map(|s| q(&format!("{}{s}", source_column)))
                .collect::<Vec<_>>()
                .join(",");
            let a = held
                .execute(
                    &format!(
                        "SELECT {public} FROM {} ORDER BY source_sequence",
                        binding.relation
                    ),
                    Limits::default(),
                    &fixture::control(),
                )
                .unwrap();
            let b = held
                .execute(
                    &format!(
                        "SELECT {durable} FROM {} ORDER BY _hs_source_sequence",
                        format!("lake.analytical.robot_{}", binding.robot_id)
                    ),
                    Limits::default(),
                    &fixture::control(),
                )
                .unwrap();
            assert_eq!(a.rows, b.rows);
            assert_eq!(
                a.columns
                    .iter()
                    .map(|c| &c.logical_type)
                    .collect::<Vec<_>>(),
                b.columns
                    .iter()
                    .map(|c| &c.logical_type)
                    .collect::<Vec<_>>()
            );
        }
        for example in [
            &binding.session_example,
            &binding.comparison_example,
            &binding.rename_example,
        ] {
            assert!(!example.contains("_hs_"));
            assert!(!example.contains("SELECT *"));
            held.execute(example, Limits::default(), &fixture::control())
                .unwrap();
        }
    }
    assert_eq!(
        held.execute(
            "SELECT \"drive speed\" FROM lake.signals.\"Competition Robot\" WHERE source_time_us=20",
            Limits::default(),
            &fixture::control()
        )
        .unwrap()
        .rows,
        json!([["42"]])
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_array().unwrap().clone())
            .collect::<Vec<_>>()
    );
    library
        .update_signal(
            &robot,
            &signal.id,
            signal.revision,
            &SignalInput {
                name: "velocity".into(),
                aliases: vec!["drive speed".into()],
                field_ids: signal.field_ids,
            },
            &fixture::control(),
        )
        .unwrap();
    library
        .set_query_name(
            "robot",
            &robot,
            discovery.robots[0].revision,
            "Robot's \"view\"",
            &fixture::control(),
        )
        .unwrap();
    for snapshot in [&held, &lazy] {
        assert_eq!(
            snapshot
                .execute(sql, Limits::default(), &fixture::control())
                .unwrap()
                .rows,
            actual.rows
        );
    }
    let later = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let renamed = later
        .analytical
        .iter()
        .find(|f| f.signal_id.is_some())
        .unwrap();
    assert_eq!(renamed.column, "velocity");
    library
        .query(
            &renamed.session_example,
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    library
        .query(
            "SELECT velocity FROM signals.\"Competition Robot\"",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(
        held.execute(
            &format!("SELECT * FROM analytical.robot_{robot} ORDER BY _hs_source_sequence"),
            Limits::default(),
            &fixture::control()
        )
        .unwrap()
        .columns
        .iter()
        .map(|c| &c.name)
        .collect::<Vec<_>>(),
        durable_before
            .columns
            .iter()
            .map(|c| &c.name)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        held.execute(
            sql,
            Limits {
                rows: 2,
                bytes: 1024 * 1024
            },
            &fixture::control()
        )
        .unwrap()
        .rows
        .len(),
        2
    );
    let cancelled = fixture::control();
    cancelled.cancel();
    assert_eq!(
        held.execute(sql, Limits::default(), &cancelled)
            .unwrap_err()
            .code,
        "cancelled"
    );
    let running = fixture::control();
    let trigger = running.clone();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            trigger.cancel();
        });
        let error = held
            .execute(
                "SELECT sum(r.i) FROM signals.\"Competition Robot\" CROSS JOIN range(1000000000) r(i)",
                Limits::default(),
                &running,
            )
            .unwrap_err();
        assert_eq!(error.code, "cancelled");
    });
    // Interruption aborts DuckDB's transaction; dropping it releases the reader.
    drop(held);
    drop(lazy);
    library
        .create_robot("After cancelled readers", 2026, None, &fixture::control())
        .unwrap();
    assert_eq!(
        library
            .query(
                "SELECT count(*) FROM signals.\"Competition Robot\"",
                Limits::default(),
                &fixture::control()
            )
            .unwrap()
            .rows,
        vec![vec![json!("6")]]
    );
}
#[test]
fn readable_signals_alignment_and_mapping_commits_preserve_held_snapshots() {
    use common::query_consistency_fixture::Fixture;
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Consistency", 2026, None, &fixture::control())
        .unwrap();
    let mut f = Fixture::new(&library, dir.path(), &robot);
    let sql = "SELECT source_time_us,session_time_us,speed,speed_origin_source_id,speed_origin_sequence,speed_origin_time_us,speed_origin_session_time_us FROM signals.consistency ORDER BY source_time_us,source_sequence";
    let durable = format!(
        "SELECT _hs_source_time_us,_hs_session_time_us,speed,speed_origin_source_id,speed_origin_sequence,speed_origin_time_us,speed_origin_session_time_us FROM analytical.robot_{robot} ORDER BY _hs_source_time_us,_hs_source_sequence"
    );
    let eager = library.snapshot(&fixture::control()).unwrap();
    let lazy = library.snapshot(&fixture::control()).unwrap();
    let before = eager
        .execute(sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(
        before.rows,
        eager
            .execute(&durable, Limits::default(), &fixture::control())
            .unwrap()
            .rows
    );
    assert_eq!(before.rows[2][1], Value::Null);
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
    assert_eq!(
        after.rows,
        library
            .query(&durable, Limits::default(), &fixture::control())
            .unwrap()
            .rows
    );
    assert_ne!(after.rows, before.rows);
    assert_eq!(after.rows.len(), 6);
    assert_eq!(after.rows[2][1], "10");
    assert!(after.rows[4][1].is_null());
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
            "SELECT * FROM signals.names ORDER BY source_sequence",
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
    assert_eq!(result.rows.len(), 3);
    let array=library.query("SELECT \"field:SiGnAl:field:\"\"array\"\"\" FROM signals.names ORDER BY source_sequence",Limits::default(),&fixture::control()).unwrap();
    assert_eq!(
        json!(array.rows),
        json!([
            [["9007199254740993", "-2"]],
            [["9007199254740993", "-2"]],
            [["9007199254740993", "-2"]]
        ])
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
    let session = d.sessions.iter().find(|s| s.key == "Hoot").unwrap();
    let durable = library
        .query(
            &format!(
                "SELECT count(*) FROM analytical.robot_{robot} WHERE _hs_session_id='{}'",
                session.entity_id
            ),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(public.rows, durable.rows);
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
        common::alignment_fixture::anchors(&path, shift, 0, true);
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
    let actual=library.query("SELECT source_sequence,combined,combined_origin_field_id,combined_origin_source_id,combined_origin_sequence,combined_origin_time_us,combined_origin_session_time_us FROM signals.ambiguous WHERE source_key='anchors-0' ORDER BY source_sequence",Limits::default(),&fixture::control()).unwrap();
    assert_eq!(actual.rows.len(), 5);
    assert_eq!(
        actual.rows[3],
        vec![
            json!("3"),
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null
        ]
    );
    let d = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let src = d.sources.iter().find(|s| s.key == "anchors-0").unwrap();
    let durable=library.query(&format!("SELECT _hs_source_sequence,combined,combined_origin_field_id,combined_origin_source_id,combined_origin_sequence,combined_origin_time_us,combined_origin_session_time_us FROM analytical.robot_{robot} WHERE _hs_source_id='{}' ORDER BY _hs_source_sequence",src.entity_id),Limits::default(),&fixture::control()).unwrap();
    assert_eq!(actual.rows, durable.rows);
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
