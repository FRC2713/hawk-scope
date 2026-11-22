use crate::common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{
    Library, import::ImportDestination, mappings::SignalInput, names::quote_identifier as q,
    query::Limits,
};
use serde_json::{Value, json};

#[test]
fn readable_signals_manifest_mapping_origins_and_snapshot() {
    let _alone = crate::alone();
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
        serde_json::from_str(include_str!("../fixtures/readable-signals-expected.json")).unwrap();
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
    let sql = "SELECT segment_id,source_time_us,\"signal:signal:session_key\",y,\"signal:signal:session_key_origin_time_us\",y_origin_time_us FROM signals.\"Competition Robot\" WHERE session_key='Qualification test' ORDER BY segment_id,source_time_us";
    let actual = held
        .execute(sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_eq!(json!(actual.rows), expected["rows"]);
    let durable_before = held
        .execute(
            "SELECT * FROM signals.\"Competition Robot\"",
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
    let suffixes = ["", "_origin_time_us"];
    let select = |names: &[&String]| {
        let columns = names
            .iter()
            .flat_map(|name| suffixes.iter().map(move |s| q(&format!("{name}{s}"))))
            .collect::<Vec<_>>()
            .join(",");
        held.execute(
            &format!("SELECT {columns} FROM lake.signals.\"Competition Robot\" ORDER BY segment_id,source_time_us"),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap()
    };
    let x_values = select(&[&"x".to_owned()]);
    for binding in &discovery.analytical {
        // Every name of a binding, and a mapping of x alone, returns x's values and types.
        let primary = select(&[&binding.column]);
        if binding.signal_id.is_some() {
            assert_eq!(primary.rows, x_values.rows);
        }
        assert_eq!(primary.columns[0].logical_type, binding.logical_type);
        for name in &binding.aliases {
            let alias = select(&[name]);
            assert_eq!(alias.rows, primary.rows);
            assert_eq!(
                alias
                    .columns
                    .iter()
                    .map(|c| &c.logical_type)
                    .collect::<Vec<_>>(),
                primary
                    .columns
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
            "SELECT * FROM signals.\"Competition Robot\"",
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
        vec![vec![json!("5")]]
    );
}
