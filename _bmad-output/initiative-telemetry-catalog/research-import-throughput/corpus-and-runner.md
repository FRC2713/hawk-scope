# Bounded private corpus and benchmark runner

The read-only inventory found 113 `.wpilog`/`.hoot` files totaling 3,479,339,078 bytes beneath `Downloads/2713_logs/Competition`. Selection uses file sizes, match paths and the existing small Q48 fixtures, not a claim that every selected file is a complete match or statistically representative. No large import was needed to select the files.

The [manifest](corpus-manifest.json) records exact paths relative to a configurable source root, byte counts, SHA-256 hashes, roles and rationale. Inputs are read in place; they are not copied into the repository.

| Input | Bytes | Role |
|---|---:|---|
| MAREA Q48 WPILog, 00:20:15 | 1,507,328 | Existing small screening fixture and corpus member |
| MAREA Q5 WPILog, 16:24:15 | 39,403,520 | Larger bounded match capture |
| MABOS Q69 WPILog, 15:57:54 | 42,762,240 | Distinct match and second 2026 event |
| MAREA Q48 rio Hoot, 00:19:51 | 81,920 | Adjacent small Hoot screening only |

The three WPILogs total **83,673,088 bytes (79.8 MiB)**. These are not known to be the user's original three slow logs. No throughput claim against that unidentified corpus is justified.

`scripts/benchmark-import.ps1` requires PowerShell 7. It builds the selected example in release mode once unless `-SkipBuild` is supplied, then runs child processes sequentially. Every process receives a new library directory beneath a new output root (a unique OS temporary directory by default). Existing output roots are refused, results are retained, and the runner never deletes libraries or input files.

Start with a tiny preflight:

```powershell
pwsh scripts/benchmark-import.ps1 -Runs 1 -Warmups 0
```

This uses 24 synthetic fields and 512 rows. Normal screening defaults to one warmup and five timed runs, rotating candidate order. `-Sweep` explicitly selects the four 2,048/8,192-row and 16/64-MiB combinations. `-Sources 10` or `50` is restricted to synthetic input so repeated real content cannot masquerade as growth. `-Compat` enables the expensive compatibility probe for narrow and payload modes; it is off by default.

The default candidates remain `per-field`, `wide-arrow`, `narrow-arrow` and `narrow-parquet`. Explicit `-Modes payload-arrow,payload-parquet` selects the additional single-table, fixed 15-column typed-payload prototypes. These are benchmark alternatives for evaluating compatibility-query costs, not a production storage change or a chosen replacement. Include the baseline modes explicitly when a comparison requires them; candidate selection does not imply that any performance or exactness gate has passed.

`-RawCompat` forwards `--raw-compat` only to `payload-arrow` and `payload-parquet`, enabling the raw compatibility probe independently of `-Compat`. Both requested flags are recorded in the run manifest, and each process record retains its actual arguments. Other candidate modes do not receive `--raw-compat`.

```powershell
pwsh scripts/benchmark-import.ps1 -CaseSet screening -SkipBuild
pwsh scripts/benchmark-import.ps1 -CaseSet synthetic -Fields 128 -Rows 8192 -Sweep -SkipBuild
pwsh scripts/benchmark-import.ps1 -Modes payload-arrow,payload-parquet -Compat -Runs 1 -Warmups 0 -SkipBuild
& ./scripts/benchmark-import.ps1 -Modes @('payload-arrow','payload-parquet') -RawCompat -Runs 1 -Warmups 0 -SkipBuild
pwsh scripts/benchmark-import.ps1 -BenchmarkKind review -CaseSet screening
pwsh scripts/benchmark-import.ps1 -BenchmarkKind core -CaseSet corpus
```

Corpus mode always runs once without warmup, sweep or prepopulation. Application core/review mode passes all three WPILogs into one new library, preserving cumulative schema effects. Writer-prototype corpus mode runs each input in a separate new library; it does not measure accumulated three-source import behavior. Application review mode measures the shared review backend, not GUI rendering. Core mode supports WPILog and creates an explicit session for the Hoot screening case.

`-PlanOnly` verifies selected input sizes/hashes and prints the complete schedule without building, running or creating an output directory. `-SourceRoot` relocates the private input tree; input hashes must still match. `-TargetDir` and `-Executable` allow a coordinated single build to be reused. Release build logs are retained separately from measurements.

