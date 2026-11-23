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
fn anchors_agree_steps_rejected_and_reference_snapshot() {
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
            expected["uncertainty"].clone()
        ]]
    );
    let _ = &robot;
    let sql = format!(
        "SELECT session_time_us FROM lake.signals.\"Test\" WHERE source_key='{}' ORDER BY source_time_us",
        base::source_key(&lib, &second)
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
    lib.establish_alignment(&session, Some(&second), old, &base::control())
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
        lib.establish_alignment(&session, Some("foreign"), revision(&lib), &base::control())
            .is_err()
    );
    assert_eq!(rows(&lib, &raw), raw_before);
    for name in ["clock-step", "invalid-clock"] {
        let p = dir.path().join(format!("alignment-{name}.wpilog"));
        if name == "clock-step" {
            fixture::stepped_anchors(&p, 200);
        } else {
            fixture::anchors(&p, 200, 0, false);
        }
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
            1 => json!("-100000000"),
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
        Some(&reference),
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
fn overlap_equal_times_and_competing_mapped_origins() {
    use hawk_scope::core::mappings::SignalInput;
    let (dir, lib, robot) = common::setup();
    let fields = |value_path| {
        [
            ("/SystemStats/SystemTimeValid", "boolean"),
            ("/SystemStats/EpochTimeMicros", "int64"),
            (value_path, "int64"),
        ]
    };
    let observations = |shift: u64, value: i64| {
        vec![
            (1, 13 + shift, vec![1]),
            (2, 14 + shift, 1000014i64.to_le_bytes().to_vec()),
            (3, 16 + shift, value.to_le_bytes().to_vec()),
            (3, 16 + shift, (value + 1).to_le_bytes().to_vec()),
            (2, 20 + shift, 1000020i64.to_le_bytes().to_vec()),
            (2, 25 + shift, 1000025i64.to_le_bytes().to_vec()),
        ]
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
    base::write(&path, &fields("target_value"), &observations(100, 7));
    let b = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let session_key = rows(&lib, "SELECT session_key FROM discovery.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let (a_key, b_key) = (base::source_key(&lib, &a), base::source_key(&lib, &b));
    // The default relation fills values only from the row's own source.
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT source_time_us,reference_value,target_value,reference_value_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{a_key}' ORDER BY source_time_us"
            )
        ),
        vec![
            vec![json!("10"), Value::Null, Value::Null, Value::Null],
            vec![json!("11"), Value::Null, Value::Null, Value::Null],
            vec![json!("15"), json!("42"), Value::Null, json!("15")],
            vec![json!("20"), json!("42"), Value::Null, json!("15")],
            vec![json!("30"), json!("43"), Value::Null, json!("30")]
        ]
    );
    // The documented cross-source query takes B's latest strictly earlier value inside
    // the overlap of A (10–30) and B (aligned 13–25). Two values at 116 are one epoch.
    let cross = |signal: &str| {
        rows(
            &lib,
            &base::cross_source_sql("Test", &session_key, &a_key, signal),
        )
        .into_iter()
        .map(|row| (row[1].clone(), row[2].clone(), row[3].clone()))
        .collect::<Vec<_>>()
    };
    assert_eq!(
        cross("target_value"),
        vec![
            (json!("10"), Value::Null, Value::Null),
            (json!("11"), Value::Null, Value::Null),
            (json!("15"), Value::Null, Value::Null),
            (json!("20"), json!("8"), json!("16")),
            (json!("30"), Value::Null, Value::Null)
        ]
    );
    // This path is shared without an explicit mapping. At aligned time 20 the latest
    // other-source update is B's validity sample at 13.
    let validity = "/SystemStats/SystemTimeValid";
    let valid_column = base::field(&lib, &a, validity);
    assert_eq!(valid_column, base::field(&lib, &b, validity));
    assert_eq!(cross(validity)[3], (json!("20"), json!(true), json!("13")));
    let path = dir.path().join("alignment-competing-target.wpilog");
    base::write(&path, &fields("other_value"), &observations(200, 9));
    let d = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session,
        },
    );
    assert_eq!(valid_column, base::field(&lib, &d, validity));
    // B and D now both log true at aligned time 13. Equal values give that value.
    assert_eq!(cross(validity)[3], (json!("20"), json!(true), json!("13")));
    let y = base::field(&lib, &b, "target_value");
    let z = base::field(&lib, &d, "other_value");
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
    // B and D supply different values of the mapped signal at aligned time 16.
    assert_eq!(cross("shared")[3], (json!("20"), Value::Null, Value::Null));
    assert_eq!(cross("alias"), cross("shared"));
    // Within B, the mapping takes B's own last value at that time.
    assert_eq!(
        rows(
            &lib,
            &format!(
                "SELECT shared,alias,shared_origin_time_us,session_time_us FROM lake.signals.\"Test\" WHERE source_key='{b_key}' AND source_time_us=116"
            )
        ),
        vec![vec![json!("8"), json!("8"), json!("116"), json!("16")]]
    );
    let sql = "SELECT source_key,source_time_us,session_time_us,shared,shared_origin_time_us FROM lake.signals.\"Test\" ORDER BY source_key,source_time_us";
    let before = rows(&lib, sql);
    let continuity_sql = "SELECT * FROM catalog.alignments ORDER BY source_id";
    let continuity = rows(&lib, continuity_sql);
    lib.regenerate(&b, &base::control()).unwrap();
    assert_eq!(rows(&lib, sql), before);
    assert_eq!(rows(&lib, continuity_sql), continuity);
    let recovery = tempfile::tempdir().unwrap();
    let archive = recovery.path().join("archive");
    let restored = recovery.path().join("restored");
    lib.backup(&archive, &base::control()).unwrap();
    Library::restore(&archive, &restored, &base::control()).unwrap();
    let restored = Library::open(&restored).unwrap();
    assert_eq!(rows(&restored, sql), before);
    assert_eq!(rows(&restored, continuity_sql), continuity);
}
#[test]
fn one_clock_sources_agree_or_conflict_at_one_time() {
    use hawk_scope::core::mappings::SignalInput;
    let (dir, lib, robot) = common::setup();
    let fields = |value_path| {
        [
            ("/SystemStats/SystemTimeValid", "boolean"),
            ("/SystemStats/EpochTimeMicros", "int64"),
            (value_path, "int64"),
        ]
    };
    let anchors = |shift: u64| {
        vec![
            (1, 13 + shift, vec![1]),
            (2, 14 + shift, (1_000_014i64).to_le_bytes().to_vec()),
            (2, 20 + shift, (1_000_020i64).to_le_bytes().to_vec()),
            (2, 25 + shift, (1_000_025i64).to_le_bytes().to_vec()),
        ]
    };
    let path = dir.path().join("tie-reference.wpilog");
    let mut reference = vec![
        (1, 10, vec![1]),
        (2, 11, 1_000_011i64.to_le_bytes().to_vec()),
        (2, 20, 1_000_020i64.to_le_bytes().to_vec()),
        (2, 30, 1_000_030i64.to_le_bytes().to_vec()),
    ];
    reference.extend([16, 21, 23, 26].map(|t| (3, t, 0i64.to_le_bytes().to_vec())));
    reference.sort_by_key(|r| r.1);
    base::write(&path, &fields("reference_value"), &reference);
    let a = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Tie".into(),
        },
    );
    let session = session(&lib);
    // Two logs written on one clock, like a roboRIO and a CANivore Hoot log. Both
    // log at 15, 20 and 25 and disagree only at 20; the second also logs at 22.
    let bus = |name: &str, value_path, values: &[(u64, i64)]| {
        let mut observations = anchors(100);
        observations.extend(
            values
                .iter()
                .map(|&(t, v)| (3, t + 100, v.to_le_bytes().to_vec())),
        );
        observations.sort_by_key(|o| o.1);
        let path = dir.path().join(name);
        base::write(&path, &fields(value_path), &observations);
        base::import(
            &lib,
            &path,
            &robot,
            ImportDestination::AttachSession {
                session_id: session.clone(),
            },
        )
    };
    let b = bus(
        "tie-first.wpilog",
        "first_enable",
        &[(15, 1), (20, 1), (25, 1)],
    );
    let c = bus(
        "tie-second.wpilog",
        "second_enable",
        &[(15, 1), (20, 0), (22, 1), (25, 1)],
    );
    assert_eq!(
        rows(
            &lib,
            "SELECT DISTINCT offset_us FROM catalog.alignments WHERE method='clock_anchor'"
        ),
        vec![vec![json!("-100")]]
    );
    let (y, z) = (
        base::field(&lib, &b, "first_enable"),
        base::field(&lib, &c, "second_enable"),
    );
    lib.create_signal(
        &robot,
        &SignalInput {
            name: "enable".into(),
            aliases: vec![],
            field_ids: vec![y[2..].into(), z[2..].into()],
        },
        &base::control(),
    )
    .unwrap();
    let session_key = rows(&lib, "SELECT session_key FROM discovery.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let cross = rows(
        &lib,
        &base::cross_source_sql("Test", &session_key, &base::source_key(&lib, &a), "enable"),
    )
    .into_iter()
    .map(|row| (row[1].clone(), row[2].clone(), row[3].clone()))
    .collect::<Vec<_>>();
    // Agreement at 15 gives its value; the conflict at 20 gives null rather than the
    // earlier value until the lone update at 22. After the overlap ends at 25, null.
    let expected = [10, 11, 16, 20, 21, 23, 26, 30].map(|t| match t {
        16 | 20 => (json!(t.to_string()), json!("1"), json!("15")),
        23 => (json!("23"), json!("1"), json!("22")),
        t => (json!(t.to_string()), Value::Null, Value::Null),
    });
    assert_eq!(cross, expected);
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
    lib.establish_alignment(&session, Some(&source), revision(&lib), &base::control())
        .unwrap();
    // A reference has offset 0, so each epoch's session time is its source time.
    let raw = rows(
        &lib,
        &format!("SELECT DISTINCT _hs_source_time_us FROM lake.raw.robot_{robot} ORDER BY 1"),
    );
    let epochs = rows(
        &lib,
        "SELECT session_time_us FROM lake.epochs.\"Test\" ORDER BY 1",
    );
    assert_eq!(raw, epochs);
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
