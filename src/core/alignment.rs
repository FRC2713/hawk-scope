//! Conservative, integer-only constant-offset interpretation of explicit clock evidence.
//!
//! Each source file has one continuous clock. Neither WPILog nor Hoot restarts its clock inside a
//! file, and Hoot logs store frames late, so file order is never evidence of a clock change.
use super::*;
use duckdb::{Connection, OptionalExt, params};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Debug)]
struct Clock {
    source: String,
    start: i64,
    end: i64,
    anchors: Vec<(i64, i64, i64)>, // sequence, source time, epoch minus source
    edges: Vec<(i64, bool)>,
    state: BTreeMap<String, bool>,
    valid: bool,
    contradictory: bool,
}
impl Clock {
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
fn transition_offset(reference: &Clock, target: &Clock, c: &Control) -> Result<Option<i64>> {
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

/// The supported sources of a session that have observations.
const SESSION_SOURCES: &str = "SELECT s.id FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id WHERE r.session_id=? AND s.observations>0 AND ((s.decoder=? AND s.format_version=256) OR (s.decoder=? AND s.format_version=19))";

#[derive(Clone, Copy)]
enum Evidence {
    TimeValid,
    EpochTime,
    Enabled,
}

/// Reads each source's time range and only the fields that carry clock evidence, in time order.
fn clocks(conn: &Connection, robot: &str, session: &str, c: &Control) -> Result<Vec<Clock>> {
    let decoders = params![session, super::import::DECODER, super::import::HOOT_DECODER];
    let mut output: Vec<Clock> = conn
        .prepare(&format!("SELECT t.source_id,min(t.source_time_us),max(t.source_time_us) FROM telemetry.robot_{robot} t WHERE t.source_id IN ({SESSION_SOURCES}) GROUP BY t.source_id ORDER BY t.source_id"))?
        .query_map(decoders, |r| {
            Ok(Clock {
                source: r.get(0)?,
                start: r.get(1)?,
                end: r.get(2)?,
                ..Default::default()
            })
        })?
        .collect::<std::result::Result<_, _>>()?;
    let mut evidence = BTreeMap::new();
    let mut statement = conn.prepare(&format!("SELECT f.id,f.name,f.declared_type,f.metadata,s.decoder FROM catalog.fields f JOIN catalog.sources s ON s.id=f.source_id WHERE s.id IN ({SESSION_SOURCES})"))?;
    let mut rows = statement.query(decoders)?;
    while let Some(row) = rows.next()? {
        c.check()?;
        let (id, name, kind, decoder): (String, String, String, String) =
            (row.get(0)?, row.get(1)?, row.get(2)?, row.get(4)?);
        let role = if decoder == super::import::DECODER {
            match (name.as_str(), kind.as_str()) {
                ("/SystemStats/SystemTimeValid", "boolean") => Some(Evidence::TimeValid),
                ("/SystemStats/EpochTimeMicros", "int64") => Some(Evidence::EpochTime),
                ("/DriverStation/Enabled", "boolean") => Some(Evidence::Enabled),
                _ => None,
            }
        } else if kind == "string" {
            let metadata: String = row.get(3)?;
            let metadata: serde_json::Value = serde_json::from_str(&metadata).unwrap_or_default();
            (metadata["source"] == "phoenix_can"
                && metadata["support"] == "full"
                && metadata["raw_id"]
                    .as_u64()
                    .is_some_and(|id| id >> 16 == 1807))
            .then_some(Evidence::Enabled)
        } else {
            None
        };
        if let Some(role) = role {
            evidence.insert(id, role);
        }
    }
    if evidence.is_empty() {
        return Ok(output);
    }
    let fields = evidence
        .keys()
        .map(|id| literal(id))
        .collect::<Vec<_>>()
        .join(",");
    // Equal times keep file order, so a validity flag logged with its anchor still precedes it.
    let mut statement = conn.prepare(&format!("SELECT t.source_id,t.source_sequence,t.source_time_us,t.field_id,t.value_boolean,t.value_bigint,t.value_varchar FROM telemetry.robot_{robot} t WHERE t.field_id IN ({fields}) ORDER BY t.source_id,t.source_time_us,t.source_sequence"))?;
    let mut rows = statement.query([])?;
    let mut index = 0;
    while let Some(row) = rows.next()? {
        c.check()?;
        let source: String = row.get(0)?;
        while output.get(index).is_some_and(|clock| clock.source < source) {
            index += 1;
        }
        let Some(clock) = output.get_mut(index).filter(|clock| clock.source == source) else {
            continue;
        };
        let sequence: i64 = row.get(1)?;
        let time: i64 = row.get(2)?;
        let field: String = row.get(3)?;
        let state = match evidence[&field] {
            Evidence::TimeValid => {
                clock.valid = row.get::<_, Option<bool>>(4)? == Some(true);
                None
            }
            Evidence::EpochTime => {
                if clock.valid {
                    let integer: Option<i64> = row.get(5)?;
                    if let Some(epoch) =
                        integer.filter(|v| *v > 0).and_then(|v| v.checked_sub(time))
                    {
                        clock.anchors.push((sequence, time, epoch));
                    } else {
                        clock.contradictory = true;
                    }
                }
                None
            }
            Evidence::Enabled => match row.get::<_, Option<bool>>(4)? {
                Some(state) => Some(state),
                None => match row.get::<_, Option<String>>(6)?.as_deref() {
                    Some("Enabled") => Some(true),
                    Some("Disabled") => Some(false),
                    _ => None,
                },
            },
        };
        if let Some(state) = state {
            if clock
                .state
                .insert(field, state)
                .is_some_and(|old| old != state)
            {
                clock.edges.push((time, state));
            }
        }
    }
    // Multiple Phoenix devices may report the same edge, but never manufacture extra edges.
    for clock in &mut output {
        clock.edges.sort();
        clock.edges.dedup();
        // Opposite edges at one clock tick have no cross-source ordering proof.
        if clock.edges.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            clock.edges.clear();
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
    let all = clocks(conn, &robot, session, c)?;
    let reference: Option<String> = conn
        .query_row(
            "SELECT source_id FROM catalog.session_references WHERE session_id=?",
            [session],
            |r| r.get(0),
        )
        .optional()?;
    let reference = reference.and_then(|source| all.iter().find(|s| s.source == source));
    conn.execute(
        "DELETE FROM catalog.alignments WHERE session_id=?",
        [session],
    )?;
    // Keys never change, so the views can filter by them before reading telemetry.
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
    for clock in &all {
        c.check()?;
        let source_key = source_keys
            .get(&clock.source)
            .ok_or_else(|| Error::new("invalid_catalog", "A source has no published name"))?;
        let mut offset = None;
        let mut method = None;
        let mut residual = None;
        let mut warning = "No matching clock evidence";
        if let Some(reference) = reference {
            if clock.source == reference.source {
                offset = Some(0);
                method = Some("source_reference");
                warning = "";
            } else if clock.bad_clock() || reference.bad_clock() {
                warning = "Conflicting clock anchors";
            } else if let (Some(a), Some(b)) = (reference.epoch(), clock.epoch()) {
                offset = b.checked_sub(a);
                method = offset.map(|_| "clock_anchor");
                residual = offset.map(|_| 0);
                warning = if offset.is_some() {
                    ""
                } else {
                    "Clock offset exceeds supported range"
                };
            } else if let Some(value) = transition_offset(reference, clock, c)? {
                offset = Some(value);
                method = Some("state_transitions");
                residual = Some(0);
                warning = "";
            }
        }
        if offset.is_some_and(|o| {
            clock.start.checked_add(o).is_none() || clock.end.checked_add(o).is_none()
        }) {
            offset = None;
            method = None;
            residual = None;
            warning = "Clock offset exceeds supported range";
        }
        let evidence=json!({"anchors":clock.anchors,"transitions":clock.edges,"contradictory":clock.bad_clock()}).to_string();
        conn.execute(
            "INSERT INTO catalog.alignments VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                session,
                clock.source,
                session_key,
                source_key,
                clock.start,
                clock.end,
                offset,
                method,
                residual,
                Option::<i64>::None,
                clock.anchors.len() as i64,
                warning,
                evidence
            ],
        )?;
    }
    Ok(())
}
impl Library {
    /// Recompute or choose a reference source. The revision is the catalog snapshot ID.
    pub fn establish_alignment(
        &self,
        session: &str,
        reference: Option<&str>,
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
        let exists: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM catalog.sessions WHERE id=?)",
            [session],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(Error::new("missing_entity", "Session does not exist"));
        }
        if let Some(source) = reference {
            let supported: bool = conn.query_row(
                &format!("SELECT ? IN ({SESSION_SOURCES})"),
                params![
                    source,
                    session,
                    super::import::DECODER,
                    super::import::HOOT_DECODER
                ],
                |r| r.get(0),
            )?;
            if !supported {
                return Err(Error::new(
                    "invalid_reference",
                    "Choose a supported source in this session",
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
        }
        recompute(&conn, session, c)?;
        conn.execute_batch("UPDATE catalog.library SET modified_sequence=modified_sequence+1")?;
        c.check()?;
        conn.execute_batch("COMMIT")?;
        Ok(())
    }
}
pub(crate) fn validate(conn: &Connection) -> Result<()> {
    // Placement is derived only during publication. Startup validates metadata and never scans
    // observations.
    let invalid: i64 = conn.query_row(
        "SELECT
         (SELECT count(*) FROM catalog.alignments a WHERE
            a.source_id IS NULL OR a.start_time_us IS NULL OR a.end_time_us IS NULL OR a.start_time_us>a.end_time_us
            OR NOT EXISTS (SELECT 1 FROM catalog.sources s JOIN catalog.recordings r ON r.id=s.recording_id
                JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=r.session_id AND sb.scope=s.robot_id
                JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=s.id AND src.scope=r.session_id
                WHERE s.id=a.source_id AND r.session_id=a.session_id AND s.observations>0
                AND ((s.decoder=? AND s.format_version=256) OR (s.decoder=? AND s.format_version=19))
                AND sb.stable_key IS NOT DISTINCT FROM a.session_key AND src.stable_key IS NOT DISTINCT FROM a.source_key)
            OR (a.offset_us IS NULL)<>(a.method IS NULL)
            OR a.method NOT IN ('source_reference','clock_anchor','state_transitions','manual_offset','manual_event','correlation')
            OR (a.method IN ('manual_offset','manual_event','correlation') AND a.residual_us IS NOT NULL)
            OR a.uncertainty_us IS NOT NULL
            OR (a.method='source_reference' AND (a.offset_us<>0 OR a.residual_us IS NOT NULL))
            OR (a.method IN ('clock_anchor','state_transitions') AND a.residual_us IS DISTINCT FROM 0)
            OR coalesce(a.method='source_reference',false)<>EXISTS (SELECT 1 FROM catalog.session_references r
                WHERE r.session_id=a.session_id AND r.source_id=a.source_id)) +
         (SELECT count(*) FROM (SELECT source_id FROM catalog.alignments GROUP BY source_id HAVING count(*)<>1)) +
         (SELECT count(*) FROM catalog.sources s WHERE s.observations>0
            AND ((s.decoder=? AND s.format_version=256) OR (s.decoder=? AND s.format_version=19))
            AND NOT EXISTS (SELECT 1 FROM catalog.alignments a WHERE a.source_id=s.id))",
        params![
            super::import::DECODER,
            super::import::HOOT_DECODER,
            super::import::DECODER,
            super::import::HOOT_DECODER
        ],
        |r| r.get(0),
    )?;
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
            "UPDATE catalog.alignments SET session_id='missing'",
            "UPDATE catalog.alignments SET start_time_us=NULL",
            "UPDATE catalog.alignments SET start_time_us=end_time_us+1",
            "UPDATE catalog.alignments SET session_key='other'",
            "UPDATE catalog.alignments SET source_key=NULL",
            "UPDATE catalog.alignments SET offset_us=1",
            "UPDATE catalog.alignments SET method='clock_anchor',residual_us=0",
            "UPDATE catalog.alignments SET uncertainty_us=0",
            "INSERT INTO catalog.alignments SELECT * FROM catalog.alignments",
            "DELETE FROM catalog.alignments",
            "DELETE FROM catalog.session_references",
        ] {
            conn.execute_batch("BEGIN").unwrap();
            conn.execute_batch(mutation).unwrap();
            assert!(validate(&conn).is_err(), "{mutation}");
            conn.execute_batch("ROLLBACK").unwrap();
        }
        // Unknown placement is also valid without a reference, but the source still needs its row.
        conn.execute_batch("DELETE FROM catalog.session_references; UPDATE catalog.alignments SET method=NULL,offset_us=NULL,residual_us=NULL").unwrap();
        validate(&conn).unwrap();
        for mutation in [
            "UPDATE catalog.alignments SET start_time_us=end_time_us+1",
            "UPDATE catalog.alignments SET method='source_reference',offset_us=0",
            "DELETE FROM catalog.alignments",
        ] {
            conn.execute_batch("BEGIN").unwrap();
            conn.execute_batch(mutation).unwrap();
            assert!(validate(&conn).is_err(), "non-reference: {mutation}");
            conn.execute_batch("ROLLBACK").unwrap();
        }
        // With placement populated, startup must still work when telemetry is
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
