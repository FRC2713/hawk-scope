//! Transactional catalog-local raw and analytical publication (development contract 2).
use super::*;
use duckdb::{Connection, params};

pub(crate) fn enabled(conn: &Connection) -> Result<bool> {
    Ok(
        conn.query_row("SELECT schema_version FROM catalog.library", [], |r| {
            r.get::<_, i64>(0)
        })? >= 10,
    )
}

pub(crate) fn initialize(conn: &Connection) -> Result<()> {
    initialize_schema(conn)?;
    rebuild_discovery(conn)
}

pub(crate) fn initialize_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch("CREATE SCHEMA IF NOT EXISTS analytical; CREATE SCHEMA IF NOT EXISTS signals; CREATE SCHEMA IF NOT EXISTS raw; CREATE SCHEMA IF NOT EXISTS observations; CREATE SCHEMA IF NOT EXISTS discovery;
        CREATE TABLE catalog.discovery_publication(stored_hash VARCHAR);
        CREATE TABLE catalog.raw_publications(robot_id VARCHAR, contract_version INTEGER, generator_version INTEGER, definition_hash VARCHAR, stored_hash VARCHAR);
        CREATE TABLE catalog.published_columns(robot_id VARCHAR, relation_name VARCHAR, column_name VARCHAR, column_type VARCHAR, ordinal BIGINT);")?;
    Ok(())
}

pub(crate) fn rebuild_discovery(conn: &Connection) -> Result<()> {
    conn.execute_batch("DELETE FROM catalog.discovery_publication;
        CREATE OR REPLACE VIEW discovery.contract AS SELECT 2 AS contract_version,2 AS generator_version,11 AS metadata_version,'development-only' AS support_status,'microseconds' AS time_unit,'Observations are sparse raw rows. Signals carry values within established continuity and alignment; ambiguous origins remain null. Cross-source carry is strictly earlier and bounded. Each value exposes field, source, sequence, source-time and session-time origins.' AS semantics;
        CREATE OR REPLACE VIEW discovery.identities AS SELECT b.kind,b.scope,b.entity_id,b.stable_key,b.preferred,a.name AS alias FROM catalog.name_bindings b JOIN catalog.name_aliases a ON a.kind=b.kind AND a.scope=b.scope AND a.entity_id=b.entity_id;
        CREATE OR REPLACE VIEW discovery.columns AS SELECT p.*,r.name AS robot_name,b.stable_key AS robot_key,f.id AS field_id,f.name AS field_name,f.source_id,f.declared_type,f.metadata FROM catalog.published_columns p JOIN catalog.robots r ON r.id=p.robot_id JOIN catalog.name_bindings b ON b.kind='robot' AND b.entity_id=r.id LEFT JOIN catalog.name_aliases a ON a.kind='field' AND a.scope=p.robot_id AND a.name=p.column_name LEFT JOIN catalog.fields f ON f.id=a.entity_id;
        CREATE OR REPLACE VIEW discovery.signal_fields AS SELECT s.robot_id,s.id AS signal_id,s.name AS signal_name,s.revision,a.name AS alias,f.field_id FROM catalog.signals s JOIN catalog.signal_fields f ON f.signal_id=s.id LEFT JOIN catalog.signal_aliases a ON a.signal_id=s.id;
        CREATE OR REPLACE VIEW discovery.publications AS SELECT * FROM catalog.raw_publications;")?;
    let title = names::session_title_sql_for(conn, "")?;
    conn.execute_batch(&format!("CREATE OR REPLACE VIEW discovery.sessions AS SELECT b.stable_key AS session_key,s.robot_id,s.id AS session_id,{title} AS session_name FROM catalog.sessions s JOIN catalog.name_bindings b ON b.kind='session' AND b.entity_id=s.id; CREATE OR REPLACE VIEW discovery.sources AS SELECT b.stable_key AS source_key,s.*,p.format,p.bus,p.header_json,p.diagnostics_json FROM catalog.sources s JOIN catalog.name_bindings b ON b.kind='source' AND b.entity_id=s.id LEFT JOIN catalog.source_provenance p ON p.source_id=s.id;"))?;
    conn.execute(
        "INSERT INTO catalog.discovery_publication VALUES (?)",
        [discovery_fingerprint(conn)?],
    )?;
    Ok(())
}

// Record native discovery SQL once at initialization, including empty libraries.
// Reads inspect these definitions without rebuilding any semantic SQL.
fn discovery_fingerprint(conn: &Connection) -> Result<String> {
    let definitions = conn.prepare("SELECT view_name,sql FROM duckdb_views() WHERE database_name='lake' AND schema_name='discovery' AND view_name IN ('contract','identities','columns','signal_fields','publications','sessions','sources') ORDER BY view_name")?
        .query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?
        .collect::<std::result::Result<Vec<_>,_>>()?;
    if definitions.len() != 7 {
        return Err(Error::new(
            "publication_incompatible",
            "Discovery views are missing. Repair the publication with a compatible application.",
        ));
    }
    Ok(fingerprint(&definitions))
}

pub(crate) fn raw_sql(conn: &Connection, robot: &str, prefix: &str, c: &Control) -> Result<String> {
    storage::validate_robot_raw_columns(conn, robot)?;
    let mut columns = String::new();
    for row in conn.prepare("SELECT f.id,f.column_name,f.declared_type FROM catalog.fields f JOIN catalog.raw_columns o ON o.field_id=f.id AND o.robot_id=f.robot_id WHERE f.robot_id=? ORDER BY o.ordinal")?.query_map([robot], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))? {
        c.check()?;
        let (field, alias, declared) = row?;
        if field.len()!=32 || !field.bytes().all(|b|b.is_ascii_hexdigit()) || alias!=format!("f_{field}") {
            return Err(Error::new("invalid_catalog", "Invalid generated field identifier"));
        }
        columns.push_str(&format!(",CASE WHEN t.field_id={} THEN t.{} END AS {}", literal(&field),storage::payload_column(&declared),names::quote_identifier(&alias)));
    }
    Ok(format!(
        "SELECT s.robot_id AS _hs_robot_id,r.session_id AS _hs_session_id,s.recording_id AS _hs_recording_id,t.source_id AS _hs_source_id,t.source_sequence AS _hs_source_sequence,t.source_time_us AS _hs_source_time_us{columns} FROM {prefix}telemetry.robot_{robot} t JOIN {prefix}catalog.sources s ON s.id=t.source_id JOIN {prefix}catalog.recordings r ON r.id=s.recording_id"
    ))
}

