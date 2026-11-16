mod common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, query::Limits};
use serde_json::Value;

#[test]
fn readable_raw_manifest_and_legacy_parity() {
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
        serde_json::from_str(include_str!("fixtures/readable-sql-expected.json")).unwrap();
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
        "SELECT source_sequence,source_time_us,{},{} FROM observations.competition_robot WHERE session_key='qualification_test' AND source_key='sensor_samples' ORDER BY source_sequence",
        hawk_scope::core::names::quote_identifier(&fields[0].preferred),
        hawk_scope::core::names::quote_identifier(&fields[1].preferred)
    );
    let actual = library
        .query(&sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(serde_json::json!(actual.rows), expected["rows"]);
    let legacy_columns=library.query(&format!("SELECT column_name FROM catalog.fields WHERE source_id='{source}' ORDER BY entry_id"),Limits::default(),&fixture::control()).unwrap();
    let legacy=library.query(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{},{} FROM raw.robot_{robot} WHERE _hs_source_id='{source}' ORDER BY _hs_source_sequence",legacy_columns.rows[0][0].as_str().unwrap(),legacy_columns.rows[1][0].as_str().unwrap()),Limits::default(),&fixture::control()).unwrap();
    assert_eq!(actual.rows, legacy.rows);
    assert_eq!(
        actual
            .columns
            .iter()
            .map(|c| &c.logical_type)
            .collect::<Vec<_>>(),
        legacy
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
                "SELECT count(*) FROM memory.observations.{relation} WHERE session_name='Changed'"
            )
        )
        .rows[0][0],
        "4"
    );
    assert_eq!(
        query(
            &library,
            "SELECT count(*) FROM observations.test WHERE session_key='duplicate'"
        )
        .rows[0][0],
        "2"
    );
    let legacy = query(&library, &format!("SELECT * FROM raw.robot_{robot}"));
    assert_eq!(
        &legacy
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
    assert_eq!(legacy.columns.len(), 10);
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
        4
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
        assert_equivalent: true,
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
        "robot"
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
fn readable_explicit_upgrade_old_versions_and_rollback() {
    for version in [5, 6, 7] {
        let (dir, library, robot) = common::setup();
        single(&library, dir.path(), &robot, "old.wpilog", "Old", 5);
        let mut downgrade = format!(
            "DROP TABLE catalog.name_bindings; DROP TABLE catalog.name_aliases; DROP TABLE catalog.signal_name_reservations; UPDATE catalog.library SET schema_version={version}"
        );
        if version < 7 {
            downgrade
                .push_str("; DROP TABLE catalog.history; DROP TABLE catalog.history_operations");
        }
        if version == 5 {
            downgrade.push_str(
                "; DROP TABLE catalog.knowledge; DROP TABLE catalog.knowledge_operations",
            );
        }
        edit(&library, &downgrade);
        if version == 7 {
            let field = query(&library, "SELECT id FROM catalog.fields WHERE name='x'").rows[0][0]
                .as_str()
                .unwrap()
                .to_owned();
            library
                .create_signal(
                    &robot,
                    &hawk_scope::core::mappings::SignalInput {
                        name: "x".into(),
                        field_ids: vec![field],
                        assert_equivalent: true,
                        ..Default::default()
                    },
                    &fixture::control(),
                )
                .unwrap();
        }
        if version == 5 {
            let backup_dir = tempfile::tempdir().unwrap();
            let archive = backup_dir.path().join("old-archive");
            let restored = backup_dir.path().join("old-restored");
            library.backup(&archive, &fixture::control()).unwrap();
            Library::restore(&archive, &restored, &fixture::control()).unwrap();
            let restored = Library::open(restored).unwrap();
            assert_eq!(
                restored
                    .readable_names(None, &fixture::control())
                    .unwrap_err()
                    .code,
                "names_not_prepared"
            );
            restored.prepare_names(&fixture::control()).unwrap();
            assert_eq!(
                query(&restored, "SELECT count(*) FROM observations.test").rows[0][0],
                "2"
            );
        }

        assert_eq!(
            library
                .readable_names(None, &fixture::control())
                .unwrap_err()
                .code,
            "names_not_prepared"
        );
        assert_eq!(
            query(&library, "SELECT schema_version FROM catalog.library").rows[0][0],
            serde_json::json!(version)
        );
        assert_eq!(
            query(&library, &format!("SELECT count(*) FROM raw.robot_{robot}")).rows[0][0],
            "2"
        );
        // Missing order makes name publication fail after DDL/version writes; all roll back.
        edit(&library, "UPDATE catalog.raw_columns SET ordinal=-1");
        assert!(library.prepare_names(&fixture::control()).is_err());
        assert_eq!(query(&library,"SELECT count(*) FROM information_schema.tables WHERE table_schema='catalog' AND table_name='name_bindings'").rows[0][0],"0");
        // Restore input before successful preparation; cancellation must never migrate.
        let cancelled = fixture::control();
        cancelled.cancel();
        assert!(library.prepare_names(&cancelled).is_err());
        assert_eq!(
            query(&library, "SELECT schema_version FROM catalog.library").rows[0][0],
            serde_json::json!(version)
        );
        edit(
            &library,
            "UPDATE catalog.raw_columns SET ordinal=CASE WHEN field_id=(SELECT id FROM catalog.fields WHERE name='x') THEN 0 ELSE 1 END",
        );
        library.prepare_names(&fixture::control()).unwrap();
        assert_eq!(
            query(&library, "SELECT schema_version FROM catalog.library").rows[0][0],
            serde_json::json!(8)
        );
        let names = library.readable_names(None, &fixture::control()).unwrap();
        assert_eq!(names.robots[0].key, "test");
        assert_eq!(
            query(&library, names.fields[0].raw_example.as_ref().unwrap()).rows[0][1],
            "5"
        );
        library.prepare_names(&fixture::control()).unwrap();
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
        let legacy = query(
            &library,
            &format!(
                "SELECT _hs_source_time_us,{col} FROM raw.robot_{robot} WHERE _hs_source_id='{}' ORDER BY _hs_source_sequence",
                field.source_id.as_ref().unwrap()
            ),
        );
        assert_eq!(readable.rows, legacy.rows);
        assert_eq!(
            readable.columns[1].logical_type,
            legacy.columns[1].logical_type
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
        "gone_2026"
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
    assert_eq!(names.sessions[0].key, "cancelled");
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
            "DELETE FROM catalog.raw_columns WHERE field_id='{}'; DELETE FROM catalog.fields WHERE id='{}'",
            field.entity_id, field.entity_id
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
