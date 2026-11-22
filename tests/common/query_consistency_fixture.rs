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
    /// Source keys, in source order.
    pub keys: Vec<String>,
    /// The robot's `signals` view, qualified with `lake.`.
    pub relation: String,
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
            .map(|s| base::declaration(lib, s, "x"))
            .collect::<Vec<_>>();
        let y = sources
            .iter()
            .map(|s| base::declaration(lib, s, "y"))
            .collect::<Vec<_>>();
        let signal = lib
            .create_signal(
                robot,
                &SignalInput {
                    name: "speed".into(),
                    aliases: vec!["old_speed".into()],
                    field_ids: x.clone(),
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
        let keys = sources.iter().map(|s| base::source_key(lib, s)).collect();
        let name = lib
            .query(
                &format!("SELECT preferred FROM catalog.name_bindings WHERE kind='robot' AND entity_id='{robot}'"),
                Default::default(),
                &base::control(),
            )
            .unwrap()
            .rows[0][0]
            .as_str()
            .unwrap()
            .replace('"', "\"\"");
        Self {
            robot: robot.into(),
            session,
            sources,
            recordings,
            keys,
            relation: format!("lake.signals.\"{name}\""),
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
            "SELECT source_key,source_time_us,session_time_us,speed,speed_origin_time_us FROM {} ORDER BY source_time_us,source_key",
            self.relation
        )
    }
    /// Independent literals per source: time, aligned time, filled value and its origin time.
    pub fn expected(&self, changed: bool) -> Vec<Vec<Value>> {
        let rows = if changed {
            vec![
                json!([["10", "10", null, null], ["20", "20", "2", "20"]]),
                json!([["110", "10", null, null], ["120", "20", "4", "120"]]),
                json!([["210", null, null, null], ["220", null, "10", "220"]]),
            ]
        } else {
            vec![
                json!([["10", "10", "1", "10"], ["20", "20", "1", "10"]]),
                json!([["110", null, "3", "110"], ["120", null, "3", "110"]]),
            ]
        };
        let mut result = Vec::new();
        for (i, rows) in rows.iter().enumerate() {
            for row in rows.as_array().unwrap() {
                let mut row = row.as_array().unwrap().clone();
                row.insert(0, json!(self.keys[i]));
                result.push(row);
            }
        }
        // Every source time here is distinct, so time alone orders the rows.
        result.sort_by_key(|row| row[1].as_str().unwrap().parse::<i64>().unwrap());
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
        self.keys.push(base::source_key(lib, &source));
        self.x.push(base::declaration(lib, &source, "x"));
        self.y.push(base::declaration(lib, &source, "y"));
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
