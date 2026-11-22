use crate::common;
use common::{alignment_fixture as fixture, interpretation_fixture as base};
use hawk_scope::core::{Library, alignment_candidates::*, import::ImportDestination};
use serde_json::{Value, json};
fn rows(lib: &Library, sql: &str) -> Vec<Vec<Value>> {
    lib.query(sql, Default::default(), &base::control())
        .unwrap()
        .rows
}
#[test]
fn singleton_series_remain_visible_when_aligned() {
    let (dir, lib, robot) = common::setup();
    let reference_path = dir.path().join("single-reference.wpilog");
    let target_path = dir.path().join("single-target.wpilog");
    for (path, time) in [(&reference_path, 10), (&target_path, 110)] {
        base::write(
            path,
            &[("speed", "int64")],
            &[(1, time, 42i64.to_le_bytes().to_vec())],
        );
    }
    let reference = base::import(
        &lib,
        &reference_path,
        &robot,
        ImportDestination::CreateSession {
            label: "Singleton".into(),
        },
    );
    let session = rows(&lib, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let target = base::import(
        &lib,
        &target_path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let report = lib
        .preview_alignment_candidate(
            &CandidateRequest {
                session,
                source: target.clone(),
                segment: 0,
                field: base::declaration(&lib, &target, "speed"),
                reference_source: reference.clone(),
                reference_segment: 0,
                reference_field: base::declaration(&lib, &reference, "speed"),
                proposal: Proposal::ManualOffset { offset_us: -100 },
            },
            &base::control(),
        )
        .unwrap();
    assert_eq!(report.offset_us, -100);
    // Both plots have visible reference/target marks; coincident marks have
    // different radii so the smaller target does not conceal the reference.
    assert_eq!(report.html.matches("<circle ").count(), 4);
    assert_eq!(report.html.matches("r=\"6\" fill=\"#1264a3\"").count(), 2);
    assert_eq!(report.html.matches("r=\"3\" fill=\"#cc5500\"").count(), 2);
    assert!(
        report
            .html
            .contains("<td>Reference</td><td>0</td><td>10</td><td>10</td><td>10</td><td>42</td>")
    );
    assert!(
        report.html.contains(
            "<td>Target</td><td>0</td><td>110</td><td>Unknown</td><td>10</td><td>42</td>"
        )
    );
    std::fs::write("target/alignment-singleton-review.html", &report.html).unwrap();
    lib.apply_alignment_candidate(&report.html, &report.digest, &base::control())
        .unwrap();
}

#[test]
fn preview_apply_exact_rows_and_snapshot() {
    let (dir, lib, robot) = common::setup();
    let a = dir.path().join("reference.wpilog");
    fixture::numeric(&a, 0);
    let reference = base::import(
        &lib,
        &a,
        &robot,
        ImportDestination::CreateSession {
            label: "Candidate".into(),
        },
    );
    let session = rows(&lib, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let b = dir.path().join("target.wpilog");
    fixture::numeric(&b, 100);
    let target = base::import(
        &lib,
        &b,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let mut request = CandidateRequest {
        session,
        source: target.clone(),
        segment: 0,
        field: base::declaration(&lib, &target, "speed"),
        reference_source: reference.clone(),
        reference_segment: 0,
        reference_field: base::declaration(&lib, &reference, "speed"),
        proposal: Proposal::ManualOffset { offset_us: -100 },
    };
    let sql = format!(
        "SELECT a.session_time_us,g.method,g.uncertainty_us FROM lake.signals.\"Test\" a JOIN catalog.alignments g ON g.source_id='{target}' AND g.segment_id=a.segment_id WHERE a.source_key='{}' ORDER BY a.source_time_us",
        base::source_key(&lib, &target)
    );
    let held = lib.snapshot(&base::control()).unwrap();
    let old = held
        .execute(&sql, Default::default(), &base::control())
        .unwrap()
        .rows;
    let raw =
        format!("SELECT * FROM lake.raw.robot_{robot} ORDER BY _hs_source_id,_hs_source_sequence");
    let before = rows(&lib, &raw);
    let revision = rows(&lib, "SELECT * FROM catalog.library");
    let report = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    std::fs::write("target/alignment-candidate-review.html", &report.html).unwrap();
    assert_eq!(report.offset_us, -100);
    assert!(report.html.contains("Before"));
    assert_eq!(revision, rows(&lib, "SELECT * FROM catalog.library"));
    assert!(
        lib.apply_alignment_candidate(&report.html, "bad", &base::control())
            .is_err()
    );
    assert!(
        lib.apply_alignment_candidate(
            &report.html.replace("Before", "Edited"),
            &report.digest,
            &base::control()
        )
        .is_err()
    );
    lib.apply_alignment_candidate(&report.html, &report.digest, &base::control())
        .unwrap();
    assert_eq!(
        rows(&lib, &sql),
        json!([
            ["10", "manual_offset", null],
            ["20", "manual_offset", null],
            ["30", "manual_offset", null],
            ["40", "manual_offset", null],
            ["50", "manual_offset", null],
            ["60", "manual_offset", null]
        ])
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_array().unwrap().clone())
        .collect::<Vec<_>>()
    );
    assert_eq!(before, rows(&lib, &raw));
    assert_eq!(
        old,
        held.execute(&sql, Default::default(), &base::control())
            .unwrap()
            .rows
    );
    assert_eq!(
        lib.apply_alignment_candidate(&report.html, &report.digest, &base::control())
            .unwrap_err()
            .code,
        "stale_candidate"
    );
    request.proposal = Proposal::ManualEvent {
        reference_time_us: 30,
        target_time_us: 130,
    };
    assert_eq!(
        lib.preview_alignment_candidate(&request, &base::control())
            .unwrap()
            .offset_us,
        -100
    );
    let before_mapping = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    lib.create_signal(
        &robot,
        &hawk_scope::core::mappings::SignalInput {
            name: "shared_speed".into(),
            field_ids: vec![request.field.clone(), request.reference_field.clone()],
            ..Default::default()
        },
        &base::control(),
    )
    .unwrap();
    assert_eq!(
        lib.apply_alignment_candidate(
            &before_mapping.html,
            &before_mapping.digest,
            &base::control()
        )
        .unwrap_err()
        .code,
        "stale_candidate"
    );
    request.proposal = Proposal::Correlation {
        min_offset_us: -130,
        max_offset_us: -70,
        step_us: 10,
    };
    let correlation = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    assert_eq!(correlation.offset_us, -100);
    lib.apply_alignment_candidate(&correlation.html, &correlation.digest, &base::control())
        .unwrap();
    assert_eq!(
        rows(&lib, &sql)[0],
        json!(["10", "correlation", null])
            .as_array()
            .unwrap()
            .clone()
    );
    let speed = base::field(&lib, &request.source, "speed");
    assert_eq!(speed, base::field(&lib, &request.reference_source, "speed"));
    for (source, declaration) in [
        (&request.source, &request.field),
        (&request.reference_source, &request.reference_field),
    ] {
        // Each epoch logs speed, so every value originates at its own row.
        let _ = declaration;
        let actual = rows(
            &lib,
            &format!(
                "SELECT speed,speed_origin_time_us=source_time_us FROM lake.signals.\"Test\" WHERE source_key='{}' ORDER BY source_time_us",
                base::source_key(&lib, source)
            ),
        );
        let expected: Vec<_> = [0.0, 3.0, -1.0, 7.0, 2.0, 5.0]
            .into_iter()
            .map(|value| vec![json!(value), json!(true)])
            .collect();
        assert_eq!(actual, expected);
    }
    let placement = rows(
        &lib,
        "SELECT * FROM catalog.alignments ORDER BY source_id,segment_id",
    );
    let before_import = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    let extra = dir.path().join("extra.wpilog");
    fixture::numeric(&extra, 200);
    base::import(
        &lib,
        &extra,
        &robot,
        ImportDestination::AttachSession {
            session_id: request.session.clone(),
        },
    );
    assert_eq!(
        lib.apply_alignment_candidate(&before_import.html, &before_import.digest, &base::control())
            .unwrap_err()
            .code,
        "stale_candidate"
    );
    assert_eq!(rows(&lib, &sql)[0][1], "correlation");
    lib.regenerate(&target, &base::control()).unwrap();
    assert_eq!(rows(&lib, &sql)[0][1], "correlation");
    let recovery = tempfile::tempdir().unwrap();
    let archive = recovery.path().join("archive");
    let restored = recovery.path().join("restored");
    lib.backup(&archive, &base::control()).unwrap();
    Library::restore(&archive, &restored, &base::control()).unwrap();
    let restored = Library::open(&restored).unwrap();
    assert_eq!(rows(&restored, &sql), rows(&lib, &sql));
    let before_reset = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    let revision = lib
        .snapshot(&base::control())
        .unwrap()
        .snapshot_id
        .parse()
        .unwrap();
    lib.establish_alignment(&request.session, None, revision, &base::control())
        .unwrap();
    assert!(rows(&lib, &sql)[0][0].is_null());
    assert_eq!(
        lib.apply_alignment_candidate(&before_reset.html, &before_reset.digest, &base::control())
            .unwrap_err()
            .code,
        "stale_candidate"
    );
    let before_reference = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    let revision = lib
        .snapshot(&base::control())
        .unwrap()
        .snapshot_id
        .parse()
        .unwrap();
    lib.establish_alignment(
        &request.session,
        Some((&target, 0)),
        revision,
        &base::control(),
    )
    .unwrap();
    assert_eq!(
        lib.apply_alignment_candidate(
            &before_reference.html,
            &before_reference.digest,
            &base::control()
        )
        .unwrap_err()
        .code,
        "stale_candidate"
    );
    assert!(!placement.is_empty());
}

#[test]
fn invalid_stale_cancelled_and_wrong_library_are_atomic() {
    let (dir, lib, robot) = common::setup();
    let mut request = fixture::candidate_requests(&lib, dir.path(), &robot).remove(0);
    let before = rows(
        &lib,
        "SELECT * FROM catalog.alignments ORDER BY source_id,segment_id",
    );
    let report = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    let other = tempfile::tempdir().unwrap();
    let other = Library::open(other.path()).unwrap();
    assert!(
        other
            .apply_alignment_candidate(&report.html, &report.digest, &base::control())
            .is_err()
    );
    let cancelled = base::control();
    cancelled.cancel();
    assert!(
        lib.preview_alignment_candidate(&request, &cancelled)
            .is_err()
    );
    assert!(
        lib.apply_alignment_candidate(&report.html, &report.digest, &cancelled)
            .is_err()
    );
    for proposal in [
        Proposal::ManualOffset {
            offset_us: i64::MAX,
        },
        Proposal::ManualEvent {
            reference_time_us: 999,
            target_time_us: 110,
        },
        Proposal::Correlation {
            min_offset_us: -100,
            max_offset_us: 100,
            step_us: 0,
        },
        Proposal::Correlation {
            min_offset_us: i64::MIN,
            max_offset_us: i64::MAX,
            step_us: 1,
        },
        Proposal::Correlation {
            min_offset_us: 100,
            max_offset_us: 0,
            step_us: 1,
        },
        Proposal::Correlation {
            min_offset_us: 0,
            max_offset_us: 10000,
            step_us: 1,
        },
    ] {
        request.proposal = proposal;
        assert!(
            lib.preview_alignment_candidate(&request, &base::control())
                .is_err()
        );
    }
    request.proposal = Proposal::ManualOffset { offset_us: -100 };
    request.field = "missing".into();
    assert!(
        lib.preview_alignment_candidate(&request, &base::control())
            .is_err()
    );
    assert_eq!(
        before,
        rows(
            &lib,
            "SELECT * FROM catalog.alignments ORDER BY source_id,segment_id"
        )
    );
    // Even an unrelated catalog mutation invalidates the starting review snapshot.
    lib.create_robot("Changed", 2026, None, &base::control())
        .unwrap();
    assert_eq!(
        lib.apply_alignment_candidate(&report.html, &report.digest, &base::control())
            .unwrap_err()
            .code,
        "stale_candidate"
    );
    assert_eq!(
        before,
        rows(
            &lib,
            "SELECT * FROM catalog.alignments ORDER BY source_id,segment_id"
        )
    );
}

#[test]
fn correlation_rejects_periodic_flat_insufficient_and_nonfinite_samples() {
    let (dir, lib, robot) = common::setup();
    let write = |name: &str, shift: u64, values: &[f64]| {
        let path = dir.path().join(name);
        base::write(
            &path,
            &[("signal", "double")],
            &values
                .iter()
                .enumerate()
                .map(|(i, v)| (1, shift + 10 * (i as u64 + 1), v.to_le_bytes().to_vec()))
                .collect::<Vec<_>>(),
        );
        path
    };
    let path = write(
        "periodic-reference.wpilog",
        0,
        &[0., 1., 0., 1., 0., 1., 0., 1.],
    );
    let reference = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Reject ambiguity".into(),
        },
    );
    let session = rows(&lib, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let reference_field = base::declaration(&lib, &reference, "signal");
    let mut requests = Vec::new();
    for (index, values) in [
        vec![0., 1., 0., 1., 0., 1., 0., 1.],
        vec![1.; 8],
        vec![0., 1., 3.],
        vec![0., 1., f64::NAN, 2.],
    ]
    .iter()
    .enumerate()
    {
        let path = write(&format!("bad-{index}.wpilog"), 100, values);
        let source = base::import(
            &lib,
            &path,
            &robot,
            ImportDestination::AttachSession {
                session_id: session.clone(),
            },
        );
        requests.push(CandidateRequest {
            session: session.clone(),
            field: base::declaration(&lib, &source, "signal"),
            source,
            segment: 0,
            reference_source: reference.clone(),
            reference_segment: 0,
            reference_field: reference_field.clone(),
            proposal: Proposal::Correlation {
                min_offset_us: -120,
                max_offset_us: -80,
                step_us: 10,
            },
        });
    }
    lib.create_signal(
        &robot,
        &hawk_scope::core::mappings::SignalInput {
            name: "periodic".into(),
            field_ids: std::iter::once(reference_field)
                .chain(requests.iter().map(|r| r.field.clone()))
                .collect(),
            ..Default::default()
        },
        &base::control(),
    )
    .unwrap();
    for (index, request) in requests.iter().enumerate() {
        assert!(
            lib.preview_alignment_candidate(request, &base::control())
                .is_err(),
            "case {index}"
        );
    }
}

#[test]
fn corrected_reset_segment_keeps_empty_local_history() {
    let (dir, lib, robot) = common::setup();
    let path = dir.path().join("reference.wpilog");
    fixture::numeric(&path, 0);
    let reference = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "Reset".into(),
        },
    );
    let session = rows(&lib, "SELECT id FROM catalog.sessions")[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let path = dir.path().join("reset.wpilog");
    base::integers(&path, &[(1, 100, 7), (2, 110, 8), (2, 10, 9), (1, 20, 10)]);
    let source = base::import(
        &lib,
        &path,
        &robot,
        ImportDestination::AttachSession {
            session_id: session.clone(),
        },
    );
    let request = CandidateRequest {
        session,
        source: source.clone(),
        segment: 1,
        field: base::declaration(&lib, &source, "y"),
        reference_source: reference.clone(),
        reference_segment: 0,
        reference_field: base::declaration(&lib, &reference, "speed"),
        proposal: Proposal::ManualOffset { offset_us: 0 },
    };
    let report = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap();
    lib.apply_alignment_candidate(&report.html, &report.digest, &base::control())
        .unwrap();
    assert_eq!(
        serde_json::json!(rows(
            &lib,
            &format!(
                "SELECT segment_id,source_time_us,session_time_us,x,y,x_origin_time_us,y_origin_time_us FROM lake.signals.\"Test\" WHERE source_key='{}' ORDER BY segment_id,source_time_us",
                base::source_key(&lib, &source)
            )
        )),
        json!([
            ["0", "100", null, "7", null, "100", null],
            ["0", "110", null, "7", "8", "100", "110"],
            ["1", "10", "10", null, "9", null, "10"],
            ["1", "20", "20", "10", "9", "20", "10"]
        ])
    );
}

#[test]
fn correlation_rejects_finite_samples_with_overflowed_variance() {
    let (dir, lib, robot) = common::setup();
    let mut sources = Vec::new();
    let mut session = String::new();
    for (index, values) in [[-1., 0., 1., 2.], [-1e200f64, 0., 1e200, 2e200]]
        .into_iter()
        .enumerate()
    {
        let path = dir.path().join(format!("variance-{index}.wpilog"));
        base::write(
            &path,
            &[("signal", "double")],
            &values
                .into_iter()
                .enumerate()
                .map(|(i, value)| (1, (i as u64 + 1) * 10, value.to_le_bytes().to_vec()))
                .collect::<Vec<_>>(),
        );
        let destination = if index == 0 {
            ImportDestination::CreateSession {
                label: "Variance overflow".into(),
            }
        } else {
            ImportDestination::AttachSession {
                session_id: session.clone(),
            }
        };
        sources.push(base::import(&lib, &path, &robot, destination));
        if index == 0 {
            session = rows(&lib, "SELECT id FROM catalog.sessions")[0][0]
                .as_str()
                .unwrap()
                .to_owned();
        }
    }
    let fields = sources
        .iter()
        .map(|s| base::declaration(&lib, s, "signal"))
        .collect::<Vec<_>>();
    lib.create_signal(
        &robot,
        &hawk_scope::core::mappings::SignalInput {
            name: "overflow".into(),
            field_ids: fields.clone(),
            ..Default::default()
        },
        &base::control(),
    )
    .unwrap();
    let request = CandidateRequest {
        session,
        source: sources[1].clone(),
        segment: 0,
        field: fields[1].clone(),
        reference_source: sources[0].clone(),
        reference_segment: 0,
        reference_field: fields[0].clone(),
        proposal: Proposal::Correlation {
            min_offset_us: 0,
            max_offset_us: 0,
            step_us: 1,
        },
    };
    let error = lib
        .preview_alignment_candidate(&request, &base::control())
        .unwrap_err();
    assert_eq!(error.code, "invalid_candidate");
    assert_eq!(
        error.message,
        "No sufficient finite varying overlap in the lag range"
    );
}
