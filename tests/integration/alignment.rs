use crate::common;
use common::{alignment_fixture as fixture, interpretation_fixture as base};
use hawk_scope::core::{Library, import::ImportDestination};
use serde_json::{Value, json};
fn rows(lib: &Library, sql: &str) -> Vec<Vec<Value>> {
    lib.query(sql, Default::default(), &base::control())
        .unwrap()
        .rows
}
fn session(lib: &Library) -> String {
    rows(lib, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .into()
}
fn revision(lib: &Library) -> i64 {
    lib.snapshot(&base::control())
        .unwrap()
        .snapshot_id
        .parse()
        .unwrap()
}
#[test]
fn anchors_exact_rejected_and_reference_snapshot() {
    let (dir, lib, robot) = common::setup();
    let a = dir.path().join("alignment-reference.wpilog");
    fixture::anchors(&a, 0, 0, true);
    let first = base::import(
        &lib,
        &a,
        &robot,
        ImportDestination::CreateSession {
            label: "Anchors".into(),
        },
    );
    let session = session(&lib);
    let b = dir.path().join("alignment-staggered.wpilog");
    fixture::anchors(&b, 100, 0, true);
    let second = base::import(
        &lib,
        &b,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let expected: Value =
        serde_json::from_str(include_str!("../fixtures/alignment-expected.json")).unwrap();
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT offset_us,method,residual_us,uncertainty_us FROM catalog.alignments WHERE source_id='{second}'"
            )
        ),
        vec![vec![
            expected["anchor_offset"].clone(),
            expected["anchor_method"].clone(),
            expected["residual"].clone(),
            Value::Null
        ]]
    );
    let sql = format!(
        "SELECT _hs_session_time_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{second}' ORDER BY _hs_source_sequence"
    );
    assert_eq!(
        rows(&lib, &sql)
            .into_iter()
            .map(|r| r[0].clone())
            .collect::<Vec<_>>(),
        expected["target_session_times"].as_array().unwrap().clone()
    );
    let raw =
        format!("SELECT * FROM lake.raw.robot_{robot} ORDER BY _hs_source_id,_hs_source_sequence");
    let raw_before = rows(&lib, &raw);
    let held = lib.snapshot(&base::control()).unwrap();
    let old = revision(&lib);
    lib.establish_alignment(&session, Some((&second, 0)), old, &base::control())
        .unwrap();
    assert_eq!(
        rows(
            &lib,
            &format!("SELECT offset_us FROM catalog.alignments WHERE source_id='{first}'")
        ),
        vec![vec![json!("100")]]
    );
    assert_eq!(
        held.execute(&sql, Default::default(), &base::control())
            .unwrap()
            .rows[0][0],
        "10"
    );
    assert_eq!(rows(&lib, &sql)[0][0], "110");
    assert_eq!(
        lib.establish_alignment(&session, None, old, &base::control())
            .unwrap_err()
            .code,
        "stale_revision"
    );
    assert!(
        lib.establish_alignment(
            &session,
            Some(("foreign", 0)),
            revision(&lib),
            &base::control()
        )
        .is_err()
    );
    assert_eq!(rows(&lib, &raw), raw_before);
    for (name, delta, valid) in [("one-microsecond", 1, true), ("invalid-clock", 0, false)] {
        let p = dir.path().join(format!("alignment-{name}.wpilog"));
        fixture::anchors(&p, 200, delta, valid);
        let source = base::import(
            &lib,
            &p,
            &robot,
            ImportDestination::AttachSession {
                session_id: session.clone(),
            },
        );
        assert_eq!(
            rows(
                &lib,
                &format!("SELECT offset_us FROM catalog.alignments WHERE source_id='{source}'")
            ),
            vec![vec![Value::Null]]
        );
    }
}
#[test]
fn transitions_require_real_edges_and_unique_offset() {
    let (dir, lib, robot) = common::setup();
    for (index, times) in [
        vec![0, 10, 25, 50],
        vec![100, 110, 125, 150],
        vec![200, 210, 220],
        vec![300, 310, 325, 351],
    ]
    .into_iter()
    .enumerate()
    {
        let p = dir
            .path()
            .join(format!("alignment-transitions-{index}.wpilog"));
        fixture::transitions(&p, &times);
        let destination = if index == 0 {
            ImportDestination::CreateSession {
                label: "Edges".into(),
            }
        } else {
            ImportDestination::AttachSession {
                session_id: session(&lib),
            }
        };
        let source = base::import(&lib, &p, &robot, destination);
        let expected = match index {
            0 => json!("0"),
            1 => json!("-100"),
            _ => Value::Null,
        };
        assert_eq!(
            rows(
                &lib,
                &format!("SELECT offset_us FROM catalog.alignments WHERE source_id='{source}'")
            )[0][0],
            expected
        );
    }
    let session_id = session(&lib);
    let periodic = dir.path().join("alignment-periodic-reference.wpilog");
    fixture::transitions(&periodic, &[0, 10, 20, 30, 40, 50, 60, 70, 80]);
    let reference = base::import(
        &lib,
        &periodic,
        &robot,
        ImportDestination::AttachSession {
            session_id: session_id.clone(),
        },
    );
    lib.establish_alignment(
        &session_id,
        Some((&reference, 0)),
        revision(&lib),
        &base::control(),
    )
    .unwrap();
    let periodic = dir.path().join("alignment-periodic-target.wpilog");
    fixture::transitions(&periodic, &[100, 110, 120, 130, 140, 150, 160, 170, 180]);
    let target = base::import(
        &lib,
        &periodic,
        &robot,
        ImportDestination::AttachSession {
            session_id: session_id,
        },
    );
    assert!(
        rows(
            &lib,
            &format!("SELECT offset_us FROM catalog.alignments WHERE source_id='{target}'")
        )[0][0]
            .is_null()
    );
}
#[test]
fn overlap_reset_equal_times_and_competing_mapped_origins() {
    use hawk_scope::core::mappings::SignalInput;
    let (dir, lib, robot) = common::setup();
    let fields = |value_path| {
        [
            ("/SystemStats/SystemTimeValid", "boolean"),
            ("/SystemStats/EpochTimeMicros", "int64"),
            (value_path, "int64"),
        ]
    };
    let observations = |shift: u64, value: i64, reset: bool| {
        let mut rows = vec![
            (1, 13 + shift, vec![1]),
            (2, 14 + shift, 1000014i64.to_le_bytes().to_vec()),
            (3, 16 + shift, value.to_le_bytes().to_vec()),
            (3, 16 + shift, (value + 1).to_le_bytes().to_vec()),
            (2, 20 + shift, 1000020i64.to_le_bytes().to_vec()),
            (2, 25 + shift, 1000025i64.to_le_bytes().to_vec()),
        ];
        if reset {
            rows.push((3, 1, 99i64.to_le_bytes().to_vec()));
        }
        rows
    };
    let path = dir.path().join("alignment-overlap-reference.wpilog");
    base::write(
        &path,
        &fields("reference_value"),
        &[
            (1, 10, vec![1]),
            (2, 11, 1000011i64.to_le_bytes().to_vec()),
            (3, 15, 42i64.to_le_bytes().to_vec()),
            (2, 20, 1000020i64.to_le_bytes().to_vec()),
            (3, 30, 43i64.to_le_bytes().to_vec()),
        ],
    );
    let a = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Overlap".into(),
        },
    );
    let session = session(&lib);
    let path = dir.path().join("alignment-overlap-target.wpilog");
    base::write(&path, &fields("target_value"), &observations(100, 7, true));
    let b = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let x = base::field(&lib, &a, "reference_value");
    let y = base::field(&lib, &b, "target_value");
    let sql = format!(
        "SELECT _hs_source_sequence,{x},{y},{y}_origin_sequence,{y}_origin_time_us,{y}_origin_session_time_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{a}' ORDER BY _hs_source_sequence"
    );
    assert_eq!(
        rows(&lib, &sql),
        vec![
            vec![
                json!("0"),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null
            ],
            vec![
                json!("1"),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null
            ],
            vec![
                json!("2"),
                json!("42"),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null
            ],
            vec![
                json!("3"),
                json!("42"),
                json!("8"),
                json!("3"),
                json!("116"),
                json!("16")
            ],
            vec![
                json!("4"),
                json!("43"),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null
            ]
        ]
    );
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT {x},{y},_hs_session_time_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{b}' AND _hs_source_sequence=6"
            )
        ),
        vec![vec![Value::Null, json!("99"), Value::Null]]
    );
    // Unlike the three value paths, this path is shared without an explicit mapping.
    // At aligned time 20 the latest update is B's validity sample at 13.
    let validity = "/SystemStats/SystemTimeValid";
    let valid_column = base::field(&lib, &a, validity);
    assert_eq!(valid_column, base::field(&lib, &b, validity));
    let valid_at_20 = format!(
        "SELECT {valid_column},{valid_column}_origin_source_id,{valid_column}_origin_field_id FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{a}' AND _hs_source_sequence=3"
    );
    assert_eq!(
        rows(&lib, &valid_at_20),
        vec![vec![
            json!(true),
            json!(b),
            json!(base::declaration(&lib, &b, validity))
        ]]
    );
    let path = dir.path().join("alignment-competing-target.wpilog");
    base::write(&path, &fields("other_value"), &observations(200, 9, false));
    let d = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session,
        },
    );
    assert_eq!(valid_column, base::field(&lib, &d, validity));
    // B and D now both contribute at aligned time 13. Even identical payloads
    // cannot identify a unique origin, so both the carried value and origin are null.
    assert_eq!(rows(&lib, &valid_at_20), vec![vec![Value::Null; 3]]);
    let z = base::field(&lib, &d, "other_value");
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT {y}_origin_source_id,{y}_origin_field_id FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{a}' AND _hs_source_sequence=3"
            )
        ),
        vec![vec![json!(b), json!(&y[2..])]]
    );
    lib.create_signal(
        &robot,
        &SignalInput {
            name: "shared".into(),
            aliases: vec!["alias".into()],
            field_ids: vec![y[2..].into(), z[2..].into()],
        },
        &base::control(),
    )
    .unwrap();
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT shared,alias,shared_origin_source_id FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{a}' AND _hs_source_sequence=3"
            )
        ),
        vec![vec![Value::Null, Value::Null, Value::Null]]
    );
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT shared,alias,shared_origin_source_id,shared_origin_field_id,shared_origin_sequence,shared_origin_time_us,shared_origin_session_time_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{b}' AND _hs_source_sequence=3"
            )
        ),
        vec![vec![
            json!("8"),
            json!("8"),
            json!(b),
            json!(&y[2..]),
            json!("3"),
            json!("116"),
            json!("16")
        ]]
    );
    let sql = format!(
        "SELECT _hs_source_id,_hs_source_sequence,_hs_session_time_us,shared,shared_origin_source_id FROM lake.analytical.robot_{robot} ORDER BY _hs_source_id,_hs_source_sequence"
    );
    let before = rows(&lib, &sql);
    let continuity_sql = "SELECT * FROM catalog.source_segments ORDER BY source_id,segment_id";
    let continuity = rows(&lib, continuity_sql);
    lib.regenerate(&b, &base::control()).unwrap();
    assert_eq!(rows(&lib, &sql), before);
    assert_eq!(rows(&lib, continuity_sql), continuity);
    let recovery = tempfile::tempdir().unwrap();
    let archive = recovery.path().join("archive");
    let restored = recovery.path().join("restored");
    lib.backup(&archive, &base::control()).unwrap();
    Library::restore(&archive, &restored, &base::control()).unwrap();
    let restored = Library::open(&restored).unwrap();
    assert_eq!(rows(&restored, &sql), before);
    assert_eq!(rows(&restored, continuity_sql), continuity);
}
#[test]
fn supported_hoot_reference_has_only_relative_identity() {
    let (dir, lib, robot) = common::setup();
    let source = base::import(
        &lib,
        std::path::Path::new("tests/fixtures/synthetic-two-double.hoot"),
        &robot,
        ImportDestination::CreateSession {
            label: "Hoot reference".into(),
        },
    );
    let session = session(&lib);
    lib.establish_alignment(
        &session,
        Some((&source, 0)),
        revision(&lib),
        &base::control(),
    )
    .unwrap();
    let raw = rows(
        &lib,
        &format!(
            "SELECT _hs_source_sequence,_hs_source_time_us FROM lake.raw.robot_{robot} ORDER BY _hs_source_sequence"
        ),
    );
    let analytical = rows(
        &lib,
        &format!(
            "SELECT _hs_source_sequence,_hs_session_time_us FROM lake.analytical.robot_{robot} ORDER BY _hs_source_sequence"
        ),
    );
    assert_eq!(raw, analytical);
    assert_eq!(
        rows(
            &lib,
            "SELECT offset_us,method,residual_us,uncertainty_us FROM catalog.alignments"
        ),
        vec![vec![
            json!("0"),
            json!("source_reference"),
            Value::Null,
            Value::Null
        ]]
    );
    let path = dir.path().join("alignment-hoot-unplaced-wpilog.wpilog");
    fixture::anchors(&path, 0, 0, true);
    let target = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session,
        },
    );
    assert!(
        rows(
            &lib,
            &format!("SELECT offset_us FROM catalog.alignments WHERE source_id='{target}'")
        )[0][0]
            .is_null()
    );
}
