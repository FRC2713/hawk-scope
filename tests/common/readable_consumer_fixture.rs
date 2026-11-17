#![allow(dead_code)]
use super::{interpretation_core as core, interpretation_fixture as base};
use core::{Library, import::ImportDestination, mappings::SignalInput, names::Discovery};
use serde_json::{Value, json};
use std::path::Path;

pub fn setup(library: &Library, directory: &Path) -> Discovery {
    let robot = library
        .create_robot("Readable robot", 2026, None, &base::control())
        .unwrap();
    let mut fields = Vec::new();
    for (name, value) in [("old speed", 10i64), ("new speed", 30)] {
        let path = directory.join(format!("{name}.wpilog"));
        base::write(
            &path,
            &[(name, "int64"), ("tick", "int64")],
            &[
                (1, 10, value.to_le_bytes().to_vec()),
                (2, 20, 1i64.to_le_bytes().to_vec()),
            ],
        );
        let source = base::import(
            library,
            &path,
            &robot,
            ImportDestination::CreateSession { label: name.into() },
        );
        fields.push(base::field(library, &source, name)[2..].to_owned());
    }
    library
        .create_signal(
            &robot,
            &SignalInput {
                name: "speed".into(),
                aliases: vec!["velocity".into()],
                field_ids: fields,
                assert_equivalent: true,
            },
            &base::control(),
        )
        .unwrap();
    library
        .readable_names(Some(&robot), &base::control())
        .unwrap()
}

pub fn examples(names: &Discovery) -> Vec<String> {
    let raw = names
        .fields
        .iter()
        .find(|f| f.original_path.as_deref() == Some("old speed"))
        .unwrap();
    let signal = names
        .analytical
        .iter()
        .find(|b| b.signal_id.is_some())
        .unwrap();
    vec![
        raw.raw_example.clone().unwrap(),
        signal.session_example.clone(),
        signal.comparison_example.clone(),
        signal.rename_example.clone(),
    ]
}

pub fn inspect(names: &Discovery) {
    assert_eq!(names.robots[0].key, "readable_robot");
    for (path, key) in [("old speed", "old_speed"), ("new speed", "new_speed")] {
        let field = names
            .fields
            .iter()
            .find(|f| f.original_path.as_deref() == Some(path))
            .unwrap();
        assert_eq!(field.preferred, key);
        let session = names
            .sessions
            .iter()
            .find(|s| Some(&s.entity_id) == field.session_id.as_ref())
            .unwrap();
        let source = names
            .sources
            .iter()
            .find(|s| Some(&s.entity_id) == field.source_id.as_ref())
            .unwrap();
        assert_eq!(session.key, key);
        assert_eq!(source.key, key);
        assert_eq!(
            source.session_id.as_deref(),
            Some(session.entity_id.as_str())
        );
        assert_eq!(field.robot_id, names.robots[0].entity_id);
    }
    for sql in examples(names) {
        for forbidden in ["SELECT *", ".robot_", "\"f_", "_hs_", "catalog."] {
            assert!(!sql.contains(forbidden), "{sql}");
        }
        for binding in names
            .fields
            .iter()
            .chain(&names.sessions)
            .chain(&names.sources)
            .chain(&names.robots)
        {
            assert!(!sql.contains(&binding.entity_id), "{sql}");
        }
        assert!(sql.contains("LIMIT 1000"));
    }
}

pub fn expected() -> Vec<Value> {
    vec![
        json!([["10", "10"]]),
        json!([
            [
                "readable_robot",
                "new_speed",
                "new_speed",
                "10",
                "10",
                "0",
                "30"
            ],
            [
                "readable_robot",
                "new_speed",
                "new_speed",
                "20",
                "20",
                "1",
                "30"
            ]
        ]),
        json!([
            ["readable_robot", "new_speed", 30.0],
            ["readable_robot", "old_speed", 10.0]
        ]),
        json!([
            ["readable_robot", "new_speed", "10", "10", "0", "30"],
            ["readable_robot", "new_speed", "20", "20", "1", "30"],
            ["readable_robot", "old_speed", "10", "10", "0", "10"],
            ["readable_robot", "old_speed", "20", "20", "1", "10"]
        ]),
    ]
}
