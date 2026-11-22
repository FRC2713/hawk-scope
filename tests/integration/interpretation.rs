use crate::common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, query::Limits};
use serde_json::{Value, json};
fn rows(library: &Library, sql: &str) -> Vec<Vec<Value>> {
    library
        .query(sql, Limits::default(), &fixture::control())
        .unwrap()
        .rows
}
#[test]
fn newer_wpilog_remains_raw_without_publishing_an_invalid_reference() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("newer.wpilog");
    fixture::integers(&path, &[(1, 10, 42)]);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[6..8].copy_from_slice(&0x0101u16.to_le_bytes());
    std::fs::write(&path, bytes).unwrap();
    library.import(&path, &robot, &fixture::control()).unwrap();
    let reopened = Library::open(dir.path()).unwrap();
    assert_eq!(
        rows(&reopened, "SELECT count(*) FROM catalog.session_references")[0][0],
        "0"
    );
    assert_eq!(
        rows(
            &reopened,
            &format!("SELECT count(*) FROM lake.raw.robot_{robot}")
        )[0][0],
        "1"
    );
    assert_eq!(
        rows(&reopened, "SELECT count(*) FROM lake.signals.\"Test\"")[0][0],
        "0"
    );
    let session = rows(&reopened, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let supported = dir.path().join("supported.wpilog");
    fixture::integers(&supported, &[(1, 12, 7)]);
    let reference = fixture::import(
        &reopened,
        &supported,
        &robot,
        ImportDestination::AttachSession {
            session_id: session,
        },
    );
    assert_eq!(
        rows(
            &reopened,
            "SELECT source_id FROM catalog.session_references"
        ),
        vec![vec![json!(reference)]]
    );
}
#[test]
fn interpretation_oracle_snapshot_and_recovery() {
    let (dir, library, robot) = common::setup();
    let a = dir.path().join("interpretation-session-a.wpilog");
    let b = dir.path().join("interpretation-session-b.wpilog");
    fixture::session_a(&a);
    fixture::session_b(&b);
    let first = fixture::import(
        &library,
        &a,
        &robot,
        ImportDestination::CreateSession { label: "S1".into() },
    );
    let held = library.snapshot(&fixture::control()).unwrap();
    let second = fixture::import(
        &library,
        &b,
        &robot,
        ImportDestination::CreateSession { label: "S2".into() },
    );
    let sources = [first.clone(), second.clone()];
    let sql = fixture::comparison(&library, &robot, &sources);
    let raw_sql = fixture::raw_comparison(&library, &robot, &sources);
    assert_eq!(rows(&library, &raw_sql), fixture::raw_expected());
    assert_eq!(rows(&library, &sql), fixture::expected());
    assert_eq!(
        rows(
            &library,
            &format!("SELECT count(*) FROM lake.raw.robot_{robot}")
        ),
        vec![vec![json!("8")]]
    );
    let old = held
        .execute(
            "SELECT * FROM lake.signals.\"Test\" ORDER BY source_time_us",
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    // One row per epoch: two values at time 10 share a row.
    assert_eq!(old.rows.len(), 5);
    assert_eq!(
        held.execute(
            "SELECT count(*) FROM catalog.session_references",
            Default::default(),
            &fixture::control()
        )
        .unwrap()
        .rows[0][0],
        "1"
    );
    // Eight metadata columns, then each signal and its origin time.
    assert_eq!(
        old.columns
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        [
            "robot_key",
            "robot_name",
            "session_key",
            "session_name",
            "source_key",
            "segment_id",
            "source_time_us",
            "session_time_us",
            "x",
            "x_origin_time_us",
            "y",
            "y_origin_time_us"
        ]
    );
    let current = library
        .query(&sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_ne!(old.snapshot_id, current.snapshot_id);
    assert_ne!(old.run_id, current.run_id);
    // Age is the row's source time minus the origin time.
    assert_eq!(
        rows(
            &library,
            "SELECT x,source_time_us-x_origin_time_us FROM lake.signals.\"Test\" WHERE session_name='S1' AND source_time_us=20"
        ),
        vec![vec![json!("42"), json!("10")]]
    );
    assert_eq!(
        rows(
            &library,
            "SELECT DISTINCT robot_key,session_key,source_key FROM lake.epochs.\"Test\" ORDER BY source_key"
        ),
        rows(
            &library,
            "SELECT DISTINCT rb.stable_key,sb.stable_key,src.stable_key FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id JOIN catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=s.robot_id JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=r.session_id JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=s.id ORDER BY src.stable_key"
        )
    );
    let fields = library
        .discover("fields", Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(fields.rows.len(), 4);
    assert!(fields.columns.iter().any(|c| c.name == "relation"));
    assert!(!fields.columns.iter().any(|c| c.name.contains("origin")));
    let before = rows(
        &library,
        "SELECT * FROM catalog.session_references ORDER BY session_id",
    );
    for source in sources {
        library.regenerate(&source, &fixture::control()).unwrap();
    }
    assert_eq!(rows(&library, &sql), fixture::expected());
    assert_eq!(
        rows(
            &library,
            "SELECT * FROM catalog.session_references ORDER BY session_id"
        ),
        before
    );
    drop(held);
    let reopened = Library::open(dir.path()).unwrap();
    assert_eq!(rows(&reopened, &sql), fixture::expected());
    assert_eq!(rows(&reopened, &raw_sql), fixture::raw_expected());
    let separate = tempfile::tempdir().unwrap();
    library
        .backup(separate.path().join("archive"), &fixture::control())
        .unwrap();
    Library::restore(
        separate.path().join("archive"),
        separate.path().join("restored"),
        &fixture::control(),
    )
    .unwrap();
    let restored = Library::open(separate.path().join("restored")).unwrap();
    assert_eq!(rows(&restored, &sql), fixture::expected());
    assert_eq!(rows(&restored, &raw_sql), fixture::raw_expected());
    assert_eq!(
        rows(
            &restored,
            "SELECT * FROM catalog.session_references ORDER BY session_id"
        ),
        before
    );
}
#[test]
fn unknown_sources_robot_isolation_multiplicity_and_failures() {
    let (dir, library, robot) = common::setup();
    let a = dir.path().join("interpretation-session-a.wpilog");
    fixture::session_a(&a);
    let first = fixture::import(
        &library,
        &a,
        &robot,
        ImportDestination::CreateSession { label: "S1".into() },
    );
    let session = rows(&library, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let extra = dir.path().join("repeated.wpilog");
    fixture::integers(&extra, &[(2, 20, 13), (2, 20, 13)]);
    let extra = fixture::import(
        &library,
        &extra,
        &robot,
        ImportDestination::AttachSession {
            session_id: session,
        },
    );
    let extra_key = fixture::source_key(&library, &extra);
    // A repeated value at one time is one epoch; its unaligned session time is null.
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT x,y,session_time_us,y_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{extra_key}'"
            )
        ),
        vec![vec![Value::Null, json!("13"), Value::Null, json!("20")]]
    );
    assert_eq!(
        rows(
            &library,
            &format!("SELECT count(*) FROM lake.raw.robot_{robot} WHERE _hs_source_id='{extra}'")
        )[0][0],
        "2"
    );
    let other = library
        .create_robot("Other", 2026, None, &fixture::control())
        .unwrap();
    let path = dir.path().join("interpretation-other-robot.wpilog");
    fixture::write(
        &path,
        &[("x", "string")],
        &[(1, 10, b"incompatible".to_vec())],
    );
    let other_source = library
        .import(&path, &other, &fixture::control())
        .unwrap()
        .source_id;
    let other_key = fixture::source_key(&library, &other_source);
    assert_eq!(
        rows(&library, "SELECT x FROM lake.signals.\"Other\""),
        vec![vec![json!("incompatible")]]
    );
    // Same name, other robot and type: each robot's views keep their own.
    assert_eq!(
        rows(
            &library,
            &format!("SELECT count(*) FROM lake.epochs.\"Test\" WHERE source_key='{other_key}'")
        )[0][0],
        "0"
    );
    assert_eq!(
        rows(
            &library,
            "SELECT (SELECT typeof(x) FROM lake.epochs.\"Test\" LIMIT 1),(SELECT typeof(x) FROM lake.epochs.\"Other\" LIMIT 1)"
        ),
        vec![vec![json!("BIGINT"), json!("VARCHAR")]]
    );
    let hoot = fixture::import(
        &library,
        std::path::Path::new("tests/fixtures/synthetic-two-double.hoot"),
        &robot,
        ImportDestination::CreateSession {
            label: "Hoot".into(),
        },
    );
    assert!(
        !rows(
            &library,
            &format!("SELECT * FROM lake.raw.robot_{robot} WHERE _hs_source_id='{hoot}'")
        )
        .is_empty()
    );
    let hoot_key = fixture::source_key(&library, &hoot);
    assert!(
        !rows(
            &library,
            &format!("SELECT * FROM lake.signals.\"Test\" WHERE source_key='{hoot_key}'")
        )
        .is_empty()
    );
    assert_eq!(
        rows(
            &library,
            &format!("SELECT count(*) FROM catalog.session_references WHERE source_id='{first}'")
        )[0][0],
        "1"
    );
    for sql in [
        "DELETE FROM catalog.session_references",
        "SELECT missing FROM catalog.sources",
    ] {
        assert!(
            library
                .query(sql, Default::default(), &fixture::control())
                .is_err()
        );
    }
    assert!(rows(&library, "SELECT * FROM lake.signals.\"Test\" WHERE false").is_empty());
    let cancelled = fixture::control();
    cancelled.cancel();
    assert_eq!(
        library
            .query("SELECT 1", Default::default(), &cancelled)
            .unwrap_err()
            .code,
        "cancelled"
    );
    let limited = library
        .query(
            "SELECT * FROM lake.signals.\"Test\"",
            Limits {
                rows: 1,
                bytes: 100000,
            },
            &fixture::control(),
        )
        .unwrap();
    assert!(!limited.complete);
    assert_eq!(limited.rows.len(), 1);
}

#[test]
fn carried_arrays_opaque_values_and_field_lifecycles_remain_exact() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("payloads.wpilog");
    common::fixture(&path, false);
    let source = library
        .import(&path, &robot, &fixture::control())
        .unwrap()
        .source_id;
    let _ = (source, robot);
    assert_eq!(
        rows(
            &library,
            "SELECT \"/value\",\"/array\",\"/opaque\",\"/value_origin_time_us\",\"/array_origin_time_us\" FROM lake.signals.\"Test\" WHERE source_time_us=14"
        ),
        vec![vec![
            json!("42"),
            json!(["1", "9223372036854775807"]),
            json!("AP8B"),
            json!("10"),
            json!("11")
        ]]
    );
}