pub(crate) fn readable_sql(
    conn: &Connection,
    robot: &str,
    prefix: &str,
    raw_prefix: &str,
    c: &Control,
) -> Result<String> {
    let title = names::session_title_sql_for(conn, prefix)?;
    let mut columns = String::new();
    for row in conn.prepare("SELECT f.column_name,a.name FROM catalog.fields f JOIN catalog.raw_columns o ON o.field_id=f.id AND o.robot_id=f.robot_id JOIN catalog.name_aliases a ON a.kind='field' AND a.entity_id=f.id AND a.scope=f.robot_id WHERE f.robot_id=? ORDER BY o.ordinal,a.name")?.query_map([robot],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))? {
        c.check()?;
        let (column,name)=row?;
        columns.push_str(&format!(",raw.{} AS {}",names::quote_identifier(&column),names::quote_identifier(&name)));
    }
    Ok(format!(
        "SELECT rb.stable_key AS robot_key,r.name AS robot_name,sb.stable_key AS session_key,{title} AS session_name,src.stable_key AS source_key,raw._hs_source_time_us AS source_time_us,raw._hs_source_sequence AS source_sequence{columns} FROM {raw_prefix}raw.robot_{robot} raw JOIN {prefix}catalog.robots r ON r.id=raw._hs_robot_id JOIN {prefix}catalog.sessions s ON s.id=raw._hs_session_id JOIN {prefix}catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=r.id AND rb.scope='' JOIN {prefix}catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=s.id AND sb.scope=r.id JOIN {prefix}catalog.name_bindings src ON src.kind='source' AND src.entity_id=raw._hs_source_id AND src.scope=s.id"
    ))
}

