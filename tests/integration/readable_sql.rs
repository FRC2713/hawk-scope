use crate::common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, query::Limits};
use serde_json::Value;

#[test]
fn readable_raw_manifest_and_durable_parity() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Competition Robot", 2026, Some(2713), &fixture::control())
        .unwrap();
    let path = dir.path().join("sensor-samples.wpilog");
    fixture::write(
        &path,
        &[("Drive/Speed", "int64"), ("source_key", "int64[]")],
        &[
            (1, 10, 9007199254740993i64.to_le_bytes().to_vec()),
            (1, 10, 42i64.to_le_bytes().to_vec()),
            (1, 10, 42i64.to_le_bytes().to_vec()),
            (
                2,
                15,
                [9007199254740993i64.to_le_bytes(), (-2i64).to_le_bytes()].concat(),
            ),
        ],
    );
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Qualification test".into(),
        },
    );
    let expected: Value =
        serde_json::from_str(include_str!("../fixtures/readable-sql-expected.json")).unwrap();
    let discovery = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(discovery.robots[0].key, expected["robot_key"]);
    let fields = &discovery.fields;
    assert_eq!(
        serde_json::json!(fields.iter().map(|f| &f.preferred).collect::<Vec<_>>()),
        expected["columns"]
    );
    let sql = format!(
        "SELECT source_sequence,source_time_us,{},{} FROM observations.\"Competition Robot\" WHERE session_key='Qualification test' AND source_key='sensor-samples' ORDER BY source_sequence",
        hawk_scope::core::names::quote_identifier(&fields[0].preferred),
        hawk_scope::core::names::quote_identifier(&fields[1].preferred)
    );
    let actual = library
        .query(&sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(serde_json::json!(actual.rows), expected["rows"]);
    let durable_columns=library.query(&format!("SELECT column_name FROM catalog.fields WHERE source_id='{source}' ORDER BY entry_id"),Limits::default(),&fixture::control()).unwrap();
    let durable=library.query(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{},{} FROM raw.robot_{robot} WHERE _hs_source_id='{source}' ORDER BY _hs_source_sequence",durable_columns.rows[0][0].as_str().unwrap(),durable_columns.rows[1][0].as_str().unwrap()),Limits::default(),&fixture::control()).unwrap();
    assert_eq!(actual.rows, durable.rows);
    assert_eq!(
        actual
            .columns
            .iter()
            .map(|c| &c.logical_type)
            .collect::<Vec<_>>(),
        durable
            .columns
            .iter()
            .map(|c| &c.logical_type)
            .collect::<Vec<_>>()
    );
}

fn single(
    library: &Library,
    dir: &std::path::Path,
    robot: &str,
    filename: &str,
    label: &str,
    value: i64,
) -> String {
    let path = dir.join(filename);
    fixture::integers(&path, &[(1, 10, value), (2, 11, value + 1)]);
    fixture::import(
        library,
        &path,
        robot,
        ImportDestination::CreateSession {
            label: label.into(),
        },
    )
}
fn query(library: &Library, sql: &str) -> hawk_scope::core::query::QueryResult {
    library
        .query(sql, Limits::default(), &fixture::control())
        .unwrap()
}

#[test]
fn readable_aliases_labels_and_held_snapshot_are_stable() {
    let (dir, library, robot) = common::setup();
    single(
        &library,
        dir.path(),
        &robot,
        "sample.wpilog",
        "Duplicate",
        10,
    );
    let before = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let old_sql = before.fields[0].raw_example.clone().unwrap();
    let held = library.snapshot(&fixture::control()).unwrap();
    let field = before.fields[0].entity_id.clone();
    library
        .set_query_name("robot", &robot, 1, "SELECT \"Rob';--", &fixture::control())
        .unwrap();
    library
        .set_query_name(
            "field",
            &field,
            1,
            "speed \"'); DROP TABLE robots;--",
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(
        library
            .set_query_name("field", &field, 1, "later", &fixture::control())
            .unwrap_err()
            .code,
        "stale_revision"
    );
    assert_eq!(
        library
            .set_query_name("field", &field, 2, "SOURCE_KEY", &fixture::control())
            .unwrap_err()
            .code,
        "ambiguous_name"
    );
    library
        .update_practice(
            &robot,
            &before.sessions[0].entity_id,
            "Changed",
            &[],
            &fixture::control(),
        )
        .unwrap();
    single(&library, dir.path(), &robot, "second.wpilog", "Changed", 20);
    let after = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(after.robots[0].key, before.robots[0].key);
    assert_eq!(
        after
            .sessions
            .iter()
            .filter(|s| s.label == "Changed")
            .count(),
        2
    );
    let new = after.fields.iter().find(|f| f.entity_id == field).unwrap();
    assert_eq!(
        query(&library, &old_sql).rows,
        query(&library, new.raw_example.as_ref().unwrap()).rows
    );
    assert_eq!(
        held.readable_names(Some(&robot), &fixture::control())
            .unwrap()
            .sessions[0]
            .label,
        "Duplicate"
    );
    assert_eq!(
        held.execute(&old_sql, Limits::default(), &fixture::control())
            .unwrap()
            .rows,
        serde_json::json!([["10", "10"]])
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_array().unwrap().clone())
            .collect::<Vec<_>>()
    );
    let relation = hawk_scope::core::names::quote_identifier(&after.robots[0].preferred);
    assert_eq!(
        query(
            &library,
            &format!(
                "SELECT count(*) FROM lake.observations.{relation} WHERE session_name='Changed'"
            )
        )
        .rows[0][0],
        "4"
    );
    assert_eq!(
        query(
            &library,
            "SELECT count(*) FROM observations.test WHERE session_key='Duplicate'"
        )
        .rows[0][0],
        "2"
    );
    let durable = query(&library, &format!("SELECT * FROM raw.robot_{robot}"));
    assert_eq!(
        &durable
            .columns
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()[..6],
        &[
            "_hs_robot_id",
            "_hs_session_id",
            "_hs_recording_id",
            "_hs_source_id",
            "_hs_source_sequence",
            "_hs_source_time_us"
        ]
    );
    assert_eq!(durable.columns.len(), 8);
    let reopened = Library::open(&library.root).unwrap();
    assert_eq!(
        reopened
            .readable_names(Some(&robot), &fixture::control())
            .unwrap()
            .robots[0]
            .aliases,
        after.robots[0].aliases
    );
}

#[test]
fn readable_scopes_collisions_isolation_and_mapping_reservations() {
    let (dir, library, robot) = common::setup();
    single(&library, dir.path(), &robot, "same.wpilog", "Same", 1);
    let first = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    single(&library, dir.path(), &robot, "same.wpilog", "Same", 5);
    let second = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(
        second
            .sessions
            .iter()
            .map(|s| s.key.as_str())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        2
    );
    assert_eq!(
        second
            .sources
            .iter()
            .map(|s| s.key.as_str())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        1
    );
    assert_eq!(
        second
            .fields
            .iter()
            .map(|f| f.preferred.to_ascii_lowercase())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        2
    );
    for f in &first.fields {
        assert_eq!(
            second
                .fields
                .iter()
                .find(|n| n.entity_id == f.entity_id)
                .unwrap()
                .preferred,
            f.preferred
        );
    }
    let input = hawk_scope::core::mappings::SignalInput {
        name: "x".into(),
        field_ids: vec![first.fields[0].entity_id.clone()],
        ..Default::default()
    };
    assert_eq!(
        library
            .create_signal(&robot, &input, &fixture::control())
            .unwrap_err()
            .code,
        "ambiguous_name"
    );
    let input = hawk_scope::core::mappings::SignalInput {
        name: "speed".into(),
        ..input
    };
    let signal = library
        .create_signal(&robot, &input, &fixture::control())
        .unwrap();
    library
        .remove_signal(
            &robot,
            &signal.id,
            signal.revision,
            Some(&signal.id),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(
        library
            .create_signal(&robot, &input, &fixture::control())
            .unwrap_err()
            .code,
        "ambiguous_name"
    );
    assert_eq!(
        library
            .set_query_name(
                "field",
                &first.fields[0].entity_id,
                1,
                "speed_origin_time_us",
                &fixture::control()
            )
            .unwrap_err()
            .code,
        "ambiguous_name"
    );
    let other = library
        .create_robot("TEST", 2026, None, &fixture::control())
        .unwrap();
    let path = dir.path().join("other.wpilog");
    fixture::write(&path, &[("x", "string")], &[(1, 10, b"different".to_vec())]);
    fixture::import(
        &library,
        &path,
        &other,
        ImportDestination::CreateSession {
            label: "Same".into(),
        },
    );
    assert_eq!(
        query(&library, "SELECT x FROM observations.test_2026").rows[0][0],
        "different"
    );
    assert_eq!(
        query(&library, "SELECT count(*) FROM observations.test").rows[0][0],
        "4"
    );
    let unicode = library
        .create_robot("机器人", 2026, None, &fixture::control())
        .unwrap();
    assert_eq!(
        library
            .readable_names(Some(&unicode), &fixture::control())
            .unwrap()
            .robots[0]
            .key,
        "机器人"
    );
}

fn edit(library: &Library, sql: &str) {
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
    let quote = |s: String| format!("'{}'", s.replace('\\', "/").replace('\'', "''"));
    for extension in ["sqlite_scanner", "ducklake"] {
        conn.execute_batch(&format!(
            "LOAD {}",
            quote(
                runtime
                    .join(format!("{extension}.duckdb_extension"))
                    .to_string_lossy()
                    .into_owned()
            )
        ))
        .unwrap();
    }
    conn.execute_batch(&format!("ATTACH {} AS lake (DATA_PATH {}, AUTOMATIC_MIGRATION false); USE lake; BEGIN; {sql}; COMMIT",quote(format!("ducklake:sqlite:{}",library.root.join("catalog.sqlite").display())),quote(library.root.join("data").to_string_lossy().into_owned()))).unwrap();
}

#[test]
fn readable_discovery_rejects_old_metadata_without_mutation() {
    for version in [1, 2, 3, 4, 5, 6, 7, 8, 10] {
        let (_dir, library, _robot) = common::setup();
        edit(
            &library,
            &format!("UPDATE catalog.library SET schema_version={version}"),
        );
        let before = std::fs::read(library.root.join("catalog.sqlite")).unwrap();
        assert_eq!(
            library
                .readable_names(None, &fixture::control())
                .unwrap_err()
                .code,
            "unsupported_schema"
        );
        assert_eq!(
            std::fs::read(library.root.join("catalog.sqlite")).unwrap(),
            before
        );
    }
}

#[test]
fn readable_backup_regeneration_and_bounded_hoot_preserve_bindings() {
    let (dir, library, robot) = common::setup();
    let source = single(&library, dir.path(), &robot, "original.wpilog", "Raw", 7);
    fixture::import(
        &library,
        std::path::Path::new("tests/fixtures/synthetic-two-double.hoot"),
        &robot,
        ImportDestination::CreateSession {
            label: "Hoot".into(),
        },
    );
    let names = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    for field in &names.fields {
        let readable = query(&library, field.full_history_example.as_ref().unwrap());
        let col = query(
            &library,
            &format!(
                "SELECT column_name FROM catalog.fields WHERE id='{}'",
                field.entity_id
            ),
        )
        .rows[0][0]
            .as_str()
            .unwrap()
            .to_owned();
        let durable = query(
            &library,
            &format!(
                "SELECT _hs_source_time_us,{col} FROM raw.robot_{robot} WHERE _hs_source_id='{}' ORDER BY _hs_source_sequence",
                field.source_id.as_ref().unwrap()
            ),
        );
        assert_eq!(readable.rows, durable.rows);
        assert_eq!(
            readable.columns[1].logical_type,
            durable.columns[1].logical_type
        );
    }
    library
        .set_query_name("robot", &robot, 1, "Renamed", &fixture::control())
        .unwrap();
    library
        .set_query_name(
            "field",
            &names.fields[0].entity_id,
            1,
            "Retained field alias",
            &fixture::control(),
        )
        .unwrap();
    let retired = library
        .create_robot("Gone", 2026, None, &fixture::control())
        .unwrap();
    edit(
        &library,
        &format!(
            "DELETE FROM catalog.robots WHERE id='{retired}'; DROP TABLE telemetry.robot_{retired}"
        ),
    );
    let before = library.readable_names(None, &fixture::control()).unwrap();
    library.regenerate(&source, &fixture::control()).unwrap();
    assert_eq!(
        library
            .readable_names(None, &fixture::control())
            .unwrap()
            .robots[0]
            .aliases,
        before.robots[0].aliases
    );
    let archive_dir = tempfile::tempdir().unwrap();
    let archive = archive_dir.path().join("archive");
    library.backup(&archive, &fixture::control()).unwrap();
    let target = archive_dir.path().join("restored");
    Library::restore(&archive, &target, &fixture::control()).unwrap();
    let restored = Library::open(target).unwrap();
    let after = restored.readable_names(None, &fixture::control()).unwrap();
    assert_eq!(after.robots[0].aliases, before.robots[0].aliases);
    assert_eq!(
        after.fields.iter().map(|f| &f.key).collect::<Vec<_>>(),
        before.fields.iter().map(|f| &f.key).collect::<Vec<_>>()
    );
    assert_eq!(
        query(&restored, "SELECT count(*) FROM observations.test").rows,
        query(&library, "SELECT count(*) FROM observations.test").rows
    );
    assert_eq!(
        after.fields.iter().map(|f| &f.aliases).collect::<Vec<_>>(),
        before.fields.iter().map(|f| &f.aliases).collect::<Vec<_>>()
    );
    let replacement = restored
        .create_robot("Gone", 2026, None, &fixture::control())
        .unwrap();
    assert_eq!(
        restored
            .readable_names(Some(&replacement), &fixture::control())
            .unwrap()
            .robots[0]
            .key,
        "Gone_2026"
    );
}

#[test]
fn readable_concurrent_allocation_and_retired_relation_reservations() {
    let (dir, library, _robot) = common::setup();
    let root = library.root.clone();
    let threads = (0..2)
        .map(|_| {
            let root = root.clone();
            std::thread::spawn(move || {
                Library::open(root)
                    .unwrap()
                    .create_robot("Concurrent", 2026, None, &fixture::control())
                    .unwrap()
            })
        })
        .collect::<Vec<_>>();
    let ids = threads
        .into_iter()
        .map(|t| t.join().unwrap())
        .collect::<Vec<_>>();
    let names = library.readable_names(None, &fixture::control()).unwrap();
    assert_eq!(
        names
            .robots
            .iter()
            .map(|r| &r.key)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
    let retired = names.robots.iter().find(|r| r.entity_id == ids[0]).unwrap();
    edit(
        &library,
        &format!(
            "DELETE FROM catalog.robots WHERE id='{}'; DROP TABLE telemetry.robot_{}",
            retired.entity_id, retired.entity_id
        ),
    );
    assert_eq!(
        library
            .set_query_name("robot", &retired.entity_id, 1, "other", &fixture::control())
            .unwrap_err()
            .code,
        "missing_entity"
    );
    assert!(
        library
            .query(
                &format!("SELECT robot_key FROM observations.{}", retired.key),
                Limits::default(),
                &fixture::control()
            )
            .is_err()
    );
    let new = library
        .create_robot("Concurrent", 2026, None, &fixture::control())
        .unwrap();
    assert_ne!(
        library
            .readable_names(Some(&new), &fixture::control())
            .unwrap()
            .robots[0]
            .key,
        retired.key
    );
    drop(dir);
}

#[test]
fn readable_import_rollback_limits_and_cancellation() {
    use hawk_scope::core::import::{ImportOptions, ImportPhase, ImportSelection};
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("cancelled.wpilog");
    fixture::session_a(&path);
    let control = fixture::control();
    let mut reached = false;
    let result = library.import_selection_with_progress(
        &[path.clone()],
        &robot,
        ImportOptions::default(),
        &ImportSelection {
            destination: ImportDestination::CreateSession {
                label: "Cancelled".into(),
            },
            run_directory: None,
        },
        &control,
        |_, phase| {
            if matches!(phase, ImportPhase::BeforeCommit) {
                reached = true;
                control.cancel();
            }
            Ok(())
        },
    );
    assert!(reached);
    assert!(result.is_err() || !result.unwrap().complete);
    let after = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert!(after.sessions.is_empty());
    assert!(after.fields.is_empty());
    fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Cancelled".into(),
        },
    );
    let names = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(names.sessions[0].key, "Cancelled");
    let sql = names.fields[0].full_history_example.as_ref().unwrap();
    let limited = library
        .query(
            sql,
            Limits {
                rows: 1,
                bytes: 1024,
            },
            &fixture::control(),
        )
        .unwrap();
    assert!(!limited.complete);
    assert_eq!(limited.rows.len(), 1);
    assert_eq!(
        library
            .query(
                "DELETE FROM observations.test",
                Limits::default(),
                &fixture::control()
            )
            .unwrap_err()
            .code,
        "read_only_violation"
    );
    let held = library.snapshot(&fixture::control()).unwrap();
    let cancel = fixture::control();
    cancel.cancel();
    assert_eq!(
        held.execute(sql, Limits::default(), &cancel)
            .unwrap_err()
            .code,
        "cancelled"
    );
    drop(held);
    assert_eq!(query(&library, sql).rows.len(), 6);
    let field = &names.fields[0];
    edit(
        &library,
        &format!(
            "DELETE FROM catalog.raw_columns WHERE field_id='{}'; DELETE FROM catalog.fields WHERE id='{}'; DROP VIEW {}",
            field.entity_id,
            field.entity_id,
            field.relation.as_ref().unwrap()
        ),
    );
    assert!(
        library
            .query(sql, Limits::default(), &fixture::control())
            .is_err()
    );
    assert_eq!(
        library
            .set_query_name("field", &field.entity_id, 1, "new", &fixture::control())
            .unwrap_err()
            .code,
        "missing_entity"
    );
}

#[test]
fn discovery_has_no_compatibility_fields() {
    let (dir, library, robot) = common::setup();
    single(&library, dir.path(), &robot, "fields.wpilog", "Session", 1);
    let discovery = serde_json::to_value(
        library
            .readable_names(Some(&robot), &fixture::control())
            .unwrap(),
    )
    .unwrap();
    for binding in discovery["fields"]
        .as_array()
        .unwrap()
        .iter()
        .chain(discovery["analytical"].as_array().unwrap())
    {
        assert!(binding.get("legacy_relation").is_none());
        assert!(binding.get("legacy_column").is_none());
        assert!(binding.get("source_column").is_none());
    }
}

#[test]
fn repeated_declarations_and_type_changes_preserve_measurements() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("different-entries.wpilog");
    fixture::write(
        &path,
        &[
            ("speed", "double"),
            ("speed", "double"),
            ("speed", "string"),
            ("speed", "json"),
        ],
        &[
            (1, 1, 2.5f64.to_le_bytes().to_vec()),
            (2, 1, 3.5f64.to_le_bytes().to_vec()),
            (3, 2, b"stopped".to_vec()),
            (4, 3, b"{}".to_vec()),
        ],
    );
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Type drift".into(),
        },
    );
    let names = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(names.fields.len(), 2);
    assert!(names.fields[0].recorded_signal_id.is_some());
    assert_eq!(
        names.fields[0].recorded_signal_id,
        names.fields[1].recorded_signal_id
    );
    assert_eq!(names.fields[0].preferred, "speed");
    assert_eq!(names.fields[1].preferred, "speed_varchar");
    assert_eq!(names.fields[0].declarations.len(), 2);
    assert_eq!(names.fields[1].declarations.len(), 2);
    let origin = &names.fields[0].declarations;
    let query = |sql| {
        library
            .query(sql, Default::default(), &fixture::control())
            .unwrap()
            .rows
    };
    assert_eq!(
        serde_json::json!(query(
            "SELECT speed,speed_varchar FROM observations.test ORDER BY source_sequence"
        )),
        serde_json::json!([[2.5, null], [3.5, null], [null, "stopped"], [null, "{}"]])
    );
    // Both double declarations log at time 1, so the later one by sequence fills the epoch.
    assert_eq!(origin.len(), 2);
    assert_eq!(
        serde_json::json!(query(
            "SELECT source_time_us,speed,speed_origin_time_us,speed_varchar,speed_varchar_origin_time_us FROM signals.test ORDER BY source_time_us"
        )),
        serde_json::json!([
            ["1", 3.5, "1", null, null],
            ["2", 3.5, "1", "stopped", "2"],
            ["3", 3.5, "1", "{}", "3"]
        ])
    );
    // The documented provenance query finds the observation behind a filled value.
    assert_eq!(
        serde_json::json!(query(
            "SELECT source_sequence,speed FROM observations.test WHERE source_time_us=1 AND speed IS NOT NULL ORDER BY source_sequence DESC LIMIT 1"
        )),
        serde_json::json!([["1", 3.5]])
    );
    library.regenerate(&source, &fixture::control()).unwrap();
    assert_eq!(
        query("SELECT count(*) FROM discovery.signal_declarations")[0][0],
        "4"
    );
}
