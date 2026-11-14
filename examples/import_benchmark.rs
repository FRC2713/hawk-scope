//! Disposable, decoded-observation writer experiment. Does not open production libraries.
#[path = "import_benchmark/arrays.rs"]
mod arrays;
#[path = "import_benchmark/compat.rs"]
mod compat;
#[path = "import_benchmark/corpus.rs"]
mod corpus;
#[path = "../tests/common/throughput_fixture.rs"]
mod throughput_fixture;
use clap::{Parser, ValueEnum};
use corpus::{Corpus, Kind};
use duckdb::{
    Connection,
    arrow::{
        array::{ArrayRef, Int64Array, StringArray},
        datatypes::{Field, Schema},
        record_batch::RecordBatch,
    },
    params,
    types::Value,
};
use parquet::{
    arrow::ArrowWriter,
    basic::{Compression, ZstdLevel},
    file::properties::WriterProperties,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Mode {
    PerField,
    WideArrow,
    NarrowArrow,
    NarrowParquet,
    PayloadArrow,
    PayloadParquet,
}
impl Mode {
    fn payload(self) -> bool {
        matches!(self, Self::PayloadArrow | Self::PayloadParquet)
    }
    fn narrow(self) -> bool {
        matches!(
            self,
            Self::NarrowArrow | Self::NarrowParquet | Self::PayloadArrow | Self::PayloadParquet
        )
    }
}
#[derive(Parser, Clone)]
struct Args {
    #[arg(long, value_enum)]
    mode: Mode,
    /// New, nonexistent directory. Refuses to overwrite any existing experiment.
    #[arg(long)]
    output: PathBuf,
    #[arg(long)]
    input: Option<PathBuf>,
    #[arg(long, default_value_t = 128)]
    fields: usize,
    #[arg(long, default_value_t = 8192)]
    rows: usize,
    #[arg(long,default_value_t=2048,value_parser=clap::value_parser!(u32).range(1..=8192))]
    batch_rows: u32,
    #[arg(long,default_value_t=16,value_parser=clap::value_parser!(u32).range(1..=64))]
    batch_mib: u32,
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u32).range(1..=50))]
    sources: u32,
    #[arg(long)]
    runtime: Option<PathBuf>,
    #[arg(long)]
    compat: bool,
    #[arg(long)]
    raw_compat: bool,
}
fn literal(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
fn path_sql(p: &Path) -> String {
    literal(&p.to_string_lossy().replace('\\', "/"))
}
fn connect(root: &Path, runtime: &Path) -> Result<Connection> {
    let catalog = root.join("catalog.sqlite");
    if !catalog.exists() {
        // Match production's WAL metadata backend, rather than benchmarking
        // SQLite's default rollback-journal mode.
        let sqlite = rusqlite::Connection::open(&catalog)?;
        sqlite.pragma_update(None, "journal_mode", "WAL")?;
    }
    let conn = Connection::open_in_memory_with_flags(
        duckdb::Config::default().allow_unsigned_extensions()?,
    )?;
    conn.execute_batch("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=4; SET memory_limit='2GB'; SET preserve_insertion_order=true; SET checkpoint_on_detach=DISABLED; PRAGMA disable_checkpoint_on_shutdown;")?;
    for extension in ["sqlite_scanner", "ducklake"] {
        conn.execute_batch(&format!(
            "LOAD {}",
            path_sql(&runtime.join(format!("{extension}.duckdb_extension")))
        ))?;
    }
    conn.execute_batch(&format!(
        "ATTACH {} AS lake (DATA_PATH {}); USE lake",
        literal(&format!(
            "ducklake:sqlite:{}",
            root.join("catalog.sqlite")
                .to_string_lossy()
                .replace('\\', "/")
        )),
        path_sql(&root.join("data"))
    ))?;
    let wal: String = conn.query_row(
        "SELECT * FROM sqlite_query('__ducklake_metadata_lake','PRAGMA journal_mode')",
        [],
        |row| row.get(0),
    )?;
    if wal != "wal" {
        return Err(format!("Benchmark metadata is {wal}, expected production WAL mode").into());
    }
    Ok(conn)
}
fn batch(
    corpus: &Corpus,
    indices: &[usize],
    source: usize,
    narrow: Option<Kind>,
    payload: bool,
) -> Result<RecordBatch> {
    let offset = source * corpus.fields.len();
    let source_id = corpus::source_id(source);
    let mut fields = vec![Field::new(
        "source_id",
        duckdb::arrow::datatypes::DataType::Utf8,
        false,
    )];
    let mut columns: Vec<ArrayRef> = vec![Arc::new(StringArray::from(vec![
        source_id.as_str();
        indices.len()
    ]))];
    if narrow.is_some() || payload {
        let ids: Vec<_> = (0..corpus.fields.len())
            .map(|field| corpus::field_id(offset + field))
            .collect();
        fields.push(Field::new(
            "field_id",
            duckdb::arrow::datatypes::DataType::Utf8,
            false,
        ));
        columns.push(Arc::new(StringArray::from(
            indices
                .iter()
                .map(|i| ids[corpus.observations[*i].field].as_str())
                .collect::<Vec<_>>(),
        )));
    }
    for (name, is_time) in [("source_sequence", false), ("source_time_us", true)] {
        fields.push(Field::new(
            name,
            duckdb::arrow::datatypes::DataType::Int64,
            false,
        ));
        columns.push(Arc::new(Int64Array::from(
            indices
                .iter()
                .map(|i| {
                    let o = &corpus.observations[*i];
                    if is_time { o.time } else { o.sequence }
                })
                .collect::<Vec<_>>(),
        )));
    }
    if payload {
        for kind in Kind::ALL {
            fields.push(Field::new(
                format!("value_{}", kind.name()),
                arrays::data_type(kind),
                true,
            ));
            columns.push(arrays::array(
                kind,
                &indices
                    .iter()
                    .map(|i| {
                        let o = &corpus.observations[*i];
                        (corpus.fields[o.field] == kind).then_some(&o.value)
                    })
                    .collect::<Vec<_>>(),
            )?);
        }
    } else if let Some(kind) = narrow {
        fields.push(Field::new("value", arrays::data_type(kind), false));
        columns.push(arrays::array(
            kind,
            &indices
                .iter()
                .map(|i| Some(&corpus.observations[*i].value))
                .collect::<Vec<_>>(),
        )?);
    } else {
        for (field, kind) in corpus.fields.iter().enumerate() {
            fields.push(Field::new(
                format!("f_{}", offset + field),
                arrays::data_type(*kind),
                true,
            ));
            columns.push(arrays::array(
                *kind,
                &indices
                    .iter()
                    .map(|i| {
                        let o = &corpus.observations[*i];
                        (o.field == field).then_some(&o.value)
                    })
                    .collect::<Vec<_>>(),
            )?);
        }
    }
    Ok(RecordBatch::try_new(
        Arc::new(Schema::new(fields)),
        columns,
    )?)
}
fn chunks(
    corpus: &Corpus,
    kind: Option<Kind>,
    max_rows: usize,
    max_bytes: usize,
    sparse_columns: usize,
) -> Vec<Vec<usize>> {
    // Metadata indexes only; observation values are borrowed from the shared decoded corpus.
    let mut chunks = Vec::new();
    let mut current = Vec::new();
    let mut bytes = 0usize;
    for (i, o) in corpus.observations.iter().enumerate() {
        if kind.is_some_and(|kind| kind != corpus.fields[o.field]) {
            continue;
        }
        let estimated = 64 + corpus::value_bytes(&o.value) + sparse_columns * 16;
        if !current.is_empty()
            && (current.len() >= max_rows || bytes.saturating_add(estimated) > max_bytes)
        {
            chunks.push(std::mem::take(&mut current));
            bytes = 0;
        }
        current.push(i);
        bytes = bytes.saturating_add(estimated);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}
#[derive(Default)]
struct Timing {
    ddl: f64,
    write: f64,
    commit: f64,
    peak_batch: usize,
}
fn write_source(
    conn: &Connection,
    root: &Path,
    corpus: &Corpus,
    source: usize,
    args: &Args,
) -> Result<Timing> {
    let mut t = Timing::default();
    let start = Instant::now();
    conn.execute_batch("BEGIN")?;
    let offset = source * corpus.fields.len();
    let source_id = corpus::source_id(source);
    let kinds: BTreeSet<_> = corpus.fields.iter().copied().collect();
    if args.mode.payload() {
        let values = Kind::ALL
            .iter()
            .map(|k| format!("value_{} {}", k.name(), k.sql()))
            .collect::<Vec<_>>()
            .join(",");
        conn.execute_batch(&format!("CREATE TABLE IF NOT EXISTS telemetry.payload(source_id VARCHAR,field_id VARCHAR,source_sequence BIGINT,source_time_us BIGINT,{values})"))?;
    } else if args.mode.narrow() {
        for kind in &kinds {
            conn.execute_batch(&format!("CREATE TABLE IF NOT EXISTS telemetry.t_{} (source_id VARCHAR,field_id VARCHAR,source_sequence BIGINT,source_time_us BIGINT,value {})",kind.name(),kind.sql()))?;
        }
    } else {
        conn.execute_batch("CREATE TABLE IF NOT EXISTS telemetry.wide(source_id VARCHAR,source_sequence BIGINT,source_time_us BIGINT)")?;
        for (i, kind) in corpus.fields.iter().enumerate() {
            conn.execute_batch(&format!(
                "ALTER TABLE telemetry.wide ADD COLUMN f_{} {}",
                offset + i,
                kind.sql()
            ))?;
        }
    }
    // Registry cost is identical in every candidate, batched rather than per-field DDL semantics.
    {
        let mut app = conn.appender_to_catalog_and_db("fields", "lake", "telemetry")?;
        for (i, k) in corpus.fields.iter().enumerate() {
            app.append_row(params![
                corpus::field_id(offset + i),
                corpus::source_id(source),
                k.sql()
            ])?;
        }
        app.flush()?;
    }
    t.ddl = start.elapsed().as_secs_f64();
    let start = Instant::now();
    match args.mode {
        Mode::PerField => {
            let mut by_field = vec![Vec::new(); corpus.fields.len()];
            for (i, o) in corpus.observations.iter().enumerate() {
                by_field[o.field].push(i);
            }
            for (field, indices) in by_field.iter().enumerate() {
                for indices in indices.chunks(8192) {
                    let name = format!("f_{}", offset + field);
                    let mut app = conn.appender_with_columns_to_catalog_and_db(
                        "wide",
                        "lake",
                        "telemetry",
                        &["source_id", "source_sequence", "source_time_us", &name],
                    )?;
                    for i in indices {
                        let o = &corpus.observations[*i];
                        app.append_row(params![&source_id, o.sequence, o.time, &o.value])?;
                    }
                    app.flush()?;
                }
            }
        }
        Mode::WideArrow => {
            let names: Vec<_> = [
                "source_id".to_owned(),
                "source_sequence".to_owned(),
                "source_time_us".to_owned(),
            ]
            .into_iter()
            .chain((0..corpus.fields.len()).map(|i| format!("f_{}", offset + i)))
            .collect();
            let refs: Vec<_> = names.iter().map(String::as_str).collect();
            let mut app =
                conn.appender_with_columns_to_catalog_and_db("wide", "lake", "telemetry", &refs)?;
            for indices in chunks(
                corpus,
                None,
                args.batch_rows as usize,
                args.batch_mib as usize * 1024 * 1024,
                corpus.fields.len(),
            ) {
                let batch = batch(corpus, &indices, source, None, false)?;
                t.peak_batch = t.peak_batch.max(batch.get_array_memory_size());
                app.append_record_batch(batch)?;
            }
            app.flush()?;
        }
        Mode::PayloadArrow | Mode::PayloadParquet => {
            let groups = chunks(
                corpus,
                None,
                args.batch_rows as usize,
                args.batch_mib as usize * 1024 * 1024,
                Kind::ALL.len(),
            );
            if matches!(args.mode, Mode::PayloadArrow) {
                let mut app = conn.appender_to_catalog_and_db("payload", "lake", "telemetry")?;
                for indices in groups {
                    let batch = batch(corpus, &indices, source, None, true)?;
                    t.peak_batch = t.peak_batch.max(batch.get_array_memory_size());
                    app.append_record_batch(batch)?;
                }
                app.flush()?;
            } else {
                let file = root
                    .join("data")
                    .join(format!("source_{source}_payload.parquet"));
                let first = batch(corpus, &groups[0], source, None, true)?;
                let props = WriterProperties::builder()
                    .set_compression(Compression::ZSTD(ZstdLevel::default()))
                    .set_max_row_group_row_count(Some(args.batch_rows as usize))
                    .build();
                let output_file = std::fs::File::create(&file)?;
                let durable = output_file.try_clone()?;
                let mut writer = ArrowWriter::try_new(output_file, first.schema(), Some(props))?;
                t.peak_batch = t.peak_batch.max(first.get_array_memory_size());
                writer.write(&first)?;
                drop(first);
                for indices in groups.iter().skip(1) {
                    let batch = batch(corpus, indices, source, None, true)?;
                    t.peak_batch = t.peak_batch.max(batch.get_array_memory_size());
                    writer.write(&batch)?;
                }
                writer.close()?;
                durable.sync_all()?;
                conn.execute_batch(&format!(
                    "CALL ducklake_add_data_files('lake','payload',[{}],schema=>'telemetry')",
                    path_sql(&file)
                ))?;
            }
        }
        Mode::NarrowArrow | Mode::NarrowParquet => {
            for kind in kinds {
                let groups = chunks(
                    corpus,
                    Some(kind),
                    args.batch_rows as usize,
                    args.batch_mib as usize * 1024 * 1024,
                    0,
                );
                if groups.is_empty() {
                    continue;
                }
                let table = format!("t_{}", kind.name());
                if matches!(args.mode, Mode::NarrowArrow) {
                    let mut app = conn.appender_to_catalog_and_db(&table, "lake", "telemetry")?;
                    for indices in groups {
                        let batch = batch(corpus, &indices, source, Some(kind), false)?;
                        t.peak_batch = t.peak_batch.max(batch.get_array_memory_size());
                        app.append_record_batch(batch)?;
                    }
                    app.flush()?;
                } else {
                    // Registered files are managed and never removed while referenced by the catalog.
                    let file = root
                        .join("data")
                        .join(format!("source_{source}_{}.parquet", kind.name()));
                    let first = batch(corpus, &groups[0], source, Some(kind), false)?;
                    let props = WriterProperties::builder()
                        .set_compression(Compression::ZSTD(ZstdLevel::default()))
                        .set_max_row_group_row_count(Some(args.batch_rows as usize))
                        .build();
                    let output_file = std::fs::File::create(&file)?;
                    let durable_file = output_file.try_clone()?;
                    let mut writer =
                        ArrowWriter::try_new(output_file, first.schema(), Some(props))?;
                    t.peak_batch = t.peak_batch.max(first.get_array_memory_size());
                    writer.write(&first)?;
                    drop(first);
                    for indices in groups.iter().skip(1) {
                        let batch = batch(corpus, indices, source, Some(kind), false)?;
                        t.peak_batch = t.peak_batch.max(batch.get_array_memory_size());
                        writer.write(&batch)?;
                    }
                    writer.close()?;
                    durable_file.sync_all()?;
                    conn.execute_batch(&format!(
                        "CALL ducklake_add_data_files('lake',{},[{}],schema=>'telemetry')",
                        literal(&table),
                        path_sql(&file)
                    ))?;
                }
            }
        }
    }
    t.write = start.elapsed().as_secs_f64();
    let start = Instant::now();
    conn.execute_batch("COMMIT")?;
    t.commit = start.elapsed().as_secs_f64();
    Ok(t)
}
fn verify(conn: &Connection, corpora: &[Corpus], mode: Mode) -> Result<()> {
    let kinds: BTreeSet<_> = if mode.payload() {
        Kind::ALL.into_iter().collect()
    } else {
        corpora
            .iter()
            .flat_map(|c| c.fields.iter().copied())
            .collect()
    };
    let source_lookup: std::collections::HashMap<_, _> = corpora
        .iter()
        .enumerate()
        .map(|(i, _)| (corpus::source_id(i), i))
        .collect();
    let keys: Vec<Vec<_>> = corpora
        .iter()
        .enumerate()
        .map(|(source, c)| {
            c.fields
                .iter()
                .enumerate()
                .map(|(field, _)| {
                    let global = source * c.fields.len() + field;
                    if mode.narrow() {
                        corpus::field_id(global)
                    } else {
                        format!("f_{global}")
                    }
                })
                .collect()
        })
        .collect();
    let expected_count: usize = corpora.iter().map(|c| c.observations.len()).sum();
    let relation = if mode.payload() {
        "SELECT source_id FROM telemetry.payload".to_owned()
    } else if mode.narrow() {
        kinds
            .iter()
            .map(|k| format!("SELECT source_id FROM telemetry.t_{}", k.name()))
            .collect::<Vec<_>>()
            .join(" UNION ALL ")
    } else {
        "SELECT source_id FROM telemetry.wide".to_owned()
    };
    let count: i64 = conn.query_row(&format!("SELECT count(*) FROM ({relation})"), [], |r| {
        r.get(0)
    })?;
    if count as usize != expected_count {
        return Err("physical row multiplicity mismatch".into());
    }
    let mut seen: Vec<Vec<bool>> = corpora
        .iter()
        .map(|c| vec![false; c.observations.len()])
        .collect();
    // One scan per physical type, including arrays/BLOBs. UNPIVOT excludes NULL
    // cells; the physical row count plus seen bits also detects all-NULL rows,
    // duplicate observations and rows with more than one populated field.
    for kind in kinds {
        let sql = if mode.payload() {
            format!(
                "SELECT source_id,field_id,source_sequence,source_time_us,value_{} FROM telemetry.payload WHERE value_{} IS NOT NULL",
                kind.name(),
                kind.name()
            )
        } else if mode.narrow() {
            format!(
                "SELECT source_id,field_id,source_sequence,source_time_us,value FROM telemetry.t_{}",
                kind.name()
            )
        } else {
            let columns = corpora
                .iter()
                .enumerate()
                .flat_map(|(source, c)| {
                    c.fields.iter().enumerate().filter_map(move |(field, k)| {
                        (*k == kind).then(|| format!("f_{}", source * c.fields.len() + field))
                    })
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "SELECT source_id,field_name,source_sequence,source_time_us,value FROM (UNPIVOT telemetry.wide ON {columns} INTO NAME field_name VALUE value)"
            )
        };
        let mut statement = conn.prepare(&sql)?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let source_key: String = row.get(0)?;
            let source = *source_lookup
                .get(&source_key)
                .ok_or("unexpected source identity")?;
            let sequence: i64 = row.get(2)?;
            let index: usize = sequence.try_into()?;
            let expected = corpora[source]
                .observations
                .get(index)
                .ok_or("unexpected source sequence")?;
            let field: String = row.get(1)?;
            let time: i64 = row.get(3)?;
            let value: Value = row.get(4)?;
            if expected.sequence != sequence
                || expected.time != time
                || field != keys[source][expected.field]
                || corpora[source].fields[expected.field] != kind
                || !corpus::exact(&value, &expected.value)
            {
                return Err(format!("exact tuple mismatch source={source} sequence={sequence} field={field} expected={:?} actual={value:?}",expected.value).into());
            }
            if std::mem::replace(&mut seen[source][index], true) {
                return Err("duplicate observation tuple".into());
            }
        }
    }
    if seen.iter().flatten().any(|v| !*v) {
        return Err("missing observation tuple".into());
    }
    Ok(())
}

fn file_stats(path: &Path) -> Result<(usize, u64)> {
    let mut count = 0;
    let mut bytes = 0;
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let (c, b) = file_stats(&entry.path())?;
            count += c;
            bytes += b;
        } else if entry.path().extension().is_some_and(|e| e == "parquet") {
            count += 1;
            bytes += entry.metadata()?.len();
        }
    }
    Ok((count, bytes))
}
fn main() -> Result<()> {
    let args = Args::parse();
    if args.raw_compat && !args.mode.payload() {
        return Err("--raw-compat requires a payload mode".into());
    }
    if args.output.exists() {
        return Err("--output must be a new nonexistent experiment directory".into());
    }
    std::fs::create_dir_all(args.output.join("data"))?;
    let runtime = args
        .runtime
        .clone()
        .or_else(|| std::env::var_os("HAWK_SCOPE_RUNTIME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/windows_amd64"));
    let input = if let Some(path) = &args.input {
        path.clone()
    } else {
        let path = args.output.join("synthetic.wpilog");
        throughput_fixture::throughput_fixture(&path, 0, args.fields, args.rows);
        path
    };
    let start = Instant::now();
    let mut corpora = vec![corpus::decode(&input)?];
    for source in 1..args.sources {
        let path = if args.input.is_none() {
            let path = args.output.join(format!("synthetic-{source}.wpilog"));
            throughput_fixture::throughput_fixture(&path, source, args.fields, args.rows);
            path
        } else {
            input.clone()
        };
        corpora.push(corpus::decode(&path)?);
    }
    let corpus = corpora.last().unwrap();
    let decode_seconds = start.elapsed().as_secs_f64();
    let conn = connect(&args.output, &runtime)?;
    conn.execute_batch("CREATE SCHEMA telemetry; CREATE TABLE telemetry.fields(field_id VARCHAR,source_id VARCHAR,sql_type VARCHAR)")?;
    let start = Instant::now();
    for source in 0..args.sources as usize - 1 {
        write_source(&conn, &args.output, &corpora[source], source, &args)?;
    }
    let prepopulate_seconds = start.elapsed().as_secs_f64();
    let timing = write_source(
        &conn,
        &args.output,
        corpus,
        args.sources as usize - 1,
        &args,
    )?;
    let checkpoint_path = args.output.join("candidate-metrics.json");
    let mut checkpoint = json!({"mode":format!("{:?}",args.mode),"phase":"ingestion_complete","exact_check":"pending","observations":corpus.observations.len(),"fields":corpus.fields.len(),"source_count":args.sources,"ddl_seconds":timing.ddl,"write_seconds":timing.write,"commit_seconds":timing.commit,"total_seconds":timing.ddl+timing.write+timing.commit,"decode_seconds":decode_seconds,"prepopulate_seconds":prepopulate_seconds,"buffer_arrow_peak_bytes":timing.peak_batch});
    std::fs::write(&checkpoint_path, serde_json::to_vec_pretty(&checkpoint)?)?;
    eprintln!(
        "phase=verify_physical observations={} fields={}",
        corpus.observations.len(),
        corpus.fields.len()
    );
    // All exact tuple checks and query measurements happen after the timed ingestion.
    let verify_start = Instant::now();
    verify(&conn, &corpora, args.mode)?;
    let verification_seconds = verify_start.elapsed().as_secs_f64();
    checkpoint["exact_check"] = json!("pass");
    checkpoint["verification_seconds"] = json!(verification_seconds);
    std::fs::write(&checkpoint_path, serde_json::to_vec_pretty(&checkpoint)?)?;
    eprintln!("phase=projected_queries");
    let field = corpus.observations[0].field;
    let global = (args.sources as usize - 1) * corpus.fields.len() + field;
    let query = if args.mode.payload() {
        format!(
            "SELECT count(value_{}) FROM telemetry.payload WHERE field_id='{}'",
            corpus.fields[field].name(),
            corpus::field_id(global)
        )
    } else if args.mode.narrow() {
        format!(
            "SELECT count(value) FROM telemetry.t_{} WHERE field_id='{}'",
            corpus.fields[field].name(),
            corpus::field_id(global)
        )
    } else {
        format!("SELECT count(f_{global}) FROM telemetry.wide WHERE f_{global} IS NOT NULL")
    };
    let mut query_times = Vec::new();
    for i in 0..6 {
        let start = Instant::now();
        let _: i64 = conn.query_row(&query, [], |r| r.get(0))?;
        if i > 0 {
            query_times.push(start.elapsed().as_secs_f64());
        }
    }
    query_times.sort_by(f64::total_cmp);
    let physical_columns:i64=conn.query_row("SELECT count(*) FROM information_schema.columns WHERE table_catalog='lake' AND table_schema='telemetry' AND table_name<>'fields'",[],|r|r.get(0))?;
    let physical_tables:i64=conn.query_row("SELECT count(DISTINCT table_name) FROM information_schema.columns WHERE table_catalog='lake' AND table_schema='telemetry' AND table_name<>'fields'",[],|r|r.get(0))?;
    let engine: String = conn.query_row("SELECT version()", [], |r| r.get(0))?;
    let (parquet_files, parquet_bytes) = file_stats(&args.output.join("data"))?;
    let catalog_bytes = ["catalog.sqlite", "catalog.sqlite-wal"]
        .iter()
        .filter_map(|name| std::fs::metadata(args.output.join(name)).ok())
        .map(|m| m.len())
        .sum::<u64>();
    let start = Instant::now();
    let reopened = connect(&args.output, &runtime)?;
    let _: i64 = reopened.query_row("SELECT count(*) FROM telemetry.fields", [], |r| r.get(0))?;
    let open_seconds = start.elapsed().as_secs_f64();
    drop(reopened);
    let mut raw_compatibility = None;
    let compatibility = if (args.compat || args.raw_compat) && args.mode.narrow() {
        // Build the actual per-field publication comparator, including its file
        // fragmentation, outside candidate ingestion and footprint measurements.
        let baseline_args = Args {
            mode: Mode::PerField,
            ..args.clone()
        };
        eprintln!("phase=build_per_field_comparator");
        let baseline_start = Instant::now();
        for (source, baseline_corpus) in corpora.iter().enumerate() {
            write_source(&conn, &args.output, baseline_corpus, source, &baseline_args)?;
        }
        let baseline_seconds = baseline_start.elapsed().as_secs_f64();
        eprintln!("phase=verify_per_field_comparator");
        verify(&conn, &corpora, Mode::PerField)?;
        let fields: Vec<_> = (0..args.sources as usize)
            .flat_map(|source| {
                corpus.fields.iter().enumerate().map(move |(field, k)| {
                    (source * corpus.fields.len() + field, k.sql().to_owned())
                })
            })
            .collect();
        if args.raw_compat {
            let mut report = compat::probe_raw(&conn, &fields, &corpora)?;
            report["per_field_baseline_build_seconds"] = json!(baseline_seconds);
            raw_compatibility = Some(report);
        }
        if args.compat {
            let mut report = if args.mode.payload() {
                compat::probe_payload(&conn, &fields, &corpora)?
            } else {
                compat::probe(&conn, &fields, &corpora)?
            };
            report["per_field_baseline_build_seconds"] = json!(baseline_seconds);
            Some(report)
        } else {
            None
        }
    } else {
        None
    };
    drop(conn);
    let runtime_hashes: BTreeMap<_, _> = ["sqlite_scanner", "ducklake"]
        .into_iter()
        .map(|name| {
            Ok((
                name,
                format!(
                    "{:x}",
                    Sha256::digest(std::fs::read(
                        runtime.join(format!("{name}.duckdb_extension"))
                    )?)
                ),
            ))
        })
        .collect::<Result<_>>()?;
    println!(
        "{}",
        json!({"mode":format!("{:?}",args.mode),"source_count":args.sources,"input":input,"input_sha256":format!("{:x}",Sha256::digest(std::fs::read(&input)?)),"input_bytes":corpus.bytes,"observations":corpus.observations.len(),"fields":corpus.fields.len(),"physical_columns":physical_columns,"physical_tables":physical_tables,"batch_rows":args.batch_rows,"batch_mib":args.batch_mib,"decode_seconds":decode_seconds,"prepopulate_seconds":prepopulate_seconds,"ddl_seconds":timing.ddl,"write_seconds":timing.write,"commit_seconds":timing.commit,"total_seconds":timing.ddl+timing.write+timing.commit,"observations_per_second":corpus.observations.len() as f64/(timing.ddl+timing.write+timing.commit),"buffer_arrow_peak_bytes":timing.peak_batch,"memory_note":"Finished Arrow batch allocation only; decoded corpus, index vectors, Parquet writer and native engine are outside this counter. Use process peak RSS.","open_seconds":open_seconds,"projected_query_seconds":query_times[2],"projected_query_worst_seconds":query_times[4],"verification_seconds":verification_seconds,"exact_check":"pass","compatibility":compatibility,"raw_compatibility":raw_compatibility,"parquet_files":parquet_files,"parquet_bytes":parquet_bytes,"catalog_bytes":catalog_bytes,"source_note":"Synthetic growth sources contain distinct variant bytes and values. Supplied real input is replicated under distinct source/field identities; no deduplication path exercised. Per-field baseline uses production8192 row flushes.","engine":engine,"runtime_hashes":runtime_hashes,"artifacts":args.output})
    );
    Ok(())
}
