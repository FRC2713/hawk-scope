//! Transactional, catalog-local raw SQL publication (development contract 1).
use super::*;
use duckdb::{Connection, params};

pub(crate) fn enabled(conn: &Connection) -> Result<bool> {
    Ok(
        conn.query_row("SELECT schema_version FROM catalog.library", [], |r| {
            r.get::<_, i64>(0)
        })? == 9,
    )
}

pub(crate) fn initialize(conn: &Connection) -> Result<()> {
    conn.execute_batch("CREATE SCHEMA raw; CREATE SCHEMA observations; CREATE SCHEMA discovery;
        CREATE TABLE catalog.raw_publications(robot_id VARCHAR, contract_version INTEGER, generator_version INTEGER, definition_hash VARCHAR, stored_hash VARCHAR);
        CREATE TABLE catalog.published_columns(robot_id VARCHAR, relation_name VARCHAR, column_name VARCHAR, column_type VARCHAR, ordinal BIGINT);
        CREATE VIEW discovery.contract AS SELECT 1 AS contract_version,1 AS generator_version,9 AS metadata_version,'development-only' AS support_status,'microseconds' AS time_unit,'Sparse raw observations; null means this row belongs to another field or the payload is null. No carry-forward or alignment.' AS semantics;
        CREATE VIEW discovery.identities AS SELECT b.kind,b.scope,b.entity_id,b.stable_key,b.preferred,a.name AS alias FROM catalog.name_bindings b JOIN catalog.name_aliases a ON a.kind=b.kind AND a.scope=b.scope AND a.entity_id=b.entity_id;
        CREATE VIEW discovery.columns AS SELECT p.*,r.name AS robot_name,b.stable_key AS robot_key,f.id AS field_id,f.name AS field_name,f.source_id,f.declared_type,f.metadata FROM catalog.published_columns p JOIN catalog.robots r ON r.id=p.robot_id JOIN catalog.name_bindings b ON b.kind='robot' AND b.entity_id=r.id LEFT JOIN catalog.name_aliases a ON a.kind='field' AND a.scope=p.robot_id AND a.name=p.column_name LEFT JOIN catalog.fields f ON f.id=a.entity_id;
        CREATE VIEW discovery.publications AS SELECT * FROM catalog.raw_publications;")?;
    let title = names::session_title_sql_for(conn, "")?;
    conn.execute_batch(&format!("CREATE VIEW discovery.sessions AS SELECT b.stable_key AS session_key,s.robot_id,s.id AS session_id,{title} AS session_name FROM catalog.sessions s JOIN catalog.name_bindings b ON b.kind='session' AND b.entity_id=s.id; CREATE VIEW discovery.sources AS SELECT b.stable_key AS source_key,s.*,p.format,p.bus,p.header_json,p.diagnostics_json FROM catalog.sources s JOIN catalog.name_bindings b ON b.kind='source' AND b.entity_id=s.id LEFT JOIN catalog.source_provenance p ON p.source_id=s.id;"))?;
    Ok(())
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

fn definitions(conn: &Connection, robot: &str, c: &Control) -> Result<Vec<(String, String)>> {
    let mut definitions = vec![(format!("raw.robot_{robot}"), raw_sql(conn, robot, "", c)?)];
    let readable = readable_sql(conn, robot, "", "", c)?;
    for alias in conn.prepare("SELECT name FROM catalog.name_aliases WHERE kind='robot' AND entity_id=? ORDER BY name")?.query_map([robot],|r|r.get::<_,String>(0))? {
        definitions.push((format!("observations.{}",names::quote_identifier(&alias?)),readable.clone()));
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
        let owned: i64 = if schema == "raw" {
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
        if relation.starts_with("observations.") {
            let columns = conn
                .prepare(&format!("DESCRIBE SELECT * FROM {relation}"))?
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
        "INSERT INTO catalog.raw_publications VALUES (?,1,1,?,?)",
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
    let count:i64=conn.query_row("SELECT count(*) FROM catalog.raw_publications WHERE robot_id=? AND contract_version=1 AND generator_version=1 AND definition_hash=?",params![robot,fingerprint(&definitions)],|r|r.get(0))?;
    if count != 1 {
        return Err(Error::new(
            "publication_incompatible",
            "Raw views are missing or stale. Open with a compatible application and repair the publication.",
        ));
    }
    let stored: String = conn.query_row(
        "SELECT stored_hash FROM catalog.raw_publications WHERE robot_id=?",
        [robot],
        |r| r.get(0),
    )?;
    if stored != stored_fingerprint(conn, &definitions)? {
        return Err(Error::new(
            "publication_incompatible",
            "Raw definitions changed. Repair the publication with a compatible application.",
        ));
    }
    for (relation, _) in definitions {
        conn.prepare(&format!("SELECT * FROM {relation} LIMIT 0"))?;
        if relation.starts_with("observations.") {
            let actual = conn
                .prepare(&format!("DESCRIBE SELECT * FROM {relation}"))?
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let published=conn.prepare("SELECT column_name,column_type FROM catalog.published_columns WHERE robot_id=? AND relation_name=? ORDER BY ordinal")?.query_map(params![robot,relation],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
            if actual != published {
                return Err(Error::new(
                    "publication_incompatible",
                    "Raw column discovery is stale. Open with a compatible application.",
                ));
            }
        }
    }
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
    }
    Ok(fingerprint(&stored))
}

#[cfg(test)]
mod tests {
    use super::*;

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
