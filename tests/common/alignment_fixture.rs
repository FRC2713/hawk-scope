#![allow(dead_code)]
use super::interpretation_fixture::write;
use std::path::Path;
pub fn anchors(path: &Path, shift: u64, disagreement: i64, valid: bool) {
    write(
        path,
        &[
            ("/SystemStats/SystemTimeValid", "boolean"),
            ("/SystemStats/EpochTimeMicros", "int64"),
            ("x", "int64"),
        ],
        &[
            (1, 10 + shift, vec![u8::from(valid)]),
            (2, 11 + shift, (1000011i64).to_le_bytes().to_vec()),
            (3, 15 + shift, 42i64.to_le_bytes().to_vec()),
            (
                2,
                20 + shift,
                (1000020i64 + disagreement).to_le_bytes().to_vec(),
            ),
            (3, 30 + shift, 43i64.to_le_bytes().to_vec()),
        ],
    );
}
pub fn transitions(path: &Path, times: &[u64]) {
    write(
        path,
        &[("/DriverStation/Enabled", "boolean")],
        &times
            .iter()
            .enumerate()
            .map(|(i, t)| (1, *t, vec![(i % 2) as u8]))
            .collect::<Vec<_>>(),
    );
}

/// The same literal oracle is exercised through CLI output and the rendered SQL runner.
pub struct AdapterCase {
    pub session: String,
    pub sql: String,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub status: &'static str,
}

pub fn adapter_cases(
    library: &super::interpretation_core::Library,
    directory: &Path,
    robot: &str,
    session: &str,
    reference: &str,
    target: &str,
) -> Vec<AdapterCase> {
    use super::interpretation_core::import::ImportDestination;
    use super::interpretation_fixture as b;
    use serde_json::{Value, json};
    let project = |source: &str, field: &str| {
        format!(
            "SELECT _hs_source_sequence,_hs_session_time_us,_hs_offset_us,_hs_alignment_method,_hs_residual_us,{field},{field}_origin_field_id,{field}_origin_source_id,{field}_origin_sequence,{field}_origin_time_us,{field}_origin_session_time_us FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{source}' ORDER BY _hs_source_sequence"
        )
    };
    let rows = |value: Value| serde_json::from_value::<Vec<Vec<Value>>>(value).unwrap();
    let x = b::field(library, target, "x");
    let field_id = b::declaration(library, target, "x");
    let mut cases = vec![AdapterCase {
        session: session.into(),
        sql: project(target, &x),
        status: "Clock anchors",
        rows: rows(json!([
            [
                "0",
                "10",
                "-100",
                "clock_anchor",
                "0",
                null,
                null,
                null,
                null,
                null,
                null
            ],
            [
                "1",
                "11",
                "-100",
                "clock_anchor",
                "0",
                null,
                null,
                null,
                null,
                null,
                null
            ],
            [
                "2",
                "15",
                "-100",
                "clock_anchor",
                "0",
                "42",
                field_id,
                target,
                "2",
                "115",
                "15"
            ],
            [
                "3",
                "20",
                "-100",
                "clock_anchor",
                "0",
                null,
                null,
                null,
                null,
                null,
                null
            ],
            [
                "4",
                "30",
                "-100",
                "clock_anchor",
                "0",
                "43",
                field_id,
                target,
                "4",
                "130",
                "30"
            ]
        ])),
    }];
    let path = directory.join("alignment-adapter-rejected-one-microsecond.wpilog");
    anchors(&path, 200, 1, true);
    let rejected = b::import(
        library,
        &path,
        robot,
        ImportDestination::AttachSession {
            session_id: session.into(),
        },
    );
    let x = b::field(library, &rejected, "x");
    let field_id = b::declaration(library, &rejected, "x");
    cases.push(AdapterCase {
        session: session.into(),
        sql: project(&rejected, &x),
        status: "Unknown alignment: Conflicting clock anchors",
        rows: rows(json!([
            [
                "0", null, null, null, null, null, null, null, null, null, null
            ],
            [
                "1", null, null, null, null, null, null, null, null, null, null
            ],
            [
                "2", null, null, null, null, "42", field_id, rejected, "2", "215", null
            ],
            [
                "3", null, null, null, null, "42", field_id, rejected, "2", "215", null
            ],
            [
                "4", null, null, null, null, "43", field_id, rejected, "4", "230", null
            ]
        ])),
    });
    let path = directory.join("alignment-adapter-staggered-overlap.wpilog");
    write(
        &path,
        &[
            ("/SystemStats/SystemTimeValid", "boolean"),
            ("/SystemStats/EpochTimeMicros", "int64"),
            ("value", "int64"),
        ],
        &[
            (1, 313, vec![1]),
            (2, 314, 1000014i64.to_le_bytes().to_vec()),
            (3, 316, 7i64.to_le_bytes().to_vec()),
            (3, 316, 8i64.to_le_bytes().to_vec()),
            (2, 320, 1000020i64.to_le_bytes().to_vec()),
            (2, 325, 1000025i64.to_le_bytes().to_vec()),
        ],
    );
    let overlap = b::import(
        library,
        &path,
        robot,
        ImportDestination::AttachSession {
            session_id: session.into(),
        },
    );
    let x = b::field(library, &overlap, "value");
    let field_id = b::declaration(library, &overlap, "value");
    cases.push(AdapterCase {
        session: session.into(),
        sql: project(reference, &x),
        status: "Clock anchors",
        rows: rows(json!([
            [
                "0",
                "10",
                "0",
                "source_reference",
                null,
                null,
                null,
                null,
                null,
                null,
                null
            ],
            [
                "1",
                "11",
                "0",
                "source_reference",
                null,
                null,
                null,
                null,
                null,
                null,
                null
            ],
            [
                "2",
                "15",
                "0",
                "source_reference",
                null,
                null,
                null,
                null,
                null,
                null,
                null
            ],
            [
                "3",
                "20",
                "0",
                "source_reference",
                null,
                "8",
                field_id,
                overlap,
                "3",
                "316",
                "16"
            ],
            [
                "4",
                "30",
                "0",
                "source_reference",
                null,
                null,
                null,
                null,
                null,
                null,
                null
            ]
        ])),
    });
    let path = directory.join("alignment-adapter-transition-reference.wpilog");
    transitions(&path, &[0, 10, 25, 50]);
    let edge_reference = b::import(
        library,
        &path,
        robot,
        ImportDestination::CreateSession {
            label: "Adapter transitions".into(),
        },
    );
    let edge_session = library.query(&format!("SELECT r.session_id FROM catalog.recordings r JOIN catalog.sources s ON s.recording_id=r.id WHERE s.id='{edge_reference}'"), Default::default(), &b::control()).unwrap().rows[0][0].as_str().unwrap().to_owned();
    let path = directory.join("alignment-adapter-transition-target.wpilog");
    transitions(&path, &[100, 110, 125, 150]);
    let edge = b::import(
        library,
        &path,
        robot,
        ImportDestination::AttachSession {
            session_id: edge_session.clone(),
        },
    );
    let x = b::field(library, &edge, "/DriverStation/Enabled");
    let field_id = b::declaration(library, &edge, "/DriverStation/Enabled");
    cases.push(AdapterCase {
        session: edge_session,
        sql: project(&edge, &x),
        status: "Repeated transitions",
        rows: rows(json!([
            [
                "0",
                "0",
                "-100",
                "state_transitions",
                "0",
                false,
                field_id,
                edge,
                "0",
                "100",
                "0"
            ],
            [
                "1",
                "10",
                "-100",
                "state_transitions",
                "0",
                true,
                field_id,
                edge,
                "1",
                "110",
                "10"
            ],
            [
                "2",
                "25",
                "-100",
                "state_transitions",
                "0",
                false,
                field_id,
                edge,
                "2",
                "125",
                "25"
            ],
            [
                "3",
                "50",
                "-100",
                "state_transitions",
                "0",
                true,
                field_id,
                edge,
                "3",
                "150",
                "50"
            ]
        ])),
    });
    cases
}

