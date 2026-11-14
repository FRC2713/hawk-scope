//! Phase-1 compatibility experiment; never used by production readers.
use duckdb::{Connection, types::Value};
use serde_json::json;
use std::{collections::BTreeSet, error::Error, time::Instant};

type ProbeResult<T> = Result<T, Box<dyn Error>>;
use super::corpus::{self, Corpus};
const TYPES: &[(&str, &str)] = &[
    ("BOOLEAN", "bool"),
    ("BIGINT", "i64"),
    ("FLOAT", "f32"),
    ("DOUBLE", "f64"),
    ("VARCHAR", "str"),
    ("BLOB", "blob"),
    ("BOOLEAN[]", "bool_list"),
    ("BIGINT[]", "i64_list"),
    ("FLOAT[]", "f32_list"),
    ("DOUBLE[]", "f64_list"),
    ("VARCHAR[]", "str_list"),
];

fn validate_fields(fields: &[(usize, String)]) -> ProbeResult<()> {
    let mut ids = BTreeSet::new();
    for (id, sql_type) in fields {
        if !ids.insert(*id) || !TYPES.iter().any(|(t, _)| *t == sql_type) {
            return Err(
                format!("Duplicate field or unsupported physical type: {id} {sql_type}").into(),
            );
        }
    }
    if fields.is_empty() {
        return Err("Compatibility probe needs at least one field".into());
    }
    Ok(())
}