#[test]
fn repeated_times_after_a_reset_stay_in_their_own_segment() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("repeated-reset.wpilog");
    // The clock goes back to 10 and repeats both earlier timestamps.
    fixture::integers(&path, &[(1, 10, 1), (2, 20, 2), (2, 10, 3), (1, 20, 4)]);
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Reset".into(),
        },
    );
    let key = fixture::source_key(&library, &source);
    let expected = vec![
        vec![
            json!("0"),
            json!("10"),
            json!("1"),
            Value::Null,
            json!("10"),
            Value::Null,
        ],
        vec![
            json!("0"),
            json!("20"),
            json!("1"),
            json!("2"),
            json!("10"),
            json!("20"),
        ],
        vec![
            json!("1"),
            json!("10"),
            Value::Null,
            json!("3"),
            Value::Null,
            json!("10"),
        ],
        vec![
            json!("1"),
            json!("20"),
            json!("4"),
            json!("3"),
            json!("20"),
            json!("10"),
        ],
    ];
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT segment_id,source_time_us,x,y,x_origin_time_us,y_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{key}' ORDER BY segment_id,source_time_us"
            )
        ),
        expected
    );
    // The bounds come from publication, not from the order of values at query time.
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT segment_id,first_sequence,last_sequence FROM catalog.source_segments WHERE source_id='{source}' ORDER BY segment_id"
            )
        ),
        vec![
            vec![json!("0"), json!("0"), json!("1")],
            vec![json!("1"), json!("2"), json!("3")]
        ]
    );
    // Filtering after filling keeps the carried value; it never crosses the reset.
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT segment_id,y FROM lake.signals.\"Test\" WHERE source_key='{key}' AND source_time_us=20 ORDER BY segment_id"
            )
        ),
        vec![vec![json!("0"), json!("2")], vec![json!("1"), json!("3")]]
    );
    assert_eq!(
        rows(
            &library,
            &format!("SELECT count(*) FROM lake.observations.\"Test\" WHERE source_key='{key}'")
        ),
        vec![vec![json!("4")]]
    );
}