Each invocation records executable, Cargo.lock and packaged runtime hashes, revision, schedule and timing scope. Each process records wall time, sampled OS peak working set, exit status, timeout, stdout/stderr and the example's full JSON metrics. Failed exit, invalid JSON, failed exactness or timeout stops further runs. Per-process timeout defaults to 180 seconds; application mode gets another 10 seconds to return a cooperative failure report. The execution suite is capped at 1,800 seconds. Structured JSON failures are retained even when the child exits nonzero. A 5-GiB free-space floor is checked between runs. The runner retains partial evidence on failure.

The manifest additionally records relative paths, byte lengths and SHA-256 hashes for `Cargo.toml`, `.cargo/config.toml`, the core import/query/storage modules, every Rust example and common test fixture, and source scripts (`.ps1`, `.py`, `.sh`, `.rs`). It stores no source-file contents or telemetry data. These identify the selected working-tree files at run start; with `-SkipBuild`, they do not establish that the reused executable was compiled from that working tree. Executable and runtime hashes remain separate evidence. `source_newer_than_executable` lists selected files whose modification time is newer than the executable; this warning heuristic does not block a run or prove build provenance.

The run manifest records CPU models and logical processor count, physical RAM, OS version/architecture, process architecture and available bytes on the output volume. Hardware details use Windows CIM when available; unavailable fields are explicitly marked instead of failing the benchmark. The .NET processor count is recorded separately because it describes processors available to the process. This machine inventory does not include computer/user names or process command lines. Keep other builds, tests and imports stopped during comparative runs; the runner neither enforces machine idleness nor terminates unrelated processes. Record concurrent work separately if it cannot be avoided, and do not interpret those samples as controlled comparisons.

`summary.json` groups samples by case, mode, batch settings and source count. It excludes warmups, nonzero exits, timeouts, parse errors and failed exactness/completion, reporting included/excluded sample counts. Groups with no successful timed samples contain no performance estimates. Every metric reports sample count, median, minimum, maximum and worst; worst means the minimum for observations/second and maximum for durations/resource counts.

Writer summaries retain separate DDL, write, commit and total seconds, observations/second, decode/prepopulation/verification/open times, projected-query median/worst times, schema width, observation/field counts, Parquet file counts/bytes, catalog bytes and measured Arrow batch bytes. The child's `total_seconds` means **DDL + write + commit**, not full application import. Missing metrics remain null instead of becoming invented zeros.

Application summaries first sum import elapsed time, review time and each callback phase across all inputs within each process, then calculate medians/worst values across processes. Setup, snapshot and count-query times remain separate. Review is already included in import elapsed and must not be added again. Callback phases can mix buffering and writing; an absent phase is unmeasured, not zero. Optional detailed compatibility-query distributions remain in the child JSON under `results.jsonl`.

Whole-process time and working-set distributions are separate from ingestion metrics: process time includes setup, decoding, prepopulation and verification and must not be presented as pure write time. The peak is the maximum OS `PeakWorkingSet64` sampled at 50-ms intervals; it is whole-process memory, not an allocation-accounted writer bound. Input hashing warms filesystem caches; these runs make no cold-cache claim. The suite timeout excludes compilation and initial fingerprinting.

The runner invokes `scripts/summarize-import-benchmark.ps1` on successful completion. To summarize a retained partial run or regenerate a report without executing imports:

```powershell
pwsh scripts/summarize-import-benchmark.ps1 -ResultsPath C:/path/to/run/results.jsonl
```

The summary helper was checked with small fabricated result records: two successful timed samples, an excluded warmup and an excluded failure for each writer/application mode. This verifies arithmetic, phase aggregation and filtering; it is not telemetry performance evidence.



Production growth check: `& ./scripts/benchmark-import.ps1 -BenchmarkKind core -CaseSet synthetic -Sources 50 -Runs 5 -Warmups 1 -SkipBuild` imports fifty distinct fixed mixed-type fixtures into each new library. The application example records every import interval and final physical topology. Compare corresponding first/last import intervals across successful timed runs; the first includes initial telemetry-table creation. Fixtures are retained in a new sibling `.benchmark-inputs` directory. Application growth does not accept custom field/row counts or batch sweeps.