/// Tiny irregular numeric signal: its unique exact placement is -100 us.
pub fn numeric(path: &Path, shift: u64) {
    write(
        path,
        &[("speed", "double")],
        &[
            (10, 0.0f64),
            (20, 3.0),
            (30, -1.0),
            (40, 7.0),
            (50, 2.0),
            (60, 5.0),
        ]
        .map(|(t, v)| (1, t + shift, v.to_le_bytes().to_vec())),
    );
}

pub fn candidate_requests(
    library: &super::interpretation_core::Library,
    directory: &Path,
    robot: &str,
) -> Vec<super::interpretation_core::alignment_candidates::CandidateRequest> {
    use super::interpretation_core::{
        alignment_candidates::*, import::ImportDestination, mappings::SignalInput,
    };
    use super::interpretation_fixture as b;
    let path = directory.join("candidate-reference.wpilog");
    numeric(&path, 0);
    let reference = b::import(
        library,
        &path,
        robot,
        ImportDestination::CreateSession {
            label: "Corrections".into(),
        },
    );
    let session=library.query(&format!("SELECT r.session_id FROM catalog.recordings r JOIN catalog.sources s ON s.recording_id=r.id WHERE s.id='{reference}'"),Default::default(),&b::control()).unwrap().rows[0][0].as_str().unwrap().to_owned();
    let reference_field = b::declaration(library, &reference, "speed");
    let mut requests = Vec::new();
    for (index, proposal) in [
        Proposal::ManualOffset { offset_us: -100 },
        Proposal::ManualEvent {
            reference_time_us: 30,
            target_time_us: 230,
        },
        Proposal::Correlation {
            min_offset_us: -330,
            max_offset_us: -270,
            step_us: 10,
        },
    ]
    .into_iter()
    .enumerate()
    {
        let path = directory.join(format!("candidate-target-{index}.wpilog"));
        numeric(&path, 100 * (index as u64 + 1));
        let source = b::import(
            library,
            &path,
            robot,
            ImportDestination::AttachSession {
                session_id: session.clone(),
            },
        );
        let field = b::declaration(library, &source, "speed");
        requests.push(CandidateRequest {
            session: session.clone(),
            source,
            segment: 0,
            field,
            reference_source: reference.clone(),
            reference_segment: 0,
            reference_field: reference_field.clone(),
            proposal,
        });
    }
    library
        .create_signal(
            robot,
            &SignalInput {
                name: "candidate_speed".into(),
                field_ids: std::iter::once(reference_field)
                    .chain(requests.iter().map(|r| r.field.clone()))
                    .collect(),
                ..Default::default()
            },
            &b::control(),
        )
        .unwrap();
    requests
}