fn signal_sql(conn: &Connection, robot: &str, c: &Control) -> Result<String> {
    let title = super::names::session_title_sql_for(conn, "")?;
    let mut columns = String::new();
    for binding in super::names::analytical_bindings(conn, robot, c)? {
        for name in std::iter::once(&binding.column).chain(binding.aliases.iter()) {
            for suffix in super::names::SUFFIXES {
                columns.push_str(&format!(
                    ",raw.{} AS {}",
                    super::names::quote_identifier(&format!("{}{suffix}", binding.legacy_column)),
                    super::names::quote_identifier(&format!("{name}{suffix}"))
                ));
            }
        }
    }
    let projection = format!(
        "SELECT rb.stable_key AS robot_key,r.name AS robot_name,sb.stable_key AS session_key,{title} AS session_name,src.stable_key AS source_key,raw._hs_source_time_us AS source_time_us,raw._hs_source_sequence AS source_sequence,raw._hs_session_time_us AS session_time_us{columns} FROM analytical.robot_{robot} raw JOIN catalog.robots r ON r.id=raw._hs_robot_id JOIN catalog.sessions s ON s.id=raw._hs_session_id JOIN catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=r.id AND rb.scope='' JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=s.id AND sb.scope=r.id JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=raw._hs_source_id AND src.scope=s.id"
    );
    Ok(projection)
}

