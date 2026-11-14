#![allow(dead_code)]
use super::{interpretation_core as core, interpretation_fixture as base};
use core::{
    Library,
    alignment_candidates::{CandidateRequest, Proposal},
    import::ImportDestination,
    mappings::{Signal, SignalInput},
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

// Independent literal observations/oracles, shared by core and both adapters.
pub struct Fixture {
    pub robot: String,
    pub session: String,
    pub sources: Vec<String>,
    pub recordings: Vec<String>,
    pub x: Vec<String>,
    pub y: Vec<String>,
    pub signal: Signal,
    pub extra: PathBuf,
}
impl Fixture {
    pub fn new(lib: &Library, directory: &Path, robot: &str) -> Self {
        let mut sources = Vec::new();
        let mut session = String::new();
        for (name, observations) in [
            ("consistent-reference.wpilog", vec![(1, 10, 1), (2, 20, 2)]),
            ("consistent-target.wpilog", vec![(1, 110, 3), (2, 120, 4)]),
        ] {
            let path = directory.join(name);
            base::integers(&path, &observations);
            let destination = if sources.is_empty() {
                ImportDestination::CreateSession {
                    label: "Consistency".into(),
                }
            } else {
                ImportDestination::AttachSession {
                    session_id: session.clone(),
                }
            };
            sources.push(base::import(lib, &path, robot, destination));
            session = lib
                .query(
                    "SELECT id FROM catalog.sessions",
                    Default::default(),
                    &base::control(),
                )
                .unwrap()
                .rows[0][0]
                .as_str()
                .unwrap()
                .into();
        }
        let x = sources
            .iter()
            .map(|s| base::field(lib, s, "x")[2..].to_owned())
            .collect::<Vec<_>>();
        let y = sources
            .iter()
            .map(|s| base::field(lib, s, "y")[2..].to_owned())
            .collect::<Vec<_>>();
        let signal = lib
            .create_signal(
                robot,
                &SignalInput {
                    name: "speed".into(),
                    aliases: vec!["old_speed".into()],
                    field_ids: x.clone(),
                    assert_equivalent: true,
                },
                &base::control(),
            )
            .unwrap();
        let extra = directory.join("consistent-extra.wpilog");
        base::write(
            &extra,
            &[("x", "int64"), ("y", "int64"), ("added", "int64")],
            &[
                (1, 210, 9i64.to_le_bytes().to_vec()),
                (2, 220, 10i64.to_le_bytes().to_vec()),
            ],
        );
        let recordings = sources.iter().map(|s| Self::recording(lib, s)).collect();
        Self {
            robot: robot.into(),
            session,
            sources,
            recordings,
            x,
            y,
            signal,
            extra,
        }
    }
    fn recording(lib: &Library, source: &str) -> String {
        lib.query(
            &format!("SELECT recording_id FROM catalog.sources WHERE id='{source}'"),
            Default::default(),
            &base::control(),
        )
        .unwrap()
        .rows[0][0]
            .as_str()
            .unwrap()
            .into()
    }
    pub fn sql(&self) -> String {
        format!(
            "SELECT _hs_robot_id,_hs_session_id,_hs_recording_id,_hs_source_id,_hs_source_sequence,_hs_source_time_us,_hs_session_time_us,_hs_alignment_method,_hs_uncertainty_us,speed,speed_origin_field_id,speed_origin_source_id,speed_origin_sequence,speed_origin_time_us,speed_origin_session_time_us FROM memory.analytical.robot_{} ORDER BY _hs_source_time_us,_hs_source_sequence",
            self.robot
        )
    }
    pub fn expected(&self, changed: bool) -> Vec<Vec<Value>> {
        let mut result = Vec::new();
        // Per-source literals: raw time, value, aligned time and origin.
        let rows = if changed {
            vec![
                json!([
                    ["0", "10", "10", "source_reference", null, null, null, null],
                    ["1", "20", "20", "source_reference", "2", "1", "20", "20"]
                ]),
                json!([
                    ["0", "110", "10", "manual_offset", null, null, null, null],
                    ["1", "120", "20", "manual_offset", "4", "1", "120", "20"]
                ]),
                json!([
                    ["0", "210", null, null, null, null, null, null],
                    ["1", "220", null, null, "10", "1", "220", null]
                ]),
            ]
        } else {
            vec![
                json!([
                    ["0", "10", "10", "source_reference", "1", "0", "10", "10"],
                    ["1", "20", "20", "source_reference", "1", "0", "10", "10"]
                ]),
                json!([
                    ["0", "110", null, null, "3", "0", "110", null],
                    ["1", "120", null, null, "3", "0", "110", null]
                ]),
            ]
        };
        for (i, rows) in rows.iter().enumerate() {
            for row in rows.as_array().unwrap() {
                let present = !row[4].is_null();
                result.push(vec![
                    json!(self.robot),
                    json!(self.session),
                    json!(self.recordings[i]),
                    json!(self.sources[i]),
                    row[0].clone(),
                    row[1].clone(),
                    row[2].clone(),
                    row[3].clone(),
                    Value::Null,
                    row[4].clone(),
                    if present {
                        json!(if changed { &self.y[i] } else { &self.x[i] })
                    } else {
                        Value::Null
                    },
                    if present {
                        json!(self.sources[i])
                    } else {
                        Value::Null
                    },
                    row[5].clone(),
                    row[6].clone(),
                    row[7].clone(),
                ]);
            }
        }
        result
    }
    pub fn request(&self) -> CandidateRequest {
        CandidateRequest {
            session: self.session.clone(),
            source: self.sources[1].clone(),
            segment: 0,
            field: self.x[1].clone(),
            reference_source: self.sources[0].clone(),
            reference_segment: 0,
            reference_field: self.x[0].clone(),
            proposal: Proposal::ManualOffset { offset_us: -100 },
        }
    }
    pub fn publish(&mut self, lib: &Library) {
        let source = base::import(
            lib,
            &self.extra,
            &self.robot,
            ImportDestination::AttachSession {
                session_id: self.session.clone(),
            },
        );
        self.finish_publication(lib, source);
    }
    pub fn finish_publication(&mut self, lib: &Library, source: String) {
        self.recordings.push(Self::recording(lib, &source));
        self.x.push(base::field(lib, &source, "x")[2..].into());
        self.y.push(base::field(lib, &source, "y")[2..].into());
        self.sources.push(source);
        lib.update_signal(
            &self.robot,
            &self.signal.id,
            self.signal.revision,
            &self.changed_input(),
            &base::control(),
        )
        .unwrap();
        let report = lib
            .preview_alignment_candidate(&self.request(), &base::control())
            .unwrap();
        lib.apply_alignment_candidate(&report.html, &report.digest, &base::control())
            .unwrap();
    }
    pub fn changed_input(&self) -> SignalInput {
        SignalInput {
            name: "speed".into(),
            aliases: vec!["new_speed".into()],
            field_ids: self.y.clone(),
            assert_equivalent: true,
        }
    }
    pub fn assert_rejected_writes(&self, lib: &Library) {
        let before = lib
            .query(&self.sql(), Default::default(), &base::control())
            .unwrap();
        assert_eq!(
            lib.update_signal(
                &self.robot,
                &self.signal.id,
                self.signal.revision,
                &self.changed_input(),
                &base::control()
            )
            .unwrap_err()
            .code,
            "stale_revision"
        );
        assert_eq!(
            lib.establish_alignment(&self.session, None, 0, &base::control())
                .unwrap_err()
                .code,
            "stale_revision"
        );
        let report = lib
            .preview_alignment_candidate(&self.request(), &base::control())
            .unwrap();
        let cancelled = base::control();
        cancelled.cancel();
        assert_eq!(
            lib.apply_alignment_candidate(&report.html, &report.digest, &cancelled)
                .unwrap_err()
                .code,
            "cancelled"
        );
        assert_eq!(
            lib.update_signal(
                &self.robot,
                &self.signal.id,
                self.signal.revision + 1,
                &self.changed_input(),
                &cancelled
            )
            .unwrap_err()
            .code,
            "cancelled"
        );
        let after = lib
            .query(&self.sql(), Default::default(), &base::control())
            .unwrap();
        assert_eq!(before.rows, after.rows);
        assert_eq!(before.snapshot_id, after.snapshot_id);
    }
}
