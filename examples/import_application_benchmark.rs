//! Headless measurement of the actual core and desktop-shared import paths.
//! Requires a new destination; never opens an existing user library.
#[path = "../tests/common/throughput_fixture.rs"]
mod throughput_fixture;
use clap::{Parser, ValueEnum};
use hawk_scope::core::{
    Control, Library,
    import::{
        ImportDestination, ImportOptions, ImportPhase, ImportSelection, is_hoot,
        review::{ImportBatchRequest, ImportGroupRequest},
    },
    query::Limits,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::Read,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Mode {
    Core,
    Review,
}

#[derive(Parser)]
struct Args {
    #[arg(long)]
    library: PathBuf,
    #[arg(
        long,
        required_unless_present = "synthetic_sources",
        conflicts_with = "synthetic_sources"
    )]
    input: Vec<PathBuf>,
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=50))]
    synthetic_sources: Option<u32>,
    #[arg(long, value_enum, default_value = "core")]
    mode: Mode,
    #[arg(long, default_value_t = 180)]
    timeout_seconds: u64,
}

fn phase_name(phase: ImportPhase) -> &'static str {
    match phase {
        ImportPhase::Reading => "reading",
        ImportPhase::Checking => "checking",
        ImportPhase::Copying { .. } => "copying",
        ImportPhase::Decoding { .. } => "decoding",
        ImportPhase::Prepared => "prepared",
        ImportPhase::Writing => "catalog_setup",
        ImportPhase::CreatingFields { .. } => "creating_fields",
        ImportPhase::Buffering { .. } | ImportPhase::WritingRows { .. } => "telemetry",
        ImportPhase::UpdatingColumns { .. } => "publication",
        ImportPhase::Aligning => "alignment",
        ImportPhase::Flushing => "flushing",
        ImportPhase::BeforeCommit => "commit",
        ImportPhase::Completed | ImportPhase::Failed | ImportPhase::NotAttempted => "terminal",
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = Args::parse();
    // Atomic creation both prevents accidental reuse and makes simultaneous runs safe.
    std::fs::create_dir(&args.library)?;
    if let Some(count) = args.synthetic_sources {
        let inputs = args.library.with_extension("benchmark-inputs");
        std::fs::create_dir(&inputs)?;
        for variant in 0..count {
            let path = inputs.join(format!("source-{variant:03}.wpilog"));
            throughput_fixture::throughput_fixture(&path, variant, 24, 512);
            args.input.push(path);
        }
    }
    let library = Library::open(&args.library)?;
    let setup = Instant::now();
    let robot = library.create_robot("Benchmark", 2026, Some(2713), &Control::default())?;
    let setup_seconds = setup.elapsed().as_secs_f64();
    let mut results = Vec::new();
    let mut success = true;
    for input in &args.input {
        // Capture the corpus identity before the timed import. This intentionally
        // warms the input cache and is reported as such, not as a cold-start run.
        let manifest = (|| -> std::io::Result<_> {
            let mut file = std::fs::File::open(input)?;
            let mut hash = Sha256::new();
            let mut bytes = 0u64;
            let mut buffer = [0u8; 64 * 1024];
            loop {
                let count = file.read(&mut buffer)?;
                if count == 0 {
                    break;
                }
                hash.update(&buffer[..count]);
                bytes += count as u64;
            }
            Ok(json!({"bytes":bytes,"sha256":format!("{:x}",hash.finalize())}))
        })();
        let control = Control::new(Duration::from_secs(args.timeout_seconds));
        let mut phases = BTreeMap::<String, f64>::new();
        let mut current = "preflight";
        let started = Instant::now();
        let mut last = started;
        let mut observe = |phase| {
            let now = Instant::now();
            *phases.entry(current.to_owned()).or_default() +=
                now.duration_since(last).as_secs_f64();
            current = phase_name(phase);
            last = now;
            Ok(())
        };
        let mut review_seconds = 0.0;
        let (result, complete) = match args.mode {
            Mode::Core => {
                if is_hoot(input) {
                    let outcome = library.import_selection_with_progress(
                        std::slice::from_ref(input),
                        &robot,
                        ImportOptions::default(),
                        &ImportSelection {
                            destination: ImportDestination::CreateSession {
                                label: "Benchmark Hoot".into(),
                            },
                            run_directory: None,
                        },
                        &control,
                        |_, phase| observe(phase),
                    );
                    let complete = outcome.as_ref().is_ok_and(|batch| batch.complete);
                    (json!(outcome), complete)
                } else {
                    let outcome =
                        library.import_with_progress(input, &robot, &control, &mut observe);
                    let complete = outcome.is_ok();
                    (json!(outcome), complete)
                }
            }
            Mode::Review => {
                let request = ImportBatchRequest {
                    groups: vec![ImportGroupRequest {
                        inputs: vec![input.clone()],
                        robot_id: robot.clone(),
                        destination: Some(ImportDestination::CreateSession {
                            label: input
                                .file_stem()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .into_owned(),
                        }),
                        ..Default::default()
                    }],
                };
                let review_start = Instant::now();
                let review = library.review_batch(&request, &control);
                review_seconds = review_start.elapsed().as_secs_f64();
                match review {
                    Ok(_) => {
                        let outcome = library.execute_reviewed_batch_with_progress(
                            &request,
                            &control,
                            |_, phase| observe(phase),
                        );
                        let complete = outcome.complete;
                        (json!(outcome), complete)
                    }
                    Err(error) => (json!({"error": error}), false),
                }
            }
        };
        let elapsed = started.elapsed().as_secs_f64();
        *phases.entry(current.to_owned()).or_default() += last.elapsed().as_secs_f64();
        success &= complete;
        results.push(json!({
            "input": input, "input_bytes": manifest.as_ref().ok().map(|v| &v["bytes"]), "input_manifest": manifest.as_ref().ok(),
            "manifest_error": manifest.as_ref().err().map(ToString::to_string),
            "elapsed_seconds": elapsed, "review_seconds": review_seconds,
            "phase_seconds": phases, "complete": complete, "result": result,
        }));
        if !complete {
            break;
        }
    }
    let control = Control::default();
    let opened = Instant::now();
    let snapshot = library.snapshot(&control)?;
    let snapshot_seconds = opened.elapsed().as_secs_f64();
    let query_start = Instant::now();
    let count = snapshot.execute(
        &format!("SELECT count(*) FROM lake.raw.robot_{robot}"),
        Limits::default(),
        &control,
    );
    let count_query_seconds = query_start.elapsed().as_secs_f64();
    success &= count.is_ok();
    let topology = snapshot.execute(
        "SELECT table_name,count(*) AS physical_columns FROM information_schema.columns WHERE table_catalog='lake' AND table_schema='telemetry' GROUP BY table_name ORDER BY table_name",
        Limits::default(),
        &control,
    );
    success &= topology.is_ok();
    println!(
        "{}",
        json!({
            "kind": "application", "mode": format!("{:?}", args.mode),
            "library": args.library, "setup_seconds": setup_seconds,
            "imports": results, "snapshot_seconds": snapshot_seconds,
            "count_query_seconds": count_query_seconds, "count_result": count,
            "topology": topology,
            "complete": success,
            "timing_note": "warm-input-cache run (corpus SHA256 read before timing); phase callbacks measure intervals, including mixed buffering/writing; setup and verification excluded from import time; review mode includes shared desktop backend, not rendering; duplicate_skipped outcomes are not throughput samples",
        })
    );
    if !success {
        std::process::exit(1);
    }
    Ok(())
}