fn analytical_sql(conn: &Connection, robot: &str, c: &Control) -> Result<String> {
    super::storage::validate_robot_raw_columns(conn, robot)?;
    let fields = conn.prepare("SELECT f.id,f.column_name,f.declared_type FROM catalog.fields f JOIN catalog.raw_columns o ON o.field_id=f.id AND o.robot_id=f.robot_id WHERE f.robot_id=? ORDER BY o.ordinal")?
            .query_map([robot], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))?
            .collect::<std::result::Result<Vec<_>,_>>()?;
    let mut joins = String::new();
    // Plan each carry independently. One large chain of correlated lateral joins
    // causes excessive native planning cost on wide robots. A private identity on
    // the shared materialized events preserves every input row, including duplicates,
    // while these materialized relations retain the original carry predicates.
    let mut carry_ctes = String::new();
    let mut projection = String::new();
    let mut bindings: Vec<(Vec<String>, String, Vec<String>)> = fields
        .into_iter()
        .map(|(field, alias, declared)| (vec![field], declared, vec![alias]))
        .collect();
    for signal in super::mappings::read_signals(conn, Some(robot))? {
        let declared = conn.query_row(
            "SELECT declared_type FROM catalog.fields WHERE id=?",
            [&signal.field_ids[0]],
            |r| r.get(0),
        )?;
        let names = std::iter::once(signal.name).chain(signal.aliases).collect();
        bindings.push((signal.field_ids, declared, names));
    }
    for (index, (fields, declared, names)) in bindings.into_iter().enumerate() {
        c.check()?;
        let ids = fields
            .iter()
            .map(|f| literal(f))
            .collect::<Vec<_>>()
            .join(",");
        let payload = storage::payload_column(&declared);
        // A source's sequence resolves its own ties. Different sources at the
        // latest external time remain competing observations, never UUID ordered.
        carry_ctes.push_str(&format!(",carried_{index} AS MATERIALIZED (
            SELECT e._publication_event_id, carried.observation FROM events e LEFT JOIN LATERAL (
                SELECT CASE WHEN count(*)=1 THEN first(observation) END AS observation FROM (
                    SELECT struct_pack(value := p.{payload}, field := p.field_id, source := p.source_id, seq := p.source_sequence, time := p.source_time_us, aligned := p.session_time) AS observation,
                        dense_rank() OVER (ORDER BY coalesce(p.session_time,p.source_time_us) DESC) AS latest
                    FROM events p WHERE p.field_id IN ({ids}) AND p.session_id=e.session_id AND (
                        (p.source_id=e.source_id AND p.segment_id=e.segment_id AND p.source_sequence<=e.source_sequence) OR
                        (p.source_id<>e.source_id AND p.session_time IS NOT NULL AND e.session_time IS NOT NULL
                         AND p.method IN ('source_reference','clock_anchor','state_transitions') AND e.method IN ('source_reference','clock_anchor','state_transitions')
                         AND p.session_time<e.session_time
                         AND e.session_time BETWEEN greatest(p.interval_start,e.interval_start) AND least(p.interval_end,e.interval_end)
                         AND p.session_time>=greatest(p.interval_start,e.interval_start)))
                    QUALIFY row_number() OVER (PARTITION BY p.source_id,p.segment_id ORDER BY p.source_sequence DESC)=1
                ) candidates WHERE latest=1
            ) carried ON true)"));
        joins.push_str(&format!(" LEFT JOIN carried_{index} ON carried_{index}._publication_event_id=e._publication_event_id"));
        for name in names {
            for (member, suffix) in [
                ("value", ""),
                ("field", "_origin_field_id"),
                ("source", "_origin_source_id"),
                ("seq", "_origin_sequence"),
                ("time", "_origin_time_us"),
                ("aligned", "_origin_session_time_us"),
            ] {
                // Retain the old generated field columns and add full provenance.
                projection.push_str(&format!(
                    ",carried_{index}.observation.{member} AS {}",
                    super::mappings::quote_name(&format!("{name}{suffix}"))
                ));
            }
        }
    }
    Ok(format!("
            WITH ordered AS (
                SELECT t.*,s.robot_id,r.session_id,s.recording_id,
                    CASE WHEN t.source_time_us < lag(t.source_time_us) OVER (PARTITION BY t.source_id ORDER BY t.source_sequence) THEN 1 ELSE 0 END AS reset
                FROM telemetry.robot_{robot} t JOIN catalog.sources s ON s.id=t.source_id
                JOIN catalog.recordings r ON r.id=s.recording_id
                WHERE (s.decoder={} AND s.format_version=256) OR (s.decoder={} AND s.format_version=19)
            ), segmented AS (
                SELECT *,CAST(sum(reset) OVER (PARTITION BY source_id ORDER BY source_sequence ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS BIGINT) AS segment_id FROM ordered
            ), events AS MATERIALIZED (
                SELECT t.*,row_number() OVER () AS _publication_event_id,a.offset_us,a.method,a.residual_us,a.uncertainty_us,
                    t.source_time_us+a.offset_us AS session_time,
                    g.start_time_us+a.offset_us AS interval_start,g.end_time_us+a.offset_us AS interval_end
                FROM segmented t LEFT JOIN catalog.source_segments g ON g.source_id=t.source_id AND g.segment_id=t.segment_id
                LEFT JOIN catalog.alignments a ON a.source_id=g.source_id AND a.segment_id=g.segment_id AND a.session_id=t.session_id AND a.start_time_us=g.start_time_us AND a.end_time_us=g.end_time_us
            ){carry_ctes} SELECT e.robot_id AS _hs_robot_id,e.session_id AS _hs_session_id,e.recording_id AS _hs_recording_id,e.source_id AS _hs_source_id,e.source_sequence AS _hs_source_sequence,e.source_time_us AS _hs_source_time_us,
                e.segment_id AS _hs_segment_id,e.session_time AS _hs_session_time_us,e.offset_us AS _hs_offset_us,
                e.method AS _hs_alignment_method,e.uncertainty_us AS _hs_uncertainty_us,e.residual_us AS _hs_residual_us{projection}
                FROM events e {joins}",literal(super::import::DECODER),literal(super::import::HOOT_DECODER)))
}

fn definitions(conn: &Connection, robot: &str, c: &Control) -> Result<Vec<(String, String)>> {
    let mut definitions = vec![(format!("raw.robot_{robot}"), raw_sql(conn, robot, "", c)?)];
    definitions.push((
        format!("analytical.robot_{robot}"),
        analytical_sql(conn, robot, c)?,
    ));
    let readable = readable_sql(conn, robot, "", "", c)?;
    let signals = signal_sql(conn, robot, c)?;
    for alias in conn.prepare("SELECT name FROM catalog.name_aliases WHERE kind='robot' AND entity_id=? ORDER BY name")?.query_map([robot],|r|r.get::<_,String>(0))? {
        let alias = names::quote_identifier(&alias?);
        definitions.push((format!("observations.{alias}"),readable.clone()));
        definitions.push((format!("signals.{alias}"),signals.clone()));
    }
    Ok(definitions)
}

fn fingerprint(definitions: &[(String, String)]) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(definitions).expect("SQL strings serialize"))
    )
}

