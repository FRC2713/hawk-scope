//! Read-only comparison of identical raw queries through the application core.
use clap::Parser;
use hawk_scope::core::{Control, Library, query::Limits};
use serde_json::json;
use std::{path::PathBuf, time::Instant};

#[derive(Parser)]
struct Args {
    #[arg(long)]
    baseline: PathBuf,
    #[arg(long)]
    candidate: PathBuf,
    #[arg(long)]
    wide_preview_only: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    for path in [&args.baseline, &args.candidate] {
        if !path.join("catalog.sqlite").is_file() {
            return Err("Both inputs must be existing disposable libraries".into());
        }
    }
    let baseline = Library::open(&args.baseline)?;
    let candidate = Library::open(&args.candidate)?;
    let c = Control::default();
    let fields = baseline.query(
        "SELECT robot_id,source_id,column_name FROM catalog.fields WHERE declared_type='double' ORDER BY source_id,lifecycle",
        Limits::default(), &c,
    )?;
    let first = fields.rows.first().ok_or("No double field")?;
    let robot = first[0].as_str().ok_or("Invalid robot")?;
    let source = first[1].as_str().ok_or("Invalid source")?;
    let field = first[2].as_str().ok_or("Invalid field")?;
    let other = fields
        .rows
        .iter()
        .find(|row| row[0] == first[0] && row[1] != first[1]);
    let other_field = other.map(|r| r[2].as_str().unwrap()).unwrap_or(field);
    for identifier in [
        robot,
        source,
        field.strip_prefix("f_").ok_or("Invalid field")?,
        other_field.strip_prefix("f_").ok_or("Invalid field")?,
    ] {
        if identifier.len() != 32 || !identifier.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Invalid generated identifier".into());
        }
    }
    let raw = format!("memory.raw.robot_{robot}");
    let cases = [
        (
            "wide_preview",
            format!("SELECT * FROM {raw} ORDER BY _hs_source_id,_hs_source_sequence LIMIT 100"),
        ),
        (
            "projection",
            format!(
                "SELECT _hs_source_sequence,{field} FROM {raw} ORDER BY _hs_source_id,_hs_source_sequence LIMIT 100"
            ),
        ),
        (
            "non_null",
            format!(
                "SELECT _hs_source_sequence,{field} FROM {raw} WHERE {field} IS NOT NULL ORDER BY _hs_source_id,_hs_source_sequence LIMIT 100"
            ),
        ),
        (
            "source_projection",
            format!(
                "SELECT _hs_source_sequence,{field} FROM {raw} WHERE _hs_source_id='{source}' ORDER BY _hs_source_sequence LIMIT 100"
            ),
        ),
        (
            "cross_source",
            format!(
                "SELECT _hs_source_id,_hs_source_sequence,{field},{other_field} FROM {raw} WHERE {field} IS NOT NULL OR {other_field} IS NOT NULL ORDER BY _hs_source_id,_hs_source_sequence LIMIT 100"
            ),
        ),
        ("count_all", format!("SELECT count(*) FROM {raw}")),
        ("count_field", format!("SELECT count({field}) FROM {raw}")),
        (
            "window",
            format!(
                "SELECT _hs_source_id,_hs_source_sequence,{field},lag({field}) OVER (PARTITION BY _hs_source_id ORDER BY _hs_source_sequence) FROM {raw} ORDER BY _hs_source_id,_hs_source_sequence LIMIT 100"
            ),
        ),
        (
            "full_projected_scan",
            format!(
                "SELECT _hs_source_id,_hs_source_sequence,{field},{other_field} FROM {raw} ORDER BY _hs_source_id,_hs_source_sequence"
            ),
        ),
    ];
    let mut snapshots = Vec::new();
    let mut cold = Vec::new();
    for library in [&baseline, &candidate] {
        let started = Instant::now();
        let snapshot = library.snapshot(&c)?;
        let snapshot_seconds = started.elapsed().as_secs_f64();
        let started = Instant::now();
        let result = snapshot.execute(&cases[0].1, Limits::default(), &c)?;
        if !result.complete {
            return Err("Cold query truncated".into());
        }
        cold.push(json!({"snapshot_seconds":snapshot_seconds,"first_query_seconds":started.elapsed().as_secs_f64()}));
        snapshots.push(snapshot);
    }
    let mut results = Vec::new();
    let limits = Limits {
        rows: 100_000,
        bytes: 64 * 1024 * 1024,
    };
    for (name, sql) in cases {
        if args.wide_preview_only && name != "wide_preview" {
            continue;
        }
        let mut samples = [Vec::new(), Vec::new()];
        let expected = snapshots[0].execute(&sql, limits, &c)?;
        if !expected.complete {
            return Err("Baseline query truncated".into());
        }
        for round in 0..6 {
            for offset in 0..2 {
                let index = (round + offset) % 2;
                let started = Instant::now();
                let result = snapshots[index].execute(&sql, limits, &c)?;
                let elapsed = started.elapsed().as_secs_f64();
                if !result.complete
                    || result.rows != expected.rows
                    || serde_json::to_value(&result.columns)?
                        != serde_json::to_value(&expected.columns)?
                {
                    return Err(format!("Query differs: {name}, library {index}").into());
                }
                if round > 0 {
                    samples[index].push(elapsed);
                }
            }
        }
        for sample in &mut samples {
            sample.sort_by(f64::total_cmp);
        }
        results.push(json!({"case":name,"sql":sql,"baseline_seconds":samples[0],"candidate_seconds":samples[1],"median_ratio":samples[1][2]/samples[0][2],"exact":"pass"}));
    }
    println!(
        "{}",
        json!({"baseline":args.baseline,"candidate":args.candidate,"cross_source":other.is_some(),"cold":cold,"queries":results,"note":"Same release application core, schema1 versus migrated schema2, identical IDs and SQL. Five timed executions after warmup, alternating library order; snapshot and cold view preparation reported separately."})
    );
    Ok(())
}
