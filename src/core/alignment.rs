//! Conservative, integer-only constant-offset interpretation of explicit clock evidence.
use super::*;
use duckdb::{Connection, OptionalExt, params};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Debug)]
struct Segment {
    source: String,
    id: i64,
    start: i64,
    end: i64,
    // Inclusive source sequence bounds. The views assign rows to segments by them.
    first_sequence: i64,
    last_sequence: i64,
    anchors: Vec<(i64, i64, i64)>, // sequence, source time, epoch minus source
    edges: Vec<(i64, bool)>,
    state: BTreeMap<String, bool>,
    valid: bool,
    contradictory: bool,
}
impl Segment {
    fn epoch(&self) -> Option<i64> {
        if self.contradictory || self.anchors.len() < 2 {
            return None;
        }
        let value = self.anchors[0].2;
        self.anchors.iter().all(|a| a.2 == value).then_some(value)
    }
    fn bad_clock(&self) -> bool {
        self.contradictory
            || self
                .anchors
                .first()
                .is_some_and(|first| self.anchors.iter().any(|a| a.2 != first.2))
    }
}
fn transition_offset(reference: &Segment, target: &Segment, c: &Control) -> Result<Option<i64>> {
    let mut candidates = BTreeSet::new();
    let mut examined = BTreeSet::new();
    for &(a, direction) in &reference.edges {
        for &(b, other) in &target.edges {
            c.check()?;
            if direction != other {
                continue;
            }
            let Some(offset) = a.checked_sub(b) else {
                continue;
            };
            if !examined.insert(offset) {
                continue;
            }
            let Some(start) = target.start.checked_add(offset) else {
                continue;
            };
            let Some(end) = target.end.checked_add(offset) else {
                continue;
            };
            let lo = reference.start.max(start);
            let hi = reference.end.min(end);
            let left: Vec<_> = reference
                .edges
                .iter()
                .copied()
                .filter(|(t, _)| *t > lo && *t <= hi)
                .collect();
            let right: Option<Vec<_>> = target
                .edges
                .iter()
                .map(|(t, d)| t.checked_add(offset).map(|t| (t, *d)))
                .collect();
            let Some(right) = right else {
                continue;
            };
            let right: Vec<_> = right
                .into_iter()
                .filter(|(t, _)| *t > lo && *t <= hi)
                .collect();
            if left.len() >= 3 && left == right {
                candidates.insert(offset);
                if candidates.len() > 1 {
                    return Ok(None);
                }
            }
        }
    }
    Ok((candidates.len() == 1).then(|| *candidates.first().unwrap()))
}
fn segments(conn: &Connection, robot: &str, session: &str, c: &Control) -> Result<Vec<Segment>> {
    let mut statement = conn.prepare(&format!("SELECT t.source_id,t.source_sequence,t.source_time_us,f.id,f.name,f.declared_type,f.metadata,s.decoder,t.value_boolean,t.value_bigint,t.value_varchar FROM telemetry.robot_{robot} t JOIN catalog.sources s ON s.id=t.source_id JOIN catalog.recordings r ON r.id=s.recording_id JOIN catalog.fields f ON f.id=t.field_id WHERE r.session_id=? AND ((s.decoder=? AND s.format_version=256) OR (s.decoder=? AND s.format_version=19)) ORDER BY t.source_id,t.source_sequence"))?;
    let mut rows = statement.query(params![
        session,
        super::import::DECODER,
        super::import::HOOT_DECODER
    ])?;
    let mut output: Vec<Segment> = vec![];
    while let Some(row) = rows.next()? {
        c.check()?;
        let source: String = row.get(0)?;
        let sequence: i64 = row.get(1)?;
        let time: i64 = row.get(2)?;
        let new = output
            .last()
            .is_none_or(|s| s.source != source || time < s.end);
        if new {
            let id = output
                .last()
                .filter(|s| s.source == source)
                .map_or(0, |s| s.id + 1);
            output.push(Segment {
                source,
                id,
                start: time,
                end: time,
                first_sequence: sequence,
                last_sequence: sequence,
                ..Default::default()
            });
        }
        let segment = output.last_mut().unwrap();
        segment.end = time;
        segment.last_sequence = sequence;
        let field: String = row.get(3)?;
        let name: String = row.get(4)?;
        let kind: String = row.get(5)?;
        let decoder: String = row.get(7)?;
        let boolean: Option<bool> = row.get(8)?;
        let integer: Option<i64> = row.get(9)?;
        if decoder == super::import::DECODER {
            if name == "/SystemStats/SystemTimeValid" && kind == "boolean" {
                segment.valid = boolean == Some(true);
            }
            if name == "/SystemStats/EpochTimeMicros" && kind == "int64" && segment.valid {
                if let Some(epoch) = integer.filter(|v| *v > 0).and_then(|v| v.checked_sub(time)) {
                    segment.anchors.push((sequence, time, epoch));
                } else {
                    segment.contradictory = true;
                }
            }
        }
        let state = if decoder == super::import::DECODER
            && name == "/DriverStation/Enabled"
            && kind == "boolean"
        {
            boolean
        } else if decoder == super::import::HOOT_DECODER && kind == "string" {
            let metadata: String = row.get(6)?;
            let metadata: serde_json::Value = serde_json::from_str(&metadata).unwrap_or_default();
            if metadata["source"] == "phoenix_can"
                && metadata["support"] == "full"
                && metadata["raw_id"]
                    .as_u64()
                    .is_some_and(|id| id >> 16 == 1807)
            {
                match row.get::<_, Option<String>>(10)?.as_deref() {
                    Some("Enabled") => Some(true),
                    Some("Disabled") => Some(false),
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };
        if let Some(state) = state {
            if segment
                .state
                .insert(field, state)
                .is_some_and(|old| old != state)
            {
                segment.edges.push((time, state));
            }
        }
    }
    // Multiple Phoenix devices may report the same edge, but never manufacture extra edges.
    for segment in &mut output {
        segment.edges.sort();
        segment.edges.dedup();
        // Opposite edges at one clock tick have no cross-source ordering proof.
        if segment.edges.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            segment.edges.clear();
        }
    }
    Ok(output)
}

pub(crate) fn recompute(conn: &Connection, session: &str, c: &Control) -> Result<()> {
    let robot: String = conn.query_row(
        "SELECT robot_id FROM catalog.sessions WHERE id=?",
        [session],
        |r| r.get(0),
    )?;
    let all = segments(conn, &robot, session, c)?;
    let reference = conn.prepare("SELECT r.source_id,coalesce(a.segment_id,0) FROM catalog.session_references r LEFT JOIN catalog.alignment_settings a ON a.session_id=r.session_id WHERE r.session_id=?")?.query_map([session],|r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let reference = reference
        .first()
        .and_then(|(source, id)| all.iter().find(|s| &s.source == source && s.id == *id));
    conn.execute(
        "DELETE FROM catalog.alignments WHERE session_id=?",
        [session],
    )?;
    conn.execute(
        "DELETE FROM catalog.source_segments WHERE source_id IN (SELECT s.id FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id WHERE r.session_id=?)",
        [session],
    )?;
    // Keys never change, so the views can filter segments by them before reading telemetry.
    let session_key: String = conn
        .query_row(
            "SELECT stable_key FROM catalog.name_bindings WHERE kind='session' AND entity_id=? AND scope=?",
            params![session, robot],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| Error::new("invalid_catalog", "A session has no published name"))?;
    let source_keys: BTreeMap<String, String> = conn
        .prepare("SELECT entity_id,stable_key FROM catalog.name_bindings WHERE kind='source' AND scope=?")?
        .query_map([session], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let mut bounds = conn.appender_to_catalog_and_db("source_segments", "lake", "catalog")?;
    for segment in &all {
        c.check()?;
        let source_key = source_keys
            .get(&segment.source)
            .ok_or_else(|| Error::new("invalid_catalog", "A source has no published name"))?;
        bounds.append_row(params![
            segment.source,
            segment.id,
            segment.start,
            segment.end,
            segment.first_sequence,
            segment.last_sequence,
            session_key,
            source_key
        ])?;
    }
    bounds.flush()?;
    drop(bounds);
    for segment in &all {
        let mut offset = None;
        let mut method = None;
        let mut residual = None;
        let mut warning = "No matching clock evidence";
        if let Some(reference) = reference {
            if segment.source == reference.source && segment.id == reference.id {
                offset = Some(0);
                method = Some("source_reference");
                warning = "";
            } else if segment.bad_clock() || reference.bad_clock() {
                warning = "Conflicting clock anchors";
            } else if let (Some(a), Some(b)) = (reference.epoch(), segment.epoch()) {
                offset = b.checked_sub(a);
                method = offset.map(|_| "clock_anchor");
                residual = offset.map(|_| 0);
                warning = if offset.is_some() {
                    ""
                } else {
                    "Clock offset exceeds supported range"
                };
            } else if let Some(value) = transition_offset(reference, segment, c)? {
                offset = Some(value);
                method = Some("state_transitions");
                residual = Some(0);
                warning = "";
            }
        }
        if offset.is_some_and(|o| {
            segment.start.checked_add(o).is_none() || segment.end.checked_add(o).is_none()
        }) {
            offset = None;
            method = None;
            residual = None;
            warning = "Clock offset exceeds supported range";
        }
        let evidence=json!({"anchors":segment.anchors,"transitions":segment.edges,"contradictory":segment.bad_clock()}).to_string();
        conn.execute(
            "INSERT INTO catalog.alignments VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                session,
                segment.source,
                segment.id,
                segment.start,
                segment.end,
                offset,
                method,
                residual,
                Option::<i64>::None,
                segment.anchors.len() as i64,
                warning,
                evidence
            ],
        )?;
    }
    conn.execute("INSERT INTO catalog.alignment_settings SELECT ?,0,1 WHERE NOT EXISTS (SELECT 1 FROM catalog.alignment_settings WHERE session_id=?)",params![session,session])?;
    Ok(())
}
impl Library {
    /// Recompute or choose a reference segment. The revision is the catalog snapshot ID.
    pub fn establish_alignment(
        &self,
        session: &str,
        reference: Option<(&str, i64)>,
        expected_revision: i64,
        c: &Control,
    ) -> Result<()> {
        let _life = self.lifecycle(c)?;
        let _writer = self.writer(c)?;
        let conn = self.connect(false, c)?;
        let _interrupt = InterruptGuard::start(&conn, c)?;
        conn.execute_batch("BEGIN")?;
        let revision: i64 =
            conn.query_row("SELECT modified_sequence FROM catalog.library", [], |r| {
                r.get(0)
            })?;
        if revision != expected_revision {
            return Err(Error::new(
                "stale_revision",
                "Catalog changed. Refresh before changing alignment",
            ));
        }
        let owners: Vec<String> = conn
            .prepare("SELECT robot_id FROM catalog.sessions WHERE id=?")?
            .query_map([session], |r| r.get(0))?
            .collect::<std::result::Result<_, _>>()?;
        let Some(robot) = owners.first() else {
            return Err(Error::new("missing_entity", "Session does not exist"));
        };
        if let Some((source, segment)) = reference {
            if !segments(&conn, robot, session, c)?
                .iter()
                .any(|s| s.source == source && s.id == segment)
            {
                return Err(Error::new(
                    "invalid_reference",
                    "Choose a supported source segment in this session",
                ));
            }
            conn.execute(
                "DELETE FROM catalog.session_references WHERE session_id=?",
                [session],
            )?;
            conn.execute(
                "INSERT INTO catalog.session_references VALUES (?,?,'source_reference',1)",
                params![session, source],
            )?;
            conn.execute(
                "DELETE FROM catalog.alignment_settings WHERE session_id=?",
                [session],
            )?;
            conn.execute(
                "INSERT INTO catalog.alignment_settings VALUES (?,?,?)",
                params![session, segment, revision + 1],
            )?;
        }
        recompute(&conn, session, c)?;
        conn.execute_batch("UPDATE catalog.library SET modified_sequence=modified_sequence+1")?;
        c.check()?;
        conn.execute_batch("COMMIT")?;
        Ok(())
    }
}
pub(crate) fn validate(conn: &Connection) -> Result<()> {
    // Continuity is derived only during publication. Startup validates metadata,
    // never scans observations or trusts mutable placement to define boundaries.
    let continuity: i64 = conn.query_row(
        "SELECT
         (SELECT count(*) FROM catalog.source_segments g WHERE
            g.source_id IS NULL OR g.segment_id IS NULL OR g.segment_id<0
            OR g.start_time_us IS NULL OR g.end_time_us IS NULL OR g.start_time_us>g.end_time_us
            OR g.first_sequence IS NULL OR g.last_sequence IS NULL OR g.first_sequence>g.last_sequence
            OR NOT EXISTS (SELECT 1 FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id
                JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=r.session_id AND sb.scope=s.robot_id
                JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=s.id AND src.scope=r.session_id
                WHERE s.id=g.source_id AND sb.stable_key IS NOT DISTINCT FROM g.session_key AND src.stable_key IS NOT DISTINCT FROM g.source_key)
            OR NOT EXISTS (SELECT 1 FROM catalog.alignments a WHERE a.source_id=g.source_id AND a.segment_id=g.segment_id)) +
         (SELECT count(*) FROM (SELECT source_id,segment_id FROM catalog.source_segments GROUP BY source_id,segment_id HAVING count(*)<>1)) +
         (SELECT count(*) FROM (SELECT source_id FROM catalog.source_segments GROUP BY source_id HAVING min(segment_id)<>0 OR max(segment_id)<>count(*)-1)) +
         (SELECT count(*) FROM catalog.source_segments a JOIN catalog.source_segments b ON b.source_id=a.source_id AND b.segment_id=a.segment_id+1
            WHERE b.first_sequence<=a.last_sequence) +
         (SELECT count(*) FROM catalog.sources s WHERE s.observations>0
            AND ((s.decoder=? AND s.format_version=256) OR (s.decoder=? AND s.format_version=19))
            AND NOT EXISTS (SELECT 1 FROM catalog.source_segments g WHERE g.source_id=s.id)) +
         (SELECT count(*) FROM catalog.alignments a WHERE NOT EXISTS (
            SELECT 1 FROM catalog.source_segments g WHERE g.source_id=a.source_id AND g.segment_id=a.segment_id
            AND g.start_time_us=a.start_time_us AND g.end_time_us=a.end_time_us))",
        params![super::import::DECODER, super::import::HOOT_DECODER], |r| r.get(0),
    )?;
    if continuity != 0 {
        return Err(Error::new(
            "invalid_catalog",
            "Clock alignment does not match source continuity",
        ));
    }
    let references: i64 = conn.query_row(
        "SELECT (SELECT count(*) FROM catalog.alignments a WHERE a.method='source_reference' AND NOT EXISTS (
            SELECT 1 FROM catalog.session_references r JOIN catalog.alignment_settings settings ON settings.session_id=r.session_id
            WHERE r.session_id=a.session_id AND r.source_id=a.source_id AND settings.segment_id=a.segment_id)) +
         (SELECT count(*) FROM catalog.session_references r
            WHERE EXISTS (SELECT 1 FROM catalog.alignments a WHERE a.source_id=r.source_id)
            AND NOT EXISTS (SELECT 1 FROM catalog.alignments a JOIN catalog.alignment_settings settings ON settings.session_id=a.session_id
                WHERE a.source_id=r.source_id AND a.session_id=r.session_id AND a.segment_id=settings.segment_id AND a.method='source_reference'))",
        [], |r| r.get(0),
    )?;
    if references != 0 {
        return Err(Error::new(
            "invalid_catalog",
            "Clock reference does not match its segment",
        ));
    }
    let invalid:i64=conn.query_row("SELECT (SELECT count(*) FROM catalog.alignments a WHERE a.segment_id IS NULL OR a.segment_id<0 OR a.start_time_us>a.end_time_us OR a.start_time_us IS NULL OR a.end_time_us IS NULL OR NOT EXISTS(SELECT 1 FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id WHERE s.id=a.source_id AND r.session_id=a.session_id) OR (a.offset_us IS NULL)<>(a.method IS NULL) OR a.method NOT IN ('source_reference','clock_anchor','state_transitions','manual_offset','manual_event','correlation') OR (a.method IN ('manual_offset','manual_event','correlation') AND a.residual_us IS NOT NULL) OR a.uncertainty_us IS NOT NULL OR (a.method='source_reference' AND (a.offset_us<>0 OR a.residual_us IS NOT NULL)) OR (a.method IN ('clock_anchor','state_transitions') AND a.residual_us IS DISTINCT FROM 0)) + (SELECT count(*) FROM (SELECT source_id,segment_id FROM catalog.alignments GROUP BY source_id,segment_id HAVING count(*)<>1)) + (SELECT count(*) FROM catalog.alignment_settings a WHERE a.segment_id IS NULL OR a.segment_id<0 OR a.revision IS NULL OR a.revision<1 OR NOT EXISTS(SELECT 1 FROM catalog.sessions s WHERE s.id=a.session_id)) + (SELECT count(*) FROM (SELECT session_id FROM catalog.alignment_settings GROUP BY session_id HAVING count(*)<>1))",[],|r|r.get(0))?;
    if invalid != 0 {
        return Err(Error::new(
            "invalid_catalog",
            "Invalid clock alignment relationships",
        ));
    }
    super::alignment_candidates::validate_accepted(conn)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corruption_of_alignment_associations_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(dir.path()).unwrap();
        let c = Control::new(Duration::from_secs(30));
        let robot = lib.create_robot("Clock", 2026, None, &c).unwrap();
        lib.import_selection_with_progress(
            &[PathBuf::from("tests/fixtures/synthetic-two-double.hoot")],
            &robot,
            import::ImportOptions::default(),
            &import::ImportSelection {
                destination: import::ImportDestination::CreateSession {
                    label: "Clock".into(),
                },
                run_directory: None,
            },
            &c,
            |_, _| Ok(()),
        )
        .unwrap();
        let conn = lib.connect(false, &c).unwrap();
        validate(&conn).unwrap();
        for mutation in [
            "UPDATE catalog.alignments SET source_id='missing'",
            "UPDATE catalog.alignments SET segment_id=99",
            "UPDATE catalog.alignments SET start_time_us=start_time_us-1",
            "UPDATE catalog.alignments SET start_time_us=start_time_us+1",
            "UPDATE catalog.alignments SET end_time_us=end_time_us+1",
            "UPDATE catalog.alignments SET end_time_us=end_time_us-1",
            "DELETE FROM catalog.source_segments",
            "INSERT INTO catalog.source_segments SELECT * FROM catalog.source_segments",
            "UPDATE catalog.source_segments SET source_id='missing'",
            "UPDATE catalog.source_segments SET segment_id=99",
            "UPDATE catalog.source_segments SET start_time_us=NULL",
            "UPDATE catalog.source_segments SET first_sequence=NULL",
            "UPDATE catalog.source_segments SET first_sequence=last_sequence+1",
            "UPDATE catalog.source_segments SET session_key='other'",
            "UPDATE catalog.source_segments SET source_key=NULL",
            "UPDATE catalog.alignments SET offset_us=1",
            "UPDATE catalog.alignments SET uncertainty_us=0",
            "INSERT INTO catalog.alignments SELECT * FROM catalog.alignments",
            "UPDATE catalog.alignment_settings SET segment_id=99",
        ] {
            conn.execute_batch("BEGIN").unwrap();
            conn.execute_batch(mutation).unwrap();
            assert!(validate(&conn).is_err(), "{mutation}");
            conn.execute_batch("ROLLBACK").unwrap();
        }
        // Unknown placement is also valid without a relative reference. Its
        // segment identity and bounds must still be checked independently.
        conn.execute_batch("DELETE FROM catalog.session_references; UPDATE catalog.alignments SET method=NULL,offset_us=NULL,residual_us=NULL").unwrap();
        validate(&conn).unwrap();
        for mutation in [
            "UPDATE catalog.alignments SET segment_id=99",
            "UPDATE catalog.alignments SET start_time_us=start_time_us-1",
            "UPDATE catalog.alignments SET start_time_us=start_time_us+1",
            "UPDATE catalog.alignments SET end_time_us=end_time_us+1",
            "UPDATE catalog.alignments SET end_time_us=end_time_us-1",
            "DELETE FROM catalog.alignments",
            "DELETE FROM catalog.alignments; DELETE FROM catalog.source_segments",
        ] {
            conn.execute_batch("BEGIN").unwrap();
            conn.execute_batch(mutation).unwrap();
            assert!(validate(&conn).is_err(), "non-reference: {mutation}");
            conn.execute_batch("ROLLBACK").unwrap();
        }
        // With continuity populated, startup must still work when telemetry is
        // unavailable: validating interpretation may only read catalog metadata.
        conn.execute_batch(&format!("DROP TABLE telemetry.robot_{robot}"))
            .unwrap();
        drop(conn);
        for readonly in [true, false] {
            lib.connect(readonly, &Control::new(Duration::from_secs(30)))
                .unwrap();
        }
    }
}