pub(crate) fn publish(conn: &Connection, robot: &str, c: &Control) -> Result<()> {
    if !enabled(conn)? {
        return Ok(());
    }
    require(conn)?;
    let started = Instant::now();
    let definitions = definitions(conn, robot, c)?;
    // Only replace definitions this publisher already owns. A new alias must
    // never silently take over a user-created relation.
    for (relation, _) in &definitions {
        let (schema, name) = relation.split_once('.').unwrap();
        let name = name
            .strip_prefix('"')
            .and_then(|n| n.strip_suffix('"'))
            .unwrap_or(name)
            .replace("\"\"", "\"");
        let exists:i64=conn.query_row("SELECT count(*) FROM information_schema.tables WHERE table_catalog='lake' AND table_schema=? AND translate(table_name,'ABCDEFGHIJKLMNOPQRSTUVWXYZ','abcdefghijklmnopqrstuvwxyz')=?",params![schema,name.to_ascii_lowercase()],|r|r.get(0))?;
        let owned: i64 = if schema == "raw" || schema == "analytical" {
            conn.query_row(
                "SELECT count(*) FROM catalog.raw_publications WHERE robot_id=?",
                [robot],
                |r| r.get(0),
            )?
        } else {
            conn.query_row("SELECT count(*) FROM catalog.published_columns WHERE robot_id=? AND relation_name=?",params![robot,relation],|r|r.get(0))?
        };
        if exists > 0 && owned == 0 {
            return Err(Error::new(
                "publication_conflict",
                format!("Relation {relation} already exists. Choose a different query name."),
            ));
        }
    }
    conn.execute(
        "DELETE FROM catalog.published_columns WHERE robot_id=?",
        [robot],
    )?;
    for (relation, sql) in &definitions {
        c.check()?;
        conn.execute_batch(&format!("CREATE OR REPLACE VIEW {relation} AS {sql}"))?;
        {
            let columns = conn
                .prepare(&format!("DESCRIBE SELECT * FROM lake.{relation}"))?
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            for (ordinal, (name, kind)) in columns.into_iter().enumerate() {
                conn.execute(
                    "INSERT INTO catalog.published_columns VALUES (?,?,?,?,?)",
                    params![robot, relation, name, kind, ordinal as i64],
                )?;
            }
        }
    }
    conn.execute(
        "DELETE FROM catalog.raw_publications WHERE robot_id=?",
        [robot],
    )?;
    conn.execute(
        "INSERT INTO catalog.raw_publications VALUES (?,2,2,?,?)",
        params![
            robot,
            fingerprint(&definitions),
            stored_fingerprint(conn, &definitions)?
        ],
    )?;
    crate::diagnostics::log("DEBUG",serde_json::json!({"event":"raw_publication_generated","robot_id":robot,"definitions":definitions.len(),"elapsed_seconds":started.elapsed().as_secs_f64()}).to_string());
    Ok(())
}

pub(crate) fn validate_robot(conn: &Connection, robot: &str, c: &Control) -> Result<()> {
    if !enabled(conn)? {
        return Ok(());
    }
    let definitions = definitions(conn, robot, c)?;
    let count:i64=conn.query_row("SELECT count(*) FROM catalog.raw_publications WHERE robot_id=? AND contract_version=2 AND generator_version=2 AND definition_hash=?",params![robot,fingerprint(&definitions)],|r|r.get(0))?;
    if count != 1 {
        return Err(Error::new(
            "publication_incompatible",
            "Published views are missing or stale. Open with a compatible application and repair the publication.",
        ));
    }
    validate_recorded(conn, robot, c)
}

pub(crate) fn validate_recorded(conn: &Connection, robot: &str, c: &Control) -> Result<()> {
    require(conn)?;
    c.check()?;
    let count: i64 = conn.query_row("SELECT count(*) FROM catalog.raw_publications WHERE robot_id=? AND contract_version=2 AND generator_version=2", [robot], |r| r.get(0))?;
    if count != 1 {
        return Err(Error::new(
            "publication_incompatible",
            "Analytical views are missing or incompatible. Upgrade or repair the publication with a compatible application.",
        ));
    }
    let definitions = conn.prepare("SELECT DISTINCT relation_name FROM catalog.published_columns WHERE robot_id=? ORDER BY relation_name")?.query_map([robot], |r| Ok((r.get::<_,String>(0)?, String::new())))?.collect::<std::result::Result<Vec<_>,_>>()?;
    let stored: String = conn.query_row(
        "SELECT stored_hash FROM catalog.raw_publications WHERE robot_id=?",
        [robot],
        |r| r.get(0),
    )?;
    if stored
        != stored_fingerprint(conn, &definitions).map_err(|_| {
            Error::new(
                "publication_incompatible",
                "Stored views are missing. Repair the publication with a compatible application.",
            )
        })?
    {
        return Err(Error::new(
            "publication_incompatible",
            "Published definitions changed. Repair the publication with a compatible application.",
        ));
    }
    // CREATE VIEW and DESCRIBE bind the complete graph during publication.
    // The stored fingerprint covers both native SQL and the resulting column
    // manifest. Rebinding each nested view here repeats the expensive analytical
    // planner work even for unrelated catalog queries, without adding evidence
    // when those recorded inputs are unchanged. The user's query binds normally.
    Ok(())
}

