use crate::common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{import::ImportDestination, mappings::SignalInput, query::Limits};
use serde_json::json;

#[test]
fn aliases_follow_latest_binding_reset_and_pinned_mapping() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("renames.wpilog");
    fixture::write(
        &path,
        &[("old", "int64"), ("new", "int64"), ("tick", "int64")],
        &[
            (1, 10, 9007199254740993i64.to_le_bytes().to_vec()),
            (2, 10, 42i64.to_le_bytes().to_vec()),
            (3, 20, 1i64.to_le_bytes().to_vec()),
            (3, 2, 2i64.to_le_bytes().to_vec()),
            (1, 3, 5i64.to_le_bytes().to_vec()),
        ],
    );
    let a = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession { label: "A".into() },
    );
    let path = dir.path().join("renamed.wpilog");
    fixture::write(
        &path,
        &[("new", "int64")],
        &[(1, 12, 6i64.to_le_bytes().to_vec())],
    );
    let b = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession { label: "B".into() },
    );
    let old = fixture::declaration(&library, &a, "old");
    let new = fixture::declaration(&library, &a, "new");
    let second = fixture::declaration(&library, &b, "new");
    let input = SignalInput {
        name: "speed".into(),
        aliases: (0..10).map(|i| format!("alias{i}")).collect(),
        field_ids: vec![old.clone(), new.clone(), second.clone()],
    };
    let signal = library
        .create_signal(&robot, &input, &fixture::control())
        .unwrap();
    let held = library.snapshot(&fixture::control()).unwrap();
    let mut changed = input.clone();
    changed.aliases = vec!["replacement".into()];
    library
        .update_signal(
            &robot,
            &signal.id,
            signal.revision,
            &changed,
            &fixture::control(),
        )
        .unwrap();
    // Old and new both log at 10: the later one by source sequence wins that epoch.
    // The reset at 2 starts a segment that carries nothing from before it.
    let _ = (&old, &new);
    let a_key = fixture::source_key(&library, &a);
    let expected = vec![
        vec![json!("42"), json!("10")],
        vec![json!("42"), json!("10")],
        vec![json!(null); 2],
        vec![json!("5"), json!("3")],
    ];
    for i in 0..10 {
        let sql = format!(
            "SELECT alias{i},alias{i}_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{a_key}' ORDER BY segment_id,source_time_us"
        );
        assert_eq!(
            held.execute(&sql, Limits::default(), &fixture::control())
                .unwrap()
                .rows,
            expected
        );
    }
    let current_sql = format!(
        "SELECT replacement,replacement_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{a_key}' ORDER BY segment_id,source_time_us"
    );
    assert_eq!(
        library
            .query(&current_sql, Limits::default(), &fixture::control())
            .unwrap()
            .rows,
        expected
    );
    assert_eq!(
        library
            .query(
                "SELECT alias0 FROM lake.signals.\"Test\"",
                Limits::default(),
                &fixture::control()
            )
            .unwrap_err()
            .code,
        "invalid_sql"
    );
    let sql = format!(
        "SELECT speed,speed_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{}'",
        fixture::source_key(&library, &b)
    );
    assert_eq!(
        library
            .query(&sql, Limits::default(), &fixture::control())
            .unwrap()
            .rows,
        vec![vec![json!("6"), json!("12")]]
    );
    assert_eq!(
        library
            .update_signal(
                &robot,
                &signal.id,
                signal.revision,
                &input,
                &fixture::control()
            )
            .unwrap_err()
            .code,
        "stale_revision"
    );
    assert_eq!(
        library
            .remove_signal(&robot, &signal.id, 2, None, &fixture::control())
            .unwrap_err()
            .code,
        "confirmation_required"
    );
    library
        .remove_signal(&robot, &signal.id, 2, Some(&signal.id), &fixture::control())
        .unwrap();
    assert_eq!(
        library
            .query(
                &format!("SELECT count(*) FROM lake.raw.robot_{robot}"),
                Limits::default(),
                &fixture::control()
            )
            .unwrap()
            .rows[0][0],
        "6"
    );
}