fn select_sql(fields: &[(usize, String)]) -> ProbeResult<String> {
    validate_fields(fields)?;
    let mut branches = Vec::new();
    for (sql_type, kind) in TYPES {
        if !fields.iter().any(|(_, t)| t == sql_type) {
            continue;
        }
        let columns = fields
            .iter()
            .map(|(id, t)| {
                if t == sql_type {
                    format!(
                        "CASE WHEN field_id='{}' THEN value ELSE NULL END AS f_{id}",
                        corpus::field_id(*id)
                    )
                } else {
                    format!("CAST(NULL AS {t}) AS f_{id}")
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        branches.push(format!(
            "SELECT source_id,source_sequence,source_time_us,{columns} FROM lake.telemetry.t_{kind}"
        ));
    }
    Ok(branches.join(" UNION ALL "))
}

fn physical_payload_sql(fields: &[(usize, String)]) -> String {
    let columns = fields
        .iter()
        .map(|(id, sql_type)| {
            let (_, kind) = TYPES.iter().find(|(t, _)| *t == sql_type).unwrap();
            format!(
                "CASE WHEN field_id='{}' THEN value_{kind} ELSE NULL END AS f_{id}",
                corpus::field_id(*id)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "SELECT source_id,source_sequence,source_time_us{} FROM lake.telemetry.payload",
        if columns.is_empty() {
            String::new()
        } else {
            format!(",{columns}")
        }
    )
}

/// Companion gate using the actual raw attribution join shape on BOTH layouts.
/// Catalog setup is independent of imported rows and excluded from query timing.
pub fn probe_raw(
    conn: &Connection,
    fields: &[(usize, String)],
    corpora: &[Corpus],
) -> ProbeResult<serde_json::Value> {
    validate_fields(fields)?;
    eprintln!("raw compat creating source and recording fixtures");
    conn.execute_batch("CREATE SCHEMA lake.raw_probe_catalog; CREATE TABLE lake.raw_probe_catalog.sources(id VARCHAR,robot_id VARCHAR,recording_id VARCHAR,sha256 VARCHAR,byte_length BIGINT,retained_path VARCHAR,original_path VARCHAR,decoder VARCHAR,format_version INTEGER,revision BIGINT,modified_sequence BIGINT,publication_token VARCHAR,observations BIGINT); CREATE TABLE lake.raw_probe_catalog.recordings(id VARCHAR,session_id VARCHAR,clock VARCHAR,alignment VARCHAR); BEGIN")?;
    let robot = "00000000000000000000000000000000";
    for source in 0..corpora.len() {
        let source_id = corpus::source_id(source);
        let recording = corpus::field_id(source + 1_000_000);
        let session = corpus::field_id(source + 2_000_000);
        conn.execute(
            "INSERT INTO lake.raw_probe_catalog.sources(id,robot_id,recording_id) VALUES (?,?,?)",
            duckdb::params![source_id, robot, recording],
        )?;
        conn.execute(
            "INSERT INTO lake.raw_probe_catalog.recordings(id,session_id) VALUES (?,?)",
            duckdb::params![recording, session],
        )?;
    }
    conn.execute_batch("COMMIT")?;
    let raw_sql = |input: &str| {
        format!(
            "SELECT s.robot_id AS _hs_robot_id,r.session_id AS _hs_session_id,s.recording_id AS _hs_recording_id,t.source_id AS _hs_source_id,t.source_sequence AS _hs_source_sequence,t.source_time_us AS _hs_source_time_us,t.* EXCLUDE(source_id,source_sequence,source_time_us) FROM {input} t JOIN lake.raw_probe_catalog.sources s ON s.id=t.source_id JOIN lake.raw_probe_catalog.recordings r ON r.id=s.recording_id"
        )
    };
    let started = Instant::now();
    conn.execute_batch(&format!(
        "CREATE TEMP VIEW raw_probe_wide AS {}",
        raw_sql("lake.telemetry.wide")
    ))?;
    let wide_view_create_seconds = started.elapsed().as_secs_f64();
    let started = Instant::now();
    let payload_sql = physical_payload_sql(fields);
    conn.execute_batch(&format!(
        "CREATE TEMP VIEW raw_probe_payload AS {}",
        raw_sql(&format!("({payload_sql})"))
    ))?;
    let payload_view_create_seconds = started.elapsed().as_secs_f64();
    let mut results = Vec::new();
    for (name, template) in matrix_queries(fields) {
        // Fixed benchmark templates, not user SQL rewriting.
        let template = template
            .replace("source_id", "_hs_source_id")
            .replace("source_sequence", "_hs_source_sequence")
            .replace("source_time_us", "_hs_source_time_us");
        let wide = template.replace("{table}", "raw_probe_wide");
        let payload = template.replace("{table}", "raw_probe_payload");
        eprintln!("raw compat query={name} verify and time");
        let mismatch:i64=conn.query_row(&format!("SELECT count(*) FROM ((({wide}) EXCEPT ALL ({payload})) UNION ALL (({payload}) EXCEPT ALL ({wide})))"),[],|r|r.get(0))?;
        if mismatch != 0 {
            return Err(format!("Raw attribution matrix mismatch {name}").into());
        }
        measure(conn, &wide)?;
        measure(conn, &payload)?;
        let mut wide_samples = Vec::new();
        let mut payload_samples = Vec::new();
        for run in 0..5 {
            if run % 2 == 0 {
                wide_samples.push(measure(conn, &wide)?);
                payload_samples.push(measure(conn, &payload)?);
            } else {
                payload_samples.push(measure(conn, &payload)?);
                wide_samples.push(measure(conn, &wide)?);
            }
        }
        let report = |samples: Vec<serde_json::Value>| json!({"prepare_seconds":summary(&samples,"prepare_seconds"),"execute_and_drain_seconds":summary(&samples,"execute_and_drain_seconds"),"total_seconds":summary(&samples,"total_seconds"),"samples":samples});
        let ratio = summary(&payload_samples, "total_seconds")["median"]
            .as_f64()
            .unwrap()
            / summary(&wide_samples, "total_seconds")["median"]
                .as_f64()
                .unwrap();
        results.push(json!({"query":name,"bag_equal":true,"per_field_raw":report(wide_samples),"payload_raw":report(payload_samples),"payload_total_median_ratio":ratio,"payload_within_25_percent":ratio<=1.25}));
        eprintln!("raw_compat_query_result {}", results.last().unwrap());
    }
    // Verify all six attribution values independently, then reuse the decoded
    // oracle on an alias-only projection of the raw payload view.
    for (source, corpus) in corpora.iter().enumerate() {
        let count:i64=conn.query_row("SELECT count(*) FROM raw_probe_payload WHERE _hs_source_id=? AND _hs_robot_id=? AND _hs_recording_id=? AND _hs_session_id=?",duckdb::params![corpus::source_id(source),robot,corpus::field_id(source+1_000_000),corpus::field_id(source+2_000_000)],|r|r.get(0))?;
        if count as usize != corpus.observations.len() {
            return Err("Raw attribution inventory mismatch".into());
        }
    }
    let field_columns = fields
        .iter()
        .map(|(id, _)| format!("f_{id}"))
        .collect::<Vec<_>>()
        .join(",");
    conn.execute_batch(&format!("CREATE TEMP VIEW raw_probe_oracle AS SELECT _hs_source_id AS source_id,_hs_source_sequence AS source_sequence,_hs_source_time_us AS source_time_us,{field_columns} FROM raw_probe_payload"))?;
    let started = Instant::now();
    verify_decoded(conn, "raw_probe_oracle", fields, corpora)?;
    let independent_verification_seconds = started.elapsed().as_secs_f64();
    Ok(
        json!({"scope":"Full raw compatibility views with identical source/recording DuckLake attribution joins and six _hs metadata columns. One source/recording/session per corpus, one robot. No query-scoped pruning. Warm queries; cold view construction reported separately, not included in query totals. Full scan capped at 10000 rows.","wide_view_create_seconds":wide_view_create_seconds,"payload_view_create_seconds":payload_view_create_seconds,"queries":results,"independent_decoded_oracle":"pass","independent_verification_seconds":independent_verification_seconds}),
    )
}

// Only the known benchmark shapes are supported; this is not an AST resolver.
fn scoped_fields(name: &str, fields: &[(usize, String)]) -> Vec<(usize, String)> {
    match name {
        "count_all" => Vec::new(),
        "full_scan_first_10000" => fields.to_vec(),
        "mixed_types" => {
            let mut seen = BTreeSet::new();
            fields
                .iter()
                .filter(|(_, t)| seen.insert(t.clone()))
                .cloned()
                .collect()
        }
        "projection_preserves_null_rows"
        | "nonnull_projection"
        | "count_field"
        | "null_predicate"
        | "source_projection_min_subquery"
        | "source_projection_constant"
        | "window" => vec![fields[0].clone()],
        _ => fields.to_vec(),
    }
}
fn measure_scoped(
    conn: &Connection,
    fields: &[(usize, String)],
    query: &str,
) -> ProbeResult<serde_json::Value> {
    let started = Instant::now();
    let sql = physical_payload_sql(fields);
    conn.execute_batch(&format!(
        "CREATE OR REPLACE TEMP VIEW compat_probe_scoped AS {sql}"
    ))?;
    let create_seconds = started.elapsed().as_secs_f64();
    let mut measured = measure(conn, query)?;
    measured["view_create_seconds"] = json!(create_seconds);
    measured["total_seconds"] = json!(measured["total_seconds"].as_f64().unwrap() + create_seconds);
    Ok(measured)
}

/// A fixed-width physical payload table needs no UNION or cross-type coercion.
pub fn probe_payload(
    conn: &Connection,
    fields: &[(usize, String)],
    corpora: &[Corpus],
) -> ProbeResult<serde_json::Value> {
    validate_fields(fields)?;
    let sql = physical_payload_sql(fields);
    eprintln!(
        "compat creating physical payload view fields={}",
        fields.len()
    );
    let started = Instant::now();
    conn.execute_batch(&format!(
        "CREATE TEMP VIEW compat_probe_physical_payload AS {sql}"
    ))?;
    let create_view_seconds = started.elapsed().as_secs_f64();
    let mut results = Vec::new();
    for (name, template) in matrix_queries(fields) {
        eprintln!("compat physical_payload query={name} verifying matrix");
        let wide = template.replace("{table}", "lake.telemetry.wide");
        let payload = template.replace("{table}", "compat_probe_physical_payload");
        let scoped = template.replace("{table}", "compat_probe_scoped");
        let needed_fields = scoped_fields(name, fields);
        conn.execute_batch(&format!(
            "CREATE OR REPLACE TEMP VIEW compat_probe_scoped AS {}",
            physical_payload_sql(&needed_fields)
        ))?;
        let scoped_mismatch:i64 = conn.query_row(&format!("SELECT count(*) FROM ((({wide}) EXCEPT ALL ({scoped})) UNION ALL (({scoped}) EXCEPT ALL ({wide})))"),[],|r|r.get(0))?;
        if scoped_mismatch != 0 {
            return Err(format!("Query-scoped mismatch in {name}: {scoped_mismatch}").into());
        }
        let mismatch:i64 = conn.query_row(&format!("SELECT count(*) FROM ((({wide}) EXCEPT ALL ({payload})) UNION ALL (({payload}) EXCEPT ALL ({wide})))"),[],|r|r.get(0))?;
        if mismatch != 0 {
            return Err(format!("Payload compatibility mismatch in {name}: {mismatch}").into());
        }
        eprintln!("compat physical_payload query={name} timing");
        measure(conn, &wide)?;
        measure(conn, &payload)?;
        measure_scoped(conn, &needed_fields, &scoped)?;
        let mut wide_samples = Vec::new();
        let mut payload_samples = Vec::new();
        let mut scoped_samples = Vec::new();
        for run in 0..5 {
            for offset in 0..3 {
                match (run + offset) % 3 {
                    0 => wide_samples.push(measure(conn, &wide)?),
                    1 => payload_samples.push(measure(conn, &payload)?),
                    _ => scoped_samples.push(measure_scoped(conn, &needed_fields, &scoped)?),
                }
            }
        }
        let report = |samples: Vec<serde_json::Value>| {
            json!({
                "view_create_seconds":samples.first().filter(|v|v.get("view_create_seconds").is_some()).map(|_|summary(&samples,"view_create_seconds")),
                "prepare_seconds":summary(&samples,"prepare_seconds"),
                "execute_and_drain_seconds":summary(&samples,"execute_and_drain_seconds"),
                "total_seconds":summary(&samples,"total_seconds"),"samples":samples,
            })
        };
        let ratio = summary(&payload_samples, "total_seconds")["median"]
            .as_f64()
            .unwrap()
            / summary(&wide_samples, "total_seconds")["median"]
                .as_f64()
                .unwrap();
        let scoped_ratio = summary(&scoped_samples, "total_seconds")["median"]
            .as_f64()
            .unwrap()
            / summary(&wide_samples, "total_seconds")["median"]
                .as_f64()
                .unwrap();
        results.push(json!({"query":name,"bag_equal":true,"per_field_wide":report(wide_samples),"physical_payload_compatibility":report(payload_samples),"payload_total_median_ratio":ratio,"payload_screen_within_25_percent":ratio<=1.25,
            "query_scoped_compatibility":report(scoped_samples),"scoped_field_count":needed_fields.len(),"scoped_total_median_ratio":scoped_ratio,"scoped_screen_within_25_percent":scoped_ratio<=1.25,
        }));
        eprintln!("compat_query_result {}", results.last().unwrap());
    }
    let first = fields[0].0;
    let (_, kind) = TYPES.iter().find(|(t, _)| *t == fields[0].1).unwrap();
    let direct = format!(
        "SELECT source_id,source_sequence,value_{kind} FROM lake.telemetry.payload WHERE field_id='{}'",
        corpus::field_id(first)
    );
    measure(conn, &direct)?;
    let direct_samples = (0..5)
        .map(|_| measure(conn, &direct))
        .collect::<ProbeResult<Vec<_>>>()?;
    let started = Instant::now();
    verify_decoded(conn, "compat_probe_physical_payload", fields, corpora)?;
    let independent_verification_seconds = started.elapsed().as_secs_f64();
    eprintln!(
        "compat physical_payload oracle complete seconds={independent_verification_seconds:.3}"
    );
    Ok(json!({
        "scope":"warm-cache constant 15-column physical payload table, no UNION; independently verified per-field wide baseline in same catalog; attribution joins excluded; full scan capped at 10000 rows",
        "layout":"physical_payload","fields":fields.len(),"view_sql_bytes":sql.len(),"create_view_seconds":create_view_seconds,
        "query_scoped_note":"Known benchmark field requirements only, no AST resolver; includes SQL generation and CREATE OR REPLACE VIEW in every sample total, retains all metadata and every observation row; schema discovery and AST analysis are not measured",
        "queries":results,"independent_decoded_oracle":"pass: every row identity, typed active value and NULL inactive cell verified in 32-field streaming chunks",
        "independent_verification_seconds":independent_verification_seconds,
        "direct_narrow":{"prepare_seconds":summary(&direct_samples,"prepare_seconds"),"execute_and_drain_seconds":summary(&direct_samples,"execute_and_drain_seconds"),"total_seconds":summary(&direct_samples,"total_seconds"),"samples":direct_samples},
    }))
}

fn measure(conn: &Connection, sql: &str) -> ProbeResult<serde_json::Value> {
    let started = Instant::now();
    let mut statement = conn.prepare(sql)?;
    let prepare_seconds = started.elapsed().as_secs_f64();
    let started = Instant::now();
    let columns = statement.column_count();
    let mut rows = statement.query([])?;
    let mut count = 0_u64;
    while let Some(row) = rows.next()? {
        for column in 0..columns {
            std::hint::black_box(row.get::<_, Value>(column)?);
        }
        count += 1;
    }
    let execute_seconds = started.elapsed().as_secs_f64();
    Ok(
        json!({"prepare_seconds":prepare_seconds, "execute_and_drain_seconds":execute_seconds, "total_seconds":prepare_seconds+execute_seconds, "rows": count}),
    )
}

// Keep the UNION's width bounded by physical types, then project fields once.
// No aggregation, coercion between types, or timestamp/source-row collapse.
fn payload_select_sql(fields: &[(usize, String)]) -> String {
    let populated: Vec<_> = TYPES
        .iter()
        .filter(|(t, _)| fields.iter().any(|(_, field_type)| field_type == t))
        .collect();
    let branches = populated.iter().map(|(sql_type, kind)| {
        let values = populated.iter().map(|(t, k)| {
            if t == sql_type { format!("value AS value_{k}") }
            else { format!("CAST(NULL AS {t}) AS value_{k}") }
        }).collect::<Vec<_>>().join(",");
        format!("SELECT source_id,field_id,source_sequence,source_time_us,{values} FROM lake.telemetry.t_{kind}")
    }).collect::<Vec<_>>().join(" UNION ALL ");
    let columns = fields
        .iter()
        .map(|(id, sql_type)| {
            let (_, kind) = TYPES.iter().find(|(t, _)| *t == sql_type).unwrap();
            format!(
                "CASE WHEN field_id='{}' THEN value_{kind} ELSE NULL END AS f_{id}",
                corpus::field_id(*id)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("SELECT source_id,source_sequence,source_time_us,{columns} FROM ({branches}) payloads")
}

fn summary(samples: &[serde_json::Value], key: &str) -> serde_json::Value {
    let mut values: Vec<f64> = samples.iter().map(|v| v[key].as_f64().unwrap()).collect();
    values.sort_by(f64::total_cmp);
    json!({"median":values[values.len()/2],"worst":values[values.len()-1]})
}

fn verify_decoded(
    conn: &Connection,
    view: &str,
    fields: &[(usize, String)],
    corpora: &[Corpus],
) -> ProbeResult<()> {
    const CHUNK_FIELDS: usize = 32;
    let mut field_index = 0;
    let mut source_offsets = Vec::new();
    for corpus in corpora {
        source_offsets.push(field_index);
        for kind in &corpus.fields {
            let (_, sql_type) = fields.get(field_index).ok_or("missing field metadata")?;
            if sql_type != kind.sql() {
                return Err("field type mapping mismatch".into());
            }
            field_index += 1;
        }
    }
    if field_index != fields.len() {
        return Err("unexpected compatibility field metadata".into());
    }
    let mut source_order: Vec<_> = corpora
        .iter()
        .enumerate()
        .map(|(source, corpus)| (source, corpus::source_id(source), corpus))
        .collect();
    source_order.sort_by(|a, b| a.1.cmp(&b.1));
    let chunks = fields.len().div_ceil(CHUNK_FIELDS);
    for (chunk_index, chunk) in fields.chunks(CHUNK_FIELDS).enumerate() {
        eprintln!(
            "compat oracle view={view} chunk={}/{} fields={}",
            chunk_index + 1,
            chunks,
            chunk.len()
        );
        let columns = chunk
            .iter()
            .map(|(id, _)| format!("f_{id}"))
            .collect::<Vec<_>>()
            .join(",");
        let mut statement = conn.prepare(&format!("SELECT source_id,source_sequence,source_time_us,{columns} FROM {view} ORDER BY source_id,source_sequence"))?;
        // Use the same streaming execution route as the application, avoiding a
        // materialized wide result. Each batch checks every row and NULL cell.
        drop(statement.stream_arrow([])?);
        let mut rows = statement.raw_query();
        for (source, source_id, corpus) in &source_order {
            for expected in &corpus.observations {
                let row = rows
                    .next()?
                    .ok_or("compatibility missing observation row")?;
                if row.get::<_, String>(0)? != *source_id
                    || row.get::<_, i64>(1)? != expected.sequence
                    || row.get::<_, i64>(2)? != expected.time
                {
                    return Err(format!("{view}: observation identity mismatch").into());
                }
                let expected_field = fields[source_offsets[*source] + expected.field].0;
                for (column, (field, _)) in chunk.iter().enumerate() {
                    let value: Value = row.get(column + 3)?;
                    let matches = if *field == expected_field {
                        corpus::exact(&value, &expected.value)
                    } else {
                        matches!(value, Value::Null)
                    };
                    if !matches {
                        return Err(format!("{view}: decoded sparse value mismatch source={source} field={field} sequence={}",expected.sequence).into());
                    }
                }
            }
        }
        if rows.next()?.is_some() {
            return Err(format!("{view}: extra observation rows").into());
        }
    }
    Ok(())
}

fn matrix_queries(fields: &[(usize, String)]) -> Vec<(&'static str, String)> {
    let first = fields[0].0;
    let mut queries = vec![
        (
            "projection_preserves_null_rows",
            format!("SELECT f_{first} FROM {{table}}"),
        ),
        (
            "nonnull_projection",
            format!(
                "SELECT source_id,source_sequence,f_{first} FROM {{table}} WHERE f_{first} IS NOT NULL"
            ),
        ),
        ("count_all", "SELECT count(*) FROM {table}".into()),
        (
            "count_field",
            format!("SELECT count(f_{first}) FROM {{table}}"),
        ),
        (
            "null_predicate",
            format!("SELECT count(*) FROM {{table}} WHERE f_{first} IS NULL"),
        ),
        (
            "source_projection_min_subquery",
            format!(
                "SELECT source_id,f_{first} FROM {{table}} WHERE source_id=(SELECT min(source_id) FROM {{table}})"
            ),
        ),
        (
            "source_projection_constant",
            format!(
                "SELECT source_id,f_{first} FROM {{table}} WHERE source_id='{}'",
                corpus::source_id(0)
            ),
        ),
        (
            "window",
            format!(
                "SELECT source_id,source_sequence,lag(f_{first}) OVER (PARTITION BY source_id ORDER BY source_sequence) AS previous FROM {{table}}"
            ),
        ),
        (
            "full_scan_first_10000",
            "SELECT * FROM {table} ORDER BY source_id,source_sequence LIMIT 10000".into(),
        ),
    ];
    let mut seen = BTreeSet::new();
    let mixed = fields
        .iter()
        .filter(|(_, t)| seen.insert(t.clone()))
        .map(|(id, _)| format!("f_{id}"))
        .collect::<Vec<_>>()
        .join(",");
    queries.push(("mixed_types", format!("SELECT {mixed} FROM {{table}}")));
    queries
}

/// Compare with the independently written per-field `telemetry.wide` baseline.
/// The caller constructs and verifies it outside ingestion timing.
pub fn probe(
    conn: &Connection,
    fields: &[(usize, String)],
    corpora: &[Corpus],
) -> ProbeResult<serde_json::Value> {
    let sql = select_sql(fields)?;
    eprintln!("compat creating branch view fields={}", fields.len());
    let started = Instant::now();
    conn.execute_batch(&format!("CREATE TEMP VIEW compat_probe AS {sql}"))?;
    let create_view_seconds = started.elapsed().as_secs_f64();
    let payload_sql = payload_select_sql(fields);
    eprintln!("compat creating payload view fields={}", fields.len());
    let started = Instant::now();
    conn.execute_batch(&format!(
        "CREATE TEMP VIEW compat_probe_payload AS {payload_sql}"
    ))?;
    let payload_create_view_seconds = started.elapsed().as_secs_f64();
    let first = fields[0].0;
    let queries = matrix_queries(fields);
    let mut results = Vec::new();
    for (name, template) in queries {
        eprintln!("compat query={name} verifying matrix");
        let wide = template.replace("{table}", "lake.telemetry.wide");
        let narrow = template.replace("{table}", "compat_probe");
        let payload = template.replace("{table}", "compat_probe_payload");
        // Bag equality catches lost/multiplied NULL rows and equal-time observations.
        for candidate in [&narrow, &payload] {
            let mismatch: i64 = conn.query_row(&format!("SELECT count(*) FROM ((({wide}) EXCEPT ALL ({candidate})) UNION ALL (({candidate}) EXCEPT ALL ({wide})))"), [], |r| r.get(0))?;
            if mismatch != 0 {
                return Err(format!("Compatibility mismatch in {name}: {mismatch}").into());
            }
        }
        // One warmup per shape; rotate ordering across five timed runs.
        eprintln!("compat query={name} timing");
        measure(conn, &wide)?;
        measure(conn, &narrow)?;
        measure(conn, &payload)?;
        let mut wide_samples = Vec::new();
        let mut narrow_samples = Vec::new();
        let mut payload_samples = Vec::new();
        for run in 0..5 {
            for offset in 0..3 {
                match (run + offset) % 3 {
                    0 => wide_samples.push(measure(conn, &wide)?),
                    1 => narrow_samples.push(measure(conn, &narrow)?),
                    _ => payload_samples.push(measure(conn, &payload)?),
                }
            }
        }
        let report = |samples: Vec<serde_json::Value>| {
            json!({
                "prepare_seconds":summary(&samples,"prepare_seconds"),
                "execute_and_drain_seconds":summary(&samples,"execute_and_drain_seconds"),
                "total_seconds":summary(&samples,"total_seconds"),
                "samples":samples,
            })
        };
        let wide_median = summary(&wide_samples, "total_seconds")["median"]
            .as_f64()
            .unwrap();
        let branch_ratio = summary(&narrow_samples, "total_seconds")["median"]
            .as_f64()
            .unwrap()
            / wide_median;
        let payload_ratio = summary(&payload_samples, "total_seconds")["median"]
            .as_f64()
            .unwrap()
            / wide_median;
        results.push(json!({"query":name,"bag_equal":true,"per_field_wide":report(wide_samples),"narrow_compatibility":report(narrow_samples),"payload_compatibility":report(payload_samples),
            "branch_total_median_ratio":branch_ratio,"payload_total_median_ratio":payload_ratio,
            "branch_screen_within_25_percent":branch_ratio<=1.25,"payload_screen_within_25_percent":payload_ratio<=1.25,
        }));
        // Retain completed measurements in redirected stderr even if a later
        // case reaches the external process timeout. stdout remains final JSON.
        eprintln!("compat_query_result {}", results.last().unwrap());
    }
    let (_, kind) = TYPES.iter().find(|(t, _)| *t == fields[0].1).unwrap();
    let direct = format!(
        "SELECT source_id,source_sequence,value FROM lake.telemetry.t_{kind} WHERE field_id='{}'",
        corpus::field_id(first)
    );
    measure(conn, &direct)?;
    let direct_samples = (0..5)
        .map(|_| measure(conn, &direct))
        .collect::<ProbeResult<Vec<_>>>()?;
    let started = Instant::now();
    verify_decoded(conn, "compat_probe", fields, corpora)?;
    verify_decoded(conn, "compat_probe_payload", fields, corpora)?;
    let independent_verification_seconds = started.elapsed().as_secs_f64();
    eprintln!("compat oracle complete seconds={independent_verification_seconds:.3}");
    Ok(json!({
        "scope":"warm-cache DuckLake projection comparison against independently verified per-field writer telemetry.wide file layout in the same catalog; attribution joins excluded; full scan capped at 10000 rows; comparator construction excluded from ingestion timing",
        "fields":fields.len(),"view_sql_bytes":sql.len(),"create_view_seconds":create_view_seconds,
        "payload_view_sql_bytes":payload_sql.len(),"payload_create_view_seconds":payload_create_view_seconds,
        "independent_decoded_oracle":"pass: every source/sequence/time row and every nonnull field typed value including float bits; nonmatching field rows remain NULL",
        "independent_verification_seconds":independent_verification_seconds,
        "queries":results,
        "direct_narrow": {"prepare_seconds":summary(&direct_samples,"prepare_seconds"),"execute_and_drain_seconds":summary(&direct_samples,"execute_and_drain_seconds"),"samples":direct_samples},
    }))
}