fn stored_fingerprint(conn: &Connection, definitions: &[(String, String)]) -> Result<String> {
    let mut stored = Vec::new();
    for (relation, _) in definitions {
        let (schema, name) = relation.split_once('.').unwrap();
        let name = name
            .strip_prefix('"')
            .and_then(|n| n.strip_suffix('"'))
            .unwrap_or(name)
            .replace("\"\"", "\"");
        let sql:String=conn.query_row("SELECT sql FROM duckdb_views() WHERE database_name='lake' AND schema_name=? AND view_name=?",params![schema,name],|r|r.get(0))?;
        stored.push((relation.clone(), sql));
        let columns = conn.prepare("SELECT column_name,column_type,ordinal FROM catalog.published_columns WHERE relation_name=? ORDER BY ordinal")?
            .query_map([relation], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?)))?
            .collect::<std::result::Result<Vec<_>,_>>()?;
        stored.push((
            format!("columns:{relation}"),
            serde_json::to_string(&columns).expect("Column metadata serializes"),
        ));
    }
    stored.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(fingerprint(&stored))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_discovery_damage_rejected(sql: &str) {
        for populated in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let library = Library::open(dir.path()).unwrap();
            let c = Control::default();
            library.initialize(&c).unwrap();
            if populated {
                library.create_robot("Robot", 2026, None, &c).unwrap();
            }
            let conn = library.connect(false, &c).unwrap();
            conn.execute_batch(sql).unwrap();
            let before: Vec<String> = conn.prepare("SELECT sql FROM duckdb_views() WHERE database_name='lake' AND schema_name='discovery' ORDER BY view_name").unwrap().query_map([], |r| r.get(0)).unwrap().collect::<std::result::Result<_,_>>().unwrap();
            let query_error = library
                .query("SELECT 1", Default::default(), &c)
                .unwrap_err();
            assert_eq!(query_error.code, "publication_incompatible");
            assert!(query_error.message.contains("Repair"));
            assert_eq!(
                library.readable_names(None, &c).unwrap_err().code,
                "publication_incompatible"
            );
            let after: Vec<String> = conn.prepare("SELECT sql FROM duckdb_views() WHERE database_name='lake' AND schema_name='discovery' ORDER BY view_name").unwrap().query_map([], |r| r.get(0)).unwrap().collect::<std::result::Result<_,_>>().unwrap();
            assert_eq!(before, after, "Reads must not implicitly repair discovery");
        }
    }

    #[test]
    fn dropped_discovery_view_fails_reads_and_discovery() {
        assert_discovery_damage_rejected("DROP VIEW discovery.signal_fields");
    }

    #[test]
    fn replaced_discovery_view_fails_reads_and_discovery() {
        assert_discovery_damage_rejected(
            "CREATE OR REPLACE VIEW discovery.signal_fields AS SELECT 'wrong' AS signal_name",
        );
    }

    #[test]
    fn changed_column_manifest_fails_without_rebinding_or_repair() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch(
            "UPDATE catalog.published_columns SET column_type='BLOB' WHERE column_name='robot_key'",
        )
        .unwrap();
        assert_eq!(
            library
                .query("SELECT * FROM signals.robot", Default::default(), &c)
                .unwrap_err()
                .code,
            "publication_incompatible"
        );
        assert_eq!(
            library.readable_names(Some(&robot), &c).unwrap_err().code,
            "publication_incompatible"
        );
        assert_eq!(conn.query_row("SELECT column_type FROM catalog.published_columns WHERE relation_name='signals.\"robot\"' AND column_name='robot_key'", [], |r| r.get::<_,String>(0)).unwrap(), "BLOB");
    }

    #[test]
    fn damaged_analytical_graph_fails_reads_and_discovery_without_repair() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        let c = Control::default();
        let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
        let conn = library.connect(false, &c).unwrap();
        conn.execute_batch(&format!("DROP VIEW analytical.robot_{robot}"))
            .unwrap();
        assert_eq!(
            library
                .query("SELECT * FROM signals.robot", Default::default(), &c)
                .unwrap_err()
                .code,
            "publication_incompatible"
        );
        assert_eq!(
            library.readable_names(Some(&robot), &c).unwrap_err().code,
            "publication_incompatible"
        );
        assert_eq!(conn.query_row("SELECT count(*) FROM duckdb_views() WHERE database_name='lake' AND schema_name='analytical'", [], |r| r.get::<_,i64>(0)).unwrap(), 0);
    }

    #[test]
    fn differently_cased_unowned_view_rejects_alias_and_rolls_back() {
        let directory = tempfile::tempdir().unwrap();
        let library = Library::open(directory.path()).unwrap();
        let control = Control::default();
        let robot = library.create_robot("Robot", 2026, None, &control).unwrap();
        let conn = library.connect(false, &control).unwrap();
        conn.execute_batch("CREATE VIEW observations.\"REPORT\" AS SELECT 42 AS preserved")
            .unwrap();
        let sql = || {
            conn.query_row("SELECT sql FROM duckdb_views() WHERE database_name='lake' AND schema_name='observations' AND view_name='REPORT'", [], |r|r.get::<_,String>(0)).unwrap()
        };
        let before = sql();
        let sequence: i64 = conn
            .query_row("SELECT modified_sequence FROM catalog.library", [], |r| {
                r.get(0)
            })
            .unwrap();
        let error = library
            .set_query_name("robot", &robot, 1, "report", &control)
            .unwrap_err();
        assert_eq!(error.code, "publication_conflict");
        assert_eq!(sql(), before);
        assert_eq!(
            conn.query_row("SELECT preserved FROM observations.report", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
        assert_eq!(conn.query_row("SELECT count(*) FROM catalog.name_aliases WHERE kind='robot' AND entity_id=? AND folded='report'", [&robot], |r|r.get::<_,i64>(0)).unwrap(), 0);
        assert_eq!(conn.query_row("SELECT preferred,revision FROM catalog.name_bindings WHERE kind='robot' AND entity_id=?", [&robot], |r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?))).unwrap(), ("robot".to_owned(),1));
        assert_eq!(
            conn.query_row("SELECT modified_sequence FROM catalog.library", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            sequence
        );
        assert_eq!(
            conn.query_row("SELECT count(*) FROM observations.robot", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}

pub(crate) fn require(conn: &Connection) -> Result<()> {
    if !enabled(conn)? {
        return Err(Error::new(
            "publication_incompatible",
            "This library needs a compatible publication upgrade before querying. Run hawk-scope --library PATH upgrade.",
        ));
    }
    let discovery_valid = (|| -> Result<bool> {
        let expected = conn
            .prepare("SELECT stored_hash FROM catalog.discovery_publication")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(expected.as_slice() == [discovery_fingerprint(conn)?])
    })();
    if !matches!(discovery_valid, Ok(true)) {
        return Err(Error::new(
            "publication_incompatible",
            "Discovery definitions are missing or changed. Repair the publication with a compatible application.",
        ));
    }
    let contract = conn.query_row("SELECT contract_version,generator_version,metadata_version FROM lake.discovery.contract", [], |r| Ok((r.get::<_,i32>(0)?, r.get::<_,i32>(1)?, r.get::<_,i32>(2)?))).map_err(|_| Error::new("publication_incompatible", "The SQL publication contract is missing. Repair it with a compatible application."))?;
    let metadata: i32 = conn.query_row("SELECT schema_version FROM catalog.library", [], |r| {
        r.get(0)
    })?;
    if contract != (2, 2, metadata) {
        return Err(Error::new(
            "publication_incompatible",
            "The SQL publication contract is incompatible. Upgrade or repair it with a compatible application.",
        ));
    }
    Ok(())
}