#[test]
fn evidence_namespace_ownership_and_atomic_validation() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("evidence.wpilog");
    common::fixture::mapping_fixture(
        &path,
        &[
            ("a", "int64", r#"{"unit":"m/s","meaning":"speed"}"#),
            ("b", "int64", r#"{"units":"m/s","meaning":"speed"}"#),
            ("unit", "int64", r#"{"unit":"ft/s","meaning":"speed"}"#),
            ("meaning", "int64", r#"{"unit":"m/s","meaning":"distance"}"#),
            ("type", "double", r#"{"unit":"m/s","meaning":"speed"}"#),
            ("unknown", "int64", ""),
        ],
    );
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Evidence".into(),
        },
    );
    let field = |name| fixture::declaration(&library, &source, name);
    let base = SignalInput {
        name: "speed".into(),
        aliases: vec!["Old speed".into()],
        field_ids: vec![field("a"), field("b")],
    };
    for name in ["type"] {
        let mut input = base.clone();
        input.field_ids[1] = field(name);
        assert_eq!(
            library
                .create_signal(&robot, &input, &fixture::control())
                .unwrap_err()
                .code,
            "incompatible_fields"
        );
    }
    for name in ["unit", "meaning", "unknown"] {
        let mut input = base.clone();
        input.name = format!("mapped_{name}");
        input.aliases.clear();
        input.field_ids[1] = field(name);
        let mapped = library
            .create_signal(&robot, &input, &fixture::control())
            .unwrap();
        library
            .remove_signal(
                &robot,
                &mapped.id,
                mapped.revision,
                Some(&mapped.id),
                &fixture::control(),
            )
            .unwrap();
    }
    for aliases in [
        vec!["SPEED".into()],
        vec!["speed_origin_sequence".into()],
        vec!["x".into(), "X".into()],
    ] {
        let mut input = base.clone();
        input.aliases = aliases;
        assert_eq!(
            library
                .create_signal(&robot, &input, &fixture::control())
                .unwrap_err()
                .code,
            "ambiguous_name"
        );
    }
    let other = library
        .create_robot("Other", 2026, None, &fixture::control())
        .unwrap();
    assert_eq!(
        library
            .create_signal(&other, &base, &fixture::control())
            .unwrap_err()
            .code,
        "ownership_mismatch"
    );
    assert!(
        library
            .signals(&robot, &fixture::control())
            .unwrap()
            .is_empty()
    );
    let signal = library
        .create_signal(&robot, &base, &fixture::control())
        .unwrap();
    let sequence = || {
        library
            .query(
                "SELECT modified_sequence FROM catalog.library",
                Limits::default(),
                &fixture::control(),
            )
            .unwrap()
            .rows[0][0]
            .clone()
    };
    let before = sequence();
    let mut invalid = base.clone();
    invalid.field_ids.push(field("type"));
    assert_eq!(
        library
            .update_signal(&robot, &signal.id, 1, &invalid, &fixture::control())
            .unwrap_err()
            .code,
        "incompatible_fields"
    );
    assert_eq!(sequence(), before);
    assert_eq!(
        library.signals(&robot, &fixture::control()).unwrap()[0].revision,
        1
    );
    let mut duplicate = base.clone();
    duplicate.name = "other".into();
    duplicate.aliases.clear();
    assert_eq!(
        library
            .create_signal(&robot, &duplicate, &fixture::control())
            .unwrap_err()
            .code,
        "field_already_mapped"
    );
    let mut collision = base.clone();
    collision.field_ids = vec![field("unknown")];
    collision.name = "OLD SPEED".into();
    collision.aliases.clear();
    assert_eq!(
        library
            .create_signal(&robot, &collision, &fixture::control())
            .unwrap_err()
            .code,
        "ambiguous_name"
    );
    collision.name = "f_reserved".into();
    assert_eq!(
        library
            .create_signal(&robot, &collision, &fixture::control())
            .unwrap_err()
            .code,
        "invalid_name"
    );
    assert_eq!(
        library
            .remove_signal(&other, &signal.id, 1, Some(&signal.id), &fixture::control())
            .unwrap_err()
            .code,
        "ownership_mismatch"
    );
    assert_eq!(
        library
            .remove_signal(&robot, &signal.id, 2, Some(&signal.id), &fixture::control())
            .unwrap_err()
            .code,
        "stale_revision"
    );
    // Adding another name for one field does not require an equivalence assertion.
    collision.name = "unknown name".into();
    library
        .create_signal(&robot, &collision, &fixture::control())
        .unwrap();
    let names = library
        .discover("signal_names", Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(names.rows.len(), 3);
    // Every listed name and origin column binds in the relation it names.
    let column = |name: &str| names.columns.iter().position(|c| c.name == name).unwrap();
    for row in &names.rows {
        let quoted = |i: usize| format!("\"{}\"", row[i].as_str().unwrap().replace('"', "\"\""));
        library
            .query(
                &format!(
                    "SELECT {},{} FROM {}",
                    quoted(column("column_name")),
                    quoted(column("origin_time_column")),
                    row[column("relation")].as_str().unwrap()
                ),
                Limits::default(),
                &fixture::control(),
            )
            .unwrap();
    }
}

#[test]
fn mappings_survive_reopen_regeneration_and_backup() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("recover.wpilog");
    fixture::integers(&path, &[(1, 10, 9007199254740993), (2, 11, 7)]);
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Recover".into(),
        },
    );
    let field = fixture::declaration(&library, &source, "x");
    let mut input = SignalInput {
        name: "speed".into(),
        aliases: vec!["old".into()],
        field_ids: vec![field],
    };
    let first = library
        .create_signal(&robot, &input, &fixture::control())
        .unwrap();
    input.aliases.push("new".into());
    let mut saved = library
        .update_signal(&robot, &first.id, 1, &input, &fixture::control())
        .unwrap();
    let sql = "SELECT speed,speed_origin_time_us FROM lake.signals.\"Test\" ORDER BY segment_id,source_time_us";
    let expected = library
        .query(sql, Limits::default(), &fixture::control())
        .unwrap()
        .rows;
    assert!(!expected.is_empty());
    saved.aliases.sort();
    std::fs::remove_file(&path).unwrap();
    library.regenerate(&source, &fixture::control()).unwrap();
    assert_eq!(
        library
            .query(&sql, Limits::default(), &fixture::control())
            .unwrap()
            .rows,
        expected
    );
    let parent = tempfile::tempdir().unwrap();
    let archive = parent.path().join("archive");
    let destination = parent.path().join("restored");
    library.backup(&archive, &fixture::control()).unwrap();
    hawk_scope::core::Library::restore(&archive, &destination, &fixture::control()).unwrap();
    for root in [library.root.clone(), destination] {
        let reopened = hawk_scope::core::Library::open(root).unwrap();
        let current = reopened
            .signals(&robot, &fixture::control())
            .unwrap()
            .remove(0);
        assert_eq!(
            serde_json::to_value(current).unwrap(),
            serde_json::to_value(&saved).unwrap()
        );
        assert_eq!(
            reopened
                .query(&sql, Limits::default(), &fixture::control())
                .unwrap()
                .rows,
            expected
        );
    }
}

