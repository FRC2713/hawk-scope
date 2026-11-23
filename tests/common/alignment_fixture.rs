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
/// A clock step after startup: two agreeing anchors, then one 500 ms later 20 s on.
pub fn stepped_anchors(path: &Path, shift: u64) {
    write(
        path,
        &[
            ("/SystemStats/SystemTimeValid", "boolean"),
            ("/SystemStats/EpochTimeMicros", "int64"),
            ("x", "int64"),
        ],
        &[
            (1, 10 + shift, vec![1]),
            (2, 11 + shift, (1000011i64).to_le_bytes().to_vec()),
            (3, 15 + shift, 42i64.to_le_bytes().to_vec()),
            (2, 20 + shift, (1000020i64).to_le_bytes().to_vec()),
            (3, 30 + shift, 43i64.to_le_bytes().to_vec()),
            (2, 20_000_011 + shift, 21_500_011i64.to_le_bytes().to_vec()),
        ],
    );
}
/// Enable states alternating from disabled, one per time, in whole seconds. Like a real log, it
/// keeps recording 5 s past the last change.
pub fn transitions(path: &Path, seconds: &[u64]) {
    let last = seconds.len().saturating_sub(1);
    write(
        path,
        &[("/DriverStation/Enabled", "boolean")],
        &seconds
            .iter()
            .chain(seconds.last().map(|t| t + 5).as_ref())
            .enumerate()
            .map(|(i, t)| (1, *t * 1_000_000, vec![(i.min(last) % 2) as u8]))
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
    let name = b::robot_name(library, robot);
    let project = |source: &str, field: &str| {
        let column = field.replace('"', "\"\"");
        format!(
            "SELECT source_time_us,session_time_us,\"{column}\",\"{column}_origin_time_us\" FROM lake.signals.\"{}\" WHERE source_key='{}' ORDER BY source_time_us",
            name.replace('"', "\"\""),
            b::source_key(library, source)
        )
    };
    let rows = |value: Value| serde_json::from_value::<Vec<Vec<Value>>>(value).unwrap();
    let mut cases = vec![AdapterCase {
        session: session.into(),
        sql: project(target, "x"),
        status: "Clock anchors",
        rows: rows(json!([
            ["110", "10", null, null],
            ["111", "11", null, null],
            ["115", "15", "42", "115"],
            ["120", "20", "42", "115"],
            ["130", "30", "43", "130"]
        ])),
    }];
    let path = directory.join("alignment-adapter-rejected-clock-step.wpilog");
    stepped_anchors(&path, 200);
    let rejected = b::import(
        library,
        &path,
        robot,
        ImportDestination::AttachSession {
            session_id: session.into(),
        },
    );
    cases.push(AdapterCase {
        session: session.into(),
        sql: project(&rejected, "x"),
        status: "Unknown alignment: Conflicting clock anchors",
        rows: rows(json!([
            ["210", null, null, null],
            ["211", null, null, null],
            ["215", null, "42", "215"],
            ["220", null, "42", "215"],
            ["230", null, "43", "230"],
            ["20000211", null, "43", "230"]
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
    b::import(
        library,
        &path,
        robot,
        ImportDestination::AttachSession {
            session_id: session.into(),
        },
    );
    // The documented cross-source query: the reference takes the overlapping source's
    // value at aligned 16, only at a later epoch and inside the overlap (13–25).
    let session_key = library
        .query(
            &format!("SELECT session_key FROM discovery.sessions WHERE session_id='{session}'"),
            Default::default(),
            &b::control(),
        )
        .unwrap()
        .rows[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    cases.push(AdapterCase {
        session: session.into(),
        sql: b::cross_source_sql(
            &name,
            &session_key,
            &b::source_key(library, reference),
            "value",
        ),
        status: "Clock anchors",
        rows: rows(json!([
            ["10", "10", null, null],
            ["11", "11", null, null],
            ["15", "15", null, null],
            ["20", "20", "8", "16"],
            ["30", "30", null, null]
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
    cases.push(AdapterCase {
        session: edge_session,
        sql: project(&edge, "/DriverStation/Enabled"),
        status: "Repeated transitions",
        rows: rows(json!([
            ["100000000", "0", false, "100000000"],
            ["110000000", "10000000", true, "110000000"],
            ["125000000", "25000000", false, "125000000"],
            ["150000000", "50000000", true, "150000000"],
            ["155000000", "55000000", true, "155000000"]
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
            field,
            reference_source: reference.clone(),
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
