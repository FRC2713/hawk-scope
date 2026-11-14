mod common;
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
            &format!("SELECT count(*) FROM memory.raw.robot_{robot}")
        )[0][0],
        "1"
    );
    assert_eq!(
        rows(
            &reopened,
            &format!("SELECT count(*) FROM memory.analytical.robot_{robot}")
        )[0][0],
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
            &format!("SELECT count(*) FROM memory.raw.robot_{robot}")
        ),
        vec![vec![json!("8")]]
    );
    let old = held
        .execute(
            &format!("SELECT * FROM memory.analytical.robot_{robot} ORDER BY _hs_source_sequence"),
            Limits::default(),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(old.rows.len(), 6);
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
    assert_eq!(old.columns.len(), 24);
    let current = library
        .query(&sql, Limits::default(), &fixture::control())
        .unwrap();
    assert_ne!(old.snapshot_id, current.snapshot_id);
    assert_ne!(old.run_id, current.run_id);
    let x = fixture::field(&library, &first, "x");
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT {x},_hs_source_time_us-{x}_origin_time_us FROM memory.analytical.robot_{robot} WHERE _hs_source_time_us=20"
            )
        ),
        vec![vec![json!("42"), json!("10")]]
    );
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT DISTINCT _hs_robot_id,_hs_source_id,_hs_session_id,_hs_recording_id FROM memory.analytical.robot_{robot} ORDER BY _hs_source_id"
            )
        ),
        rows(
            &library,
            &format!(
                "SELECT DISTINCT s.robot_id,s.id,r.session_id,r.id FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id ORDER BY s.id"
            )
        )
    );
    let fields = library
        .discover("fields", Some(&robot), &fixture::control())
        .unwrap();
    assert_eq!(fields.rows.len(), 4);
    assert!(
        fields
            .columns
            .iter()
            .any(|c| c.name == "analytical_relation")
    );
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
    let x = fixture::field(&library, &extra, "x");
    let y = fixture::field(&library, &extra, "y");
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT {x},{y},_hs_session_time_us,_hs_offset_us,_hs_alignment_method,_hs_uncertainty_us,{y}_origin_sequence FROM memory.analytical.robot_{robot} WHERE _hs_source_id='{extra}' ORDER BY _hs_source_sequence"
            )
        ),
        vec![
            vec![
                Value::Null,
                json!("13"),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                json!("0")
            ],
            vec![
                Value::Null,
                json!("13"),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                json!("1")
            ]
        ]
    );
    assert_eq!(
        rows(
            &library,
            &format!("SELECT count(*) FROM memory.raw.robot_{robot} WHERE _hs_source_id='{extra}'")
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
    let other_x = fixture::field(&library, &other_source, "x");
    assert_eq!(
        rows(
            &library,
            &format!("SELECT {other_x} FROM memory.analytical.robot_{other}")
        ),
        vec![vec![json!("incompatible")]]
    );
    assert!(
        library
            .query(
                &format!("SELECT {other_x} FROM memory.analytical.robot_{robot}"),
                Default::default(),
                &fixture::control()
            )
            .is_err()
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
            &format!("SELECT * FROM memory.raw.robot_{robot} WHERE _hs_source_id='{hoot}'")
        )
        .is_empty()
    );
    assert!(
        !rows(
            &library,
            &format!("SELECT * FROM memory.analytical.robot_{robot} WHERE _hs_source_id='{hoot}'")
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
    assert!(
        rows(
            &library,
            &format!("SELECT * FROM memory.analytical.robot_{robot} WHERE false")
        )
        .is_empty()
    );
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
            &format!("SELECT * FROM memory.analytical.robot_{robot}"),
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
    let array = fixture::field(&library, &source, "/array");
    let opaque = fixture::field(&library, &source, "/opaque");
    let integer = fixture::field(&library, &source, "/value");
    assert_eq!(
        rows(
            &library,
            &format!(
                "SELECT {integer},{array},{opaque},{integer}_origin_sequence,{array}_origin_time_us FROM memory.analytical.robot_{robot} WHERE _hs_source_sequence=5"
            )
        ),
        vec![vec![
            json!("42"),
            json!(["1", "9223372036854775807"]),
            json!("AP8B"),
            json!("1"),
            json!("11")
        ]]
    );
}