#[test]
fn remapping_a_signal_to_another_type_refreshes_its_recorded_columns() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("types.wpilog");
    fixture::write(
        &path,
        &[("count", "int64"), ("ratio", "double")],
        &[
            (1, 10, 7i64.to_le_bytes().to_vec()),
            (2, 11, 0.5f64.to_le_bytes().to_vec()),
        ],
    );
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession { label: "A".into() },
    );
    let mut input = SignalInput {
        name: "speed".into(),
        aliases: Vec::new(),
        field_ids: vec![fixture::declaration(&library, &source, "count")],
    };
    let signal = library
        .create_signal(&robot, &input, &fixture::control())
        .unwrap();
    // Both views change type with the remapped column.
    input.field_ids = vec![fixture::declaration(&library, &source, "ratio")];
    library
        .update_signal(
            &robot,
            &signal.id,
            signal.revision,
            &input,
            &fixture::control(),
        )
        .unwrap();
    let recorded = |relation: &str| {
        library
            .query(
                &format!("SELECT column_type FROM discovery.columns WHERE relation_name LIKE '{relation}.%' AND column_name='speed'"),
                Limits::default(),
                &fixture::control(),
            )
            .unwrap()
            .rows
    };
    assert_eq!(recorded("epochs"), vec![vec![json!("DOUBLE")]]);
    assert_eq!(recorded("signals"), vec![vec![json!("DOUBLE")]]);
    let relation = library
        .query(
            "SELECT relation_name FROM discovery.columns WHERE relation_name LIKE 'signals.%' AND column_name='speed'",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap()
        .rows[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let bound = library
        .query(
            &format!("SELECT typeof(speed) FROM lake.{relation} WHERE speed IS NOT NULL LIMIT 1"),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(bound.rows, vec![vec![json!("DOUBLE")]]);
}

#[test]
fn repeated_field_ids_are_rejected_but_shared_columns_merge() {
    let (dir, library, robot) = common::setup();
    let mut sources = Vec::new();
    for (name, value) in [("a.wpilog", 1.5f64), ("b.wpilog", 2.5)] {
        let path = dir.path().join(name);
        fixture::write(
            &path,
            &[("speed", "double")],
            &[(1, 10, value.to_le_bytes().to_vec())],
        );
        sources.push(fixture::import(
            &library,
            &path,
            &robot,
            ImportDestination::CreateSession { label: name.into() },
        ));
    }
    let first = fixture::declaration(&library, &sources[0], "speed");
    let second = fixture::declaration(&library, &sources[1], "speed");
    assert_ne!(first, second);
    let mut input = SignalInput {
        name: "velocity".into(),
        aliases: Vec::new(),
        field_ids: vec![first.clone(), first.clone()],
    };
    assert_eq!(
        library
            .create_signal(&robot, &input, &fixture::control())
            .unwrap_err()
            .code,
        "invalid_arguments"
    );
    // Both recordings declare the same typed column, so the signal maps it once.
    input.field_ids = vec![first.clone(), second];
    let signal = library
        .create_signal(&robot, &input, &fixture::control())
        .unwrap();
    assert_eq!(signal.field_ids, vec![first]);
}
