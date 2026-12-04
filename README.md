# Hawk Scope

Hawk Scope is a local desktop app and CLI for importing robot telemetry (`.wpilog` and `.hoot`), browsing sessions, and querying data with SQL.

## Quick start: run from source

Run the commands below from the repository root. Examples use PowerShell on Windows, the primary development platform.

Install these prerequisites and make their commands available in your terminal:

- Rust via rustup. `rust-toolchain.toml` selects Rust **1.96.0**, including rustfmt.
- Python **3.11 or newer** (`python`; CI uses 3.12).
- Git, CMake, and curl.
- On Windows: **Visual Studio 2022 Build Tools**, with Desktop development with C++ and a Windows SDK. The runtime build explicitly uses the Visual Studio 2022 x64 generator.
- On Linux: a C/C++ toolchain and native desktop development libraries; see the exact package list in [.github/workflows/build.yml](.github/workflows/build.yml). On Apple Silicon macOS: Xcode command-line tools and CMake. These platforms are verified during release preparation.

Prepare the local database extensions once, then launch the desktop:

```powershell
python scripts/package_runtime.py
cargo run --locked
```

The first setup downloads pinned extension sources and builds native code; the first Cargo build also compiles bundled DuckDB and can take a while. Subsequent launches reuse the build. Rerun the runtime script when the pinned runtime changes. Once built and packaged, the app runs offline.

The desktop opens when no subcommand is supplied. Choose **Import logs**, select your files, then choose or create a robot and select a session, then browse **Catalog** or open **SQL**. Your library persists between launches. To use a specific library:

```powershell
cargo run --locked -- --library ./hawk-library
```

Everything after Cargo's `--` is passed to Hawk Scope. Without `--library`, the app uses the per-user data directory listed below.

For large logs, run an optimized build:

```powershell
cargo run --locked --release -- --library ./hawk-library
```

Desktop support is enabled by default. Development builds are unoptimized; `debug = 0` in `Cargo.toml` removes debug symbols but does not enable optimizations. Imports also copy and hash originals, decode observations, write telemetry, and commit the catalog. The import window shows the active phase and file progress; a percentage applies to the displayed phase, not an estimated completion time for the whole import.

The pinned `wpilog-polars` revision is `fb2a65bae3a825692f5dfb43dd1f102385208977` (upstream `main` when checked on 2026-11-12). Hawk Scope uses its raw-record reader and writes to DuckDB itself, so upstream Polars column-building optimizations do not directly accelerate this application's write path.

The **Log** tab shows application diagnostics and the current log file path. Desktop and CLI runs also write logs under the per-user application data directory in `HawkScope/logs` (`hawkscope/logs` on Linux), outside the telemetry library. Import summaries include the file, outcome, bytes, fields, observations, elapsed time, and phase timings. Logs can contain local file paths and error details. The viewer keeps the latest 1,000 entries; disk files rotate at 4 MiB, with older files cleaned up on startup.

Inside **Import logs**, use **Add files** for WPILog or Hoot files, or **Add Hoot folder** for a native multi-bus run. Folder grouping preserves recording boundaries. Completed imports leave the pending list; partial groups remain available for recovery. Closing a finished batch dismisses its successful results. Catalog sessions are grouped by robot, then event or Practice.

## Run the CLI

Use `--no-default-features` to build and run without the desktop dependencies. Runtime setup above is still required for database operations.

```powershell
cargo run --locked --no-default-features -- --help
cargo run --locked --no-default-features -- --library ./hawk-library runtime
cargo run --locked --no-default-features -- --library ./hawk-library robot create --name "2026 competition robot" --season 2026 --team 2713
```

Copy `data.robot_id` from the JSON response, replace `ROBOT_ID` and the log path below, and run:

```powershell
cargo run --locked --no-default-features -- --library ./hawk-library import --robot ROBOT_ID --new-session "Practice" "C:/logs/practice.wpilog"
cargo run --locked --no-default-features -- --library ./hawk-library catalog sessions --robot ROBOT_ID
cargo run --locked --no-default-features -- --library ./hawk-library schema --robot ROBOT_ID
cargo run --locked --no-default-features -- --library ./hawk-library query --sql "SELECT * FROM catalog.sources"
```

For command-specific options, append `--help`, for example `cargo run --locked --no-default-features -- import --help`. CLI commands emit JSON by default.

## Development checks

After preparing the runtime, run:

```powershell
cargo fmt --all -- --check
cargo test --locked --no-default-features
cargo check --locked --features desktop
cargo test --locked --features desktop --lib
```

For a smaller test run, add a test-name filter after `--no-default-features`. Private-log verification is separate and requires the fixture paths described below.

## Build a standalone application

```powershell
cargo build --locked --release --features desktop
python scripts/package_application.py --binary target/release/hawk-scope.exe --output target/application
./target/application/hawk-scope.exe
```

Prepare the runtime first and choose an output directory that does not already exist. On Linux/macOS, omit `.exe`. Distribute the entire application directory, including `runtime/`. If the app reports missing runtime files, rerun `python scripts/package_runtime.py` for a source checkout, or ensure the installed executable has its packaged runtime beside it.

## Runtime and behavior reference

Offline WPILog import, robot/session discovery, and read-only analytical SQL using one DuckLake catalog with SQLite WAL. The shared Rust core serves the CLI and egui desktop. Story 2.1 is **accepted**: implementation, review and automated verification passed, and the user confirmed the desktop journey and remaining Windows bundle acceptance. Evidence is recorded in [runtime-baseline.md](docs/runtime-baseline.md).

Build with Rust 1.96.0 and native C/C++ build tools. Runtime packaging downloads pinned build inputs once; installed execution uses only local files:

```powershell
python scripts/package_runtime.py
cargo build --locked --no-default-features
cargo build --locked --features desktop
python scripts/package_application.py --binary target/debug/hawk-scope.exe --output target/application
```

The package command creates a new directory containing the executable, verified `runtime/<platform>/`, documentation, a hash manifest and, on Windows, app-local Visual C++ runtime DLLs. Its destination must not already exist. Use the executable without `.exe` on Linux/macOS; supply a release binary when preparing a release. Executables in the repository's target/debug or target/release build directories (including test deps) also find its runtime directory; `HAWK_SCOPE_RUNTIME` can explicitly select an extension directory. Missing or incompatible runtime files fail with an actionable error. The SQLite extension is rebuilt with SQLite 3.54.1 because the stock 2.0.0 extension embeds vulnerable SQLite 3.38.1. See the build evidence and pins in [runtime-baseline.md](docs/runtime-baseline.md).

The Windows bundle contains a repeatable installed CLI check. From its directory, run the following with a new evidence directory. It generates a synthetic log and records exact values, retention, duplicate handling, mutation rejection and runtime identity in `verification.json`; it does not delete or overwrite an existing library. Running this on the development host does not establish clean-host acceptance.

```powershell
powershell -NoProfile -File verification/verify-installed.ps1 -PackageDirectory . -EvidenceDirectory C:/HawkScope-acceptance
```

To repeat Windows clean-host verification, extract the bundle on a separate Windows x64 installation without the development checkout or build tools, take it offline, and run that check. Copy the disposable verifier fixture with `Copy-Item -LiteralPath C:/HawkScope-acceptance/acceptance.wpilog.unavailable -Destination C:/HawkScope-acceptance/desktop-acceptance.wpilog` (the verifier intentionally leaves its original import path unavailable). Then launch `./hawk-scope.exe --library C:/HawkScope-desktop-acceptance`, create a robot, import `C:/HawkScope-acceptance/desktop-acceptance.wpilog`, browse its fields, run SQL, close and reopen. Keep the generated `verification.json` and record the desktop outcome and tested Windows build. Use new directory names if either acceptance directory already exists.

```text
hawk-scope --library PATH robot create --name "2026 competition robot" --season 2026 --team 2713
hawk-scope --library PATH catalog robots
hawk-scope --library PATH import --robot ROBOT_ID source.wpilog
hawk-scope --library PATH catalog sessions --robot ROBOT_ID
hawk-scope --library PATH catalog sources
hawk-scope --library PATH schema --robot ROBOT_ID
hawk-scope --library PATH query --sql "SELECT * FROM catalog.sources"
hawk-scope --library PATH query --file analysis.sql
hawk-scope --library PATH runtime
hawk-scope --library PATH
hawk-scope --help
```

Query also accepts stdin when neither `--sql` nor `--file` is present. Running without a command opens the desktop (including double-clicking the executable); `--library PATH` optionally selects its library. Desktop support is enabled by default. Builds using `--no-default-features` have no GUI dependencies and require a command. `--help` (or `-h`) lists available commands and options. The desktop supports robot creation/selection, batch import (including multiple file drops), catalog/field inspection, editable SQL, results, and Cancel. Running work occurs on a background thread.

The default library is persistent per-user application data, independent of the working directory:

| Platform | Default library |
| --- | --- |
| Windows | `%LOCALAPPDATA%\HawkScope\library` |
| macOS | `~/Library/Application Support/HawkScope/library` |
| Linux | `$XDG_DATA_HOME/hawkscope/library`, or `~/.local/share/hawkscope/library` when unset or invalid |

`--help` shows the resolved default. `--library PATH` overrides it, including relative paths resolved from the working directory. Existing `./hawk-library` directories are not moved automatically; use `--library ./hawk-library` to continue using one. If the user data directory cannot be determined, supply `--library` explicitly.

The desktop has two fixed views: **Catalog** and **SQL**. Catalog groups sessions in a robot/season tree beside their fields and source details. Search and tree selection only affect browsing. Fields and results use plain selectable table cells. **Use in SQL** prepares explicit, editable SQL; the SQL view keeps one temporary buffer and its last completed result. Switching views preserves work. Export SQL writes a `.sql` file; unexported edits are protected when replacing SQL or closing the app. There is no saved-analysis or execution-history feature in this slice.

**Import logs** opens the native file picker and a nonmodal import window. Choose the explicit robot, or choose **Create robotâ€¦** inside its selector. New intake defaults to the newest-created robot. Closing the import window only hides it; the same top-row control reopens the pending operation or result. Running imports can be cancelled while catalog browsing and SQL remain usable. Successful and duplicate outcomes open the actual committed session after the catalog refreshes.

All command results use one JSON envelope on stdout: `api_version: 1`, `ok`, and `data` or a structured `error` with `code` and `message`. `--json` is accepted for scripts; JSON is already the default. Exit status is 0 for successful operations (including explicit result truncation), 1 for failure, 2 for invalid command arguments, and 130 for cancellation. Help/version output is plain text. A broken stdout pipe is an error and does not roll back an already committed import.

Robot IDs are explicit, season-specific identities; optional team metadata never assigns a robot. Discovery orders robots newest-created first. Same content under the same robot is skipped even after rename. Content already belonging to another robot returns `required_choice` with `details.destination_robot_id` and an ordered `details.owners` list of robot/source IDs, without publication or held locks. Pass `--allow-additional-robot` to import those bytes under the selected robot too; the desktop offers **Import under this robot too** for that attempt. Existing assignments and provenance remain unchanged. Subsequent imports skip to the selected robot's own source ID, even when other robots own the same content. Original bytes are copied, hashed, flushed, and retained; external files are never modified. Failed attempts can leave unpublished staging/original files. Maintenance reclaims known abandoned staging and obsolete derived files; explicit source deletion remains unavailable.

`schema` reports exact generated relations and field columns. Raw relations expose source, recording, session, robot, exact microsecond time and source observation sequence. A row represents one observation; null in another field means it was not sampled in that row. Entry reuse gets separate bindings. Unknown/custom payloads and schema observations remain binary, with their declared types and all control records retained. SQL alone selects data; desktop selection introduces no hidden predicate, alignment or filling.

Queries accept a single parsed SELECT/WITH statement and a documented conservative set of analytical functions in `src/core/query.rs`. The separate runtime attaches DuckLake read-only, disables extension autoload/install, restricts external access, locks configuration, and rejects indirect mutation functions. This is an application mutation boundary, not a hostile-SQL sandbox. Ordinary CTEs, joins, aggregates and windows are supported. Unsupported functions/results yield errors; cast unsupported output types explicitly. Fixed-size SQL ARRAY and nested UHUGEINT are rejected because this binding cannot encode them losslessly; WPILog arrays use supported variable-length LIST types.

BIGINT/UBIGINT/HUGEINT/DECIMAL values are decimal strings, BLOB is base64, arrays follow their element encodings, null is JSON null, and nonfinite floats are `NaN`, `Infinity`, or `-Infinity`. Column order and duplicate labels are preserved. Results cap at 10,000 rows and 16 MiB of serialized QueryResult JSON data by default (including column descriptors, row separators, execution identity and truncation metadata; the outer CLI envelope is excluded) (`--max-rows`, `--max-bytes`; maxima 1,000,000 and 64 MiB). Truncation has `complete: false` and `limit_reason`. SQL input caps at 1 MiB. Native query memory is limited to 2 GiB with four threads. The default query/discovery deadline is 120 seconds; imports allow 30 minutes (`--timeout-seconds` overrides either); writer contention waits at most five seconds and responds to cancellation. The desktop virtualizes all returned rows within the shared default limits and shows the actual truncation reason. Generated starter SQL has its own visible, editable `LIMIT`. Select a result cell to inspect its full typed/encoded value and copy the exact value; preview clipping does not alter the result.

```powershell
cargo fmt --all -- --check
cargo test --locked --no-default-features
cargo check --locked --features desktop
$env:HAWK_SCOPE_Q5 = 'PRIVATE_Q5_PATH'
$env:HAWK_SCOPE_PRACTICE = 'PRIVATE_PRACTICE_PATH'
powershell -NoProfile -File scripts/verify-story-2-1.ps1
```

The private-fixture check fails when either required fixture is unavailable; ordinary tests mark it explicitly ignored. Private logs, runtime binaries and generated telemetry are excluded from Git. The GPUI/SQLite experiment, its lockfile, tests and original README remain independently buildable in [historical/gpui](historical/gpui/README.md). Existing architecture/UX/experiment reports remain historical evidence.

Development verification policy: Windows x64 is the incremental acceptance target. Linux x64 and Apple Silicon macOS remain supported build/delivery targets; their runtime, native desktop and packaging verification is deferred to release preparation, not required for individual stories or epic handoffs. See the initiative development platform verification policy and `docs/runtime-baseline.md`.

CI runs Windows on pushes and pull requests. For release preparation, manually dispatch `Native catalog builds` with `all_platforms` enabled to run the full supported matrix.

Imports accept multiple paths: `hawk-scope --library PATH import --robot ROBOT_ID first.wpilog second.wpilog`. Files run in argument order with independent atomic publication. Single-file envelopes are unchanged. A successful batch returns `data: {complete: true, files: [...]}`. Each file has a display `path` (non-Unicode characters are replaced; array order identifies inputs) and `status`: `completed` with `data` (the imported/duplicate result), `failed` with `error`, or `not_attempted` with the stopping error. Mixed batches exit 1 with `error.code: batch_incomplete` and the complete ordered batch in `error.details`; cancellation exits 130 with `error.code: cancelled` and the same details. Ordinary file failures and unresolved choices do not stop later files. Cancellation, timeout, disk exhaustion (`disk_full`), and indeterminate publication stop further attempts. Committed successes are retained; retrying the same batch skips those sources. Commit acknowledgement failures are checked against the durable source marker; unavailable reconciliation remains `indeterminate`. Concurrent attempts prepare independently and serialize final identity checks and publication; held reader snapshots retain their original rows.


### Hoot intake and recording boundaries

Hawk Scope uses the raw reader from the `hoot-polars` Git revision pinned in `Cargo.toml`, with default features disabled. Application packages include its licenses and third-party notices under `licenses/hoot-polars`. Run `hawk-scope runtime` to see both decoder revisions.

Choose a destination explicitly for Hoot:

```powershell
hawk-scope --library ./library import --robot ROBOT_ID --new-session "Match 48" --run-directory ./run-a
hawk-scope --library ./library import --robot ROBOT_ID --session SESSION_ID --run-directory ./replay-b
hawk-scope --library ./library import --robot ROBOT_ID --new-session "Practice" ./rio.hoot
```

In desktop, use Import logs for `.hoot` or `.wpilog`, or More > Import Hoot run for a directory. Choose New session or Existing session; only sessions belonging to the chosen robot are accepted. Filename and Hoot header time are evidence for the human choice, never automatic match association.

An explicitly selected run directory groups its descendant Hoot bus files into one recording. Separate run imports attached to the same session retain separate recording IDs. Loose files each receive their own recording; their parent directories do not establish runs. Grouping does not align clocks: `_hs_source_time_us` remains the decoded recording timestamp, while header Unix seconds remain separate provenance.

Original bytes are retained. Query `catalog.source_provenance` for run directory, relative path, bus, header JSON and schema/unsupported-frame/recovered-tail diagnostics. Field metadata retains the full signal definition, including support status. HootReader raw updates preserve timestamp collisions, values, declared types and multiplicity. Order queries by `_hs_source_sequence` within a source; SQL without ORDER BY promises no ordering. Raw payloads use BLOB/base64, not lossy text. Unsupported records and recovered tails limit completeness; supported observations do not imply complete CAN decoding.

Deduplication remains robot-scoped. Retry preserves committed sources; `--allow-additional-robot` explicitly permits identical bytes under another robot. Batch errors contain per-file outcomes, so inspect committed successes before retrying. Empty failed or duplicate attempts do not create successful recording rows.

Fast verification uses tiny synthetic fixtures, including all value families and over 8192 colliding updates. The optional `small_real_hoot_matches_raw_reader` test compares one 81,920-byte Q48 rio fixture with the pinned raw reader. Constructed run layouts validate grouping but are not intact native/replay captures. Large-log, intact-native/replay provenance and cross-platform package acceptance remain follow-up checks.

### Mixed batch review and execution

The desktop import window keeps selected logs in order, with robot and session choices beside each item. Create robot opens the form at that item. The trash button removes an item from the pending import; it does not delete the file or previously imported data. Add the file again to restore it. Dropping files onto Catalog or SQL opens the same import window as the file picker.

Session edits reuse the file inspection instead of reading entire logs again. Import checks the files and catalog again before publication. The summary remains visible above the scrollable list, and individual logs show their current phase and progress. Creating or cancelling a robot form preserves selected files; changing a robot clears choices tied to the old robot. Resolve Hoot sessions and any additional-robot permission before importing. Hiding and reopening the window preserves progress and results; retry retains committed successes.

Headless clients use the same rules with a JSON manifest:

```text
hawk-scope --library PATH import-review --manifest batch.json
hawk-scope --library PATH import-execute --manifest batch.json
```

`import-review` publishes no sources and returns `data.groups`, each with its expanded `request`, `state` (`ready`, `decision`, or `excluded`), `files`, and `reasons`. Build the execution manifest from these returned requests to freeze declared-run membership, then edit its choices and execute. Files added to the run afterward stay outside that reviewed selection. Both commands accept manifests up to 1 MiB. Paths resolve relative to the command's working directory. Existing `import` flags remain supported.

```json
{
  "groups": [
    {"inputs": ["drive.wpilog"], "robot_id": "ROBOT_ID"},
    {
      "inputs": ["loose.hoot"],
      "robot_id": "ROBOT_ID",
      "destination": {"kind": "create_session", "label": "Practice"}
    },
    {
      "run_directory": "replay-run",
      "robot_id": "ROBOT_ID",
      "destination": {"kind": "attach_session", "session_id": "SESSION_ID"},
      "allow_additional_robot_for": "ROBOT_ID"
    },
    {"inputs": ["notes.txt"], "robot_id": "ROBOT_ID", "excluded": true}
  ]
}
```

Returned run requests include `run_expanded: true`: retain this flag to freeze membership, including an empty run. Older nonempty input lists remain frozen; directory-only requests without the flag expand once. Failure details include zero-based `group_index` and `requested_robot`, preserving other importer diagnostics.

Each group chooses its robot and optional new/attached session independently. Only `run_directory` declares a shared recording; loose files retain separate recordings. `allow_additional_robot_for` authorizes duplicate bytes only when it equals that group's `robot_id`, and final ownership checks still run under the publication locks. Unresolved and excluded groups never publish. Excluded entries return `not_attempted` with error code `excluded`; a batch containing them returns `batch_incomplete` even when every selected file succeeds. Execution retains ordered per-file outcomes using the batch envelope described above. After a partial failure, inspect every result before retrying; an indeterminate result requires reconciliation before another attempt. Retain the manifest and response for recovery across CLI processes.

Review considers identical bytes requested for different robots in viable pending groups as well as existing catalog ownership. Explicitly excluded inputs are not read, and excluded run directories are not traversed. Empty groups are invalid. When a loose group contains both committed content and new or repaired files, choose `attach_session` explicitly with the intended existing session ID before retrying. Review identifies existing session IDs; it never treats matching bytes or a session label as permission to attach new files. Duplicate-only retries skip committed content. Attached loose files retain separate recordings.

Ordinary manifest paths are JSON strings. Returned requests preserve non-Unicode paths using native path encodings instead of replacing their characters; retain those returned values unchanged on the same operating system. Human-readable per-file path labels are for display and may be lossy.

### Practice discovery and managed storage

The Catalog inspector lets you edit a practice name and comma-separated tags.
Names are trimmed and limited to 256 characters. Tags are trimmed, lowercased,
sorted and deduplicated (at most 32 tags, each at most 64 characters; no commas
or control characters). Save errors retain the draft. Competition sessions are
protected. Edits preserve robot, session, recording and source identities, raw
observations, retained originals, hashes and provenance.

The same offline operations are available through the JSON CLI contract:

```powershell
hawk-scope --library ./hawk-library practice --robot ROBOT_ID --session SESSION_ID --name "Drive tuning" --tag drivetrain --tag pid
hawk-scope --library ./hawk-library search "pid" --robot ROBOT_ID
hawk-scope --library ./hawk-library catalog recordings --robot ROBOT_ID
hawk-scope --library ./hawk-library catalog source_provenance --robot ROBOT_ID
hawk-scope --library ./hawk-library storage
```

`practice` replaces both the name and tag set; omit `--tag` to clear tags.
`search` uses the same case-insensitive substring matching as the desktop over
robot identity/name/season/team, session name/kind, event, match label/number and
tags. Session discovery includes normalized tags as a JSON array string and an
`explicit_name` flag. Source details disclose the contributing run directory,
relative path, bus, header and diagnostics; fields retain their source bindings.

More > Library details shows the actual canonical library path, a Copy action,
an asynchronous total managed-size measurement, and Open library folder with
Retry after an opener failure. `storage` returns `path`, `total_bytes` and
`skipped_links`. Size is the current sum of file lengths for all managed files,
including catalog, originals, data and staging; it is not a transactional or
allocated-disk measurement. Symbolic links and Windows reparse points are
excluded. Traversal is cancellable and bounded to one million entries and 128
levels, and reports access or traversal failures rather than partial success.
Desktop and CLI reject older formats without conversion. Backup, runtime and
storage inspection remain read-only.

Regenerate one source from its managed original with `hawk-scope --library PATH regenerate --source SOURCE_ID`. The JSON result includes its new revision and publication token. External import paths are never consulted. Regeneration verifies the retained SHA-256 and length, preserves all durable IDs, field bindings, provenance, practice metadata and interpretation associations, and atomically replaces only the source's telemetry and controls. Readers already open keep their snapshot.

Regeneration supports the current metadata schema, WPILog 1.0 with the current WPILog decoder, and Hoot compliancy 19 with the current Hoot decoder. Earlier library formats are rejected; import original logs into a new library. Unsupported versions and mismatched fields fail without changing committed data. Regeneration does not recreate missing schema, migrate decoder semantics, or reclaim files.

## Open a library

Current libraries require metadata schema 17, telemetry layout `typed_payload` version 1 and archive format 6. Only the current format is supported; earlier versions are rejected without migration. Import original logs into a new library when needed. Durable query relations are published by writers, and imports preserve raw-column order. Use `hawk-scope --library PATH repair` to reconstruct damaged definitions with supported ownership records.

## Measure lifecycle performance

Use disposable libraries and preserve the baseline executable, packaged runtime,
and input hashes before changing the build. `scripts/benchmark-lifecycle.py`
accepts a corpus manifest containing robots and verified WPILog source paths,
hashes, lengths, and expected observation counts; its module documentation lists
the fields. The output directory must not already exist.

```powershell
cargo build --release
cargo build --release --features lifecycle-benchmark --example lifecycle_benchmark --example fragmented_library
target/release/examples/fragmented_library.exe C:/bench/fragmented
python scripts/benchmark-lifecycle.py --executable target/release/hawk-scope.exe --manifest C:/bench/corpus-manifest.json --output C:/bench/candidate --baseline C:/bench/baseline/results.json --native-executable target/release/examples/lifecycle_benchmark.exe --fragmented-library C:/bench/fragmented
```

The runner measures five complete imports, duplicate passes, and first queries,
including CLI launch time per operation. Inputs are hashed before timing, so this
is warm-filesystem testing, not cold-disk testing. Baseline results require their
frozen `manifest.json` or `corpus-manifest.json` beside them. Median regressions
over 10% fail the run.

The optional native driver uses hidden, actually rendered frames. It measures
fresh-process launch through first catalog pixels (2-second limit), warm reloads
(1 second), and real Cancel import clicks during decoding and writing (250 ms to
visible feedback, 1 second to worker completion). An independent unit test checks
interruption inside active SQL. This feature is absent from normal builds.
The separate fragmented fixture verifies 8,393,984 observations across at least
128 telemetry files; it is not a recreation of the old 2,308-file layout.

## Back up and restore a local library

```powershell
hawk-scope --library ./hawk-library backup --destination ./library-backup
hawk-scope --library ./recovered-library restore --backup ./library-backup
```

Both destinations must be new directories with existing parent directories. Backup destinations must be outside the source library. Existing directories, even empty ones, are never replaced. Commands return the standard JSON envelope with the library ID, recovery-point sequence, table/original counts and published path. Backup and restore default to a 30-minute timeout; `--timeout-seconds` overrides it, and Ctrl+C cancels. Failed or cancelled operations clean up their private staging directory and never publish an incomplete destination.

Archive format 6 is a portable directory containing `manifest.json`, logical Parquet exports of every application table in every DuckLake schema, and all referenced managed originals. The manifest records logical column types, row counts, file lengths and SHA-256 hashes. Backup holds the lifecycle and writer locks over one read transaction and original-file copying. Other writers wait or report a bounded timeout; existing readers retain their snapshots. Unreferenced files, external import paths, intermediate staging, and historical query results are not recovery inputs.

Restore verifies archive paths (rejecting links), compatibility, file integrity, required tables, identity and original-file bindings before publishing a separate library. It executes no manifest-provided SQL. Format 6 supports the current metadata schema with the same DuckDB, DuckLake and SQLite extension runtime versions. Earlier archive and metadata versions are rejected without conversion. Incompatible archives are rejected without reinterpretation. Logical types that Parquet cannot preserve are rejected during backup. Keep the matching packaged runtime with long-lived backups. This integrity check detects damage, not authenticity: use backups from a trusted source.

Restored libraries preserve IDs, relationships, practice metadata, provenance, exact observations and derived telemetry. After restore, `search`, `catalog`, and `query` work without the source library or external files. `regenerate --source SOURCE_ID` can rebuild telemetry from restored originals under the decoder compatibility rules above. The private restored catalog's DuckLake data root is relocated to the final directory before publication; no staged data path is needed afterward.

Future durable entities must live in application tables so automatic table enumeration includes them. Their owning change must extend round-trip recovery acceptance with their types and relationships. New durable files outside the existing referenced-original convention must explicitly extend archive coverage and compatibility. Format 6 preserves application table data and logical column types, and restore reconstructs application-owned query views. Additional durable objects require explicit archive coverage before relying on them for recovery. Scheduling, cloud destinations and desktop backup controls are outside this feature.
## Share a library with a team

One machine serves the shared library. Everyone else keeps a full copy, works offline,
and syncs when they're online.

```powershell
# On the server: create a token per person, then serve on loopback behind a TLS proxy.
hawk-scope --library ./shared-library token create --name "Alex laptop"
hawk-scope --library ./shared-library serve --listen 127.0.0.1:8750

# On a laptop: save your token (paste it when asked), make an empty folder into a
# copy, then sync after offline work. The copy remembers its server.
hawk-scope sign-in --remote https://scope.example.org
hawk-scope --library ./team-copy sync join --remote https://scope.example.org
hawk-scope --library ./team-copy sync now
hawk-scope --library ./team-copy sync status
```

- **Signing in.** `sign-in` reads the token from standard input, checks it with the
  server, and saves it in the computer's keychain (Windows Credential Manager, macOS
  Keychain or the Secret Service on Linux) under the server address. `sign-out`
  removes it. `HAWK_SCOPE_TOKEN` takes precedence, for scripts and machines without a
  keychain. Addresses must use https, except for a server on the same computer.

- **Sync order.** `sync now` pushes this copy's imports and edits, then pulls. The
  server replays each edit with the same IDs. An edit made against data that changed
  meanwhile becomes a conflict: its local effect is replaced by the shared version,
  and it stays listed (`sync problems`) until someone dismisses it (`sync dismiss
  --id ID`). A copy can't pull while edits are unpushed.
- **In the app.** A copy shows a Sync button in the toolbar with the number of edits
  waiting or to review. Its window syncs with actual counts ("Downloading 4 of 12
  files"), lists conflicts and refused edits with a Dismiss button beside each, and
  asks for a token when the copy isn't signed in.
- **Content-derived IDs.** The same log imported on two laptops becomes one source.
- **What's shared.** Telemetry, sessions, mappings, alignments, names and knowledge.
  Query history stays on each machine. Regeneration isn't shared: the server
  regenerates its own data, and a copy's regeneration is replaced at the next pull.
- **Tokens.** `token create`, `token list` and `token revoke --id ID` manage personal
  tokens on the server's computer; people can also make their own on the `/tokens`
  page (below). Only hashes are stored, in `access.sqlite` beside the catalog, which
  never syncs. A token revoked on the page stops at once; one revoked with the CLI
  keeps working for up to a minute on a running server.

### Let agents use the shared library

Agents get the same discovery, query limits and envelope as the CLI in three ways:

| Who | How | Needs |
| --- | --- | --- |
| Someone with a copy | The `hawk-scope` skill calls the local CLI | The app; works offline |
| Claude Code without the app | The plugin's skill in remote mode | The plugin and a token |
| claude.ai or any MCP client | The `/mcp` connector | Nothing; sign in with Slack |

- **Claude Code plugin.** This repository is a plugin marketplace:
  `/plugin marketplace add <owner>/hawk-scope`, then `/plugin install hawk-scope@hawk-scope`.
  For remote mode set `HAWK_SCOPE_REMOTE=https://scope.example.org` and
  `HAWK_SCOPE_TOKEN` to a token from the `/tokens` page. The skill's helpers then call
  the HTTP API with the Python standard library and keep the same evidence files.
- **MCP connector.** Add `https://scope.example.org/mcp` as a custom connector. The
  client registers itself, sends you to Slack sign-in and an Allow page, and gets an
  hour-long token that it refreshes. Tools: `discover`, `find_fields`, `catalog`, `schema`,
  `search_sessions`, `query`, `history_*`, `knowledge_*` and `read_guide`, which serves
  the skill's own query, recipes, knowledge and history guides.
- **HTTP API.** `/v1/names`, `/v1/fields`, `/v1/catalog/{kind}`, `/v1/schema`, `/v1/search`,
  `/v1/query`, `/v1/history` (and `/v1/history/{id}/rerun`) and `/v1/knowledge`.
  `--query-slots` bounds how many queries run at once.

Sign-in needs the public address and the header your proxy sets after Slack sign-in:

```powershell
hawk-scope --library ./shared-library serve --listen 127.0.0.1:8750 `
  --public-url https://scope.example.org --sign-in-header X-Token-User-Email
```

Only `/oauth/authorize` and `/tokens` go through caddy-security; everything else
checks Hawk Scope tokens itself, because MCP clients can't follow a browser sign-in.
With caddy-security, inject the signed-in person into the header you named, and
remove any copy of that header a client sends:

```caddyfile
scope.example.org {
    request_header -X-Token-User-Email
    @signin path /oauth/authorize /tokens
    route @signin {
        authorize with slack_users   # your policy; it injects X-Token-User-Email
        reverse_proxy 127.0.0.1:8750
    }
    reverse_proxy 127.0.0.1:8750
}
```

### Library maintenance and compatibility

Run `hawk-scope --library C:\telemetry\library maintenance --json` when no readers,
imports, regeneration or backups are active. Maintenance takes the exclusive lifecycle
lock before the writer lock. Lock acquisition waits at most five seconds; close active
snapshots or finish other work and retry. A crashed process releases its OS locks;
never remove lock files or infer ownership from timestamps or process IDs.

Maintenance expires historical DuckLake snapshots except the latest and uses the
engine's scheduled-file cleanup API to reclaim obsolete derived files. Historical
query results are not retained. It also removes only regular staging files whose
names match the generated 32 lowercase hex ID plus `.wpilog` or `.hoot`. Unknown
entries, directories and links/reparse points are preserved with diagnostics. It does
not scan Parquet files to infer membership. All originals, including unreferenced
promoted originals, durable application records and current telemetry are preserved.
External inputs and backup staging outside the library are never cleanup targets.
Manual removal of managed originals is unsupported; there is no source deletion API
or UI, background scheduler or automatic cleanup.

The JSON report includes expired snapshot, removed file and reclaimed byte counts,
and diagnostics for skipped targets. Maintenance defaults to a 30-minute operation
timeout (`--timeout-seconds` overrides it); Ctrl+C cancels. Failure or cancellation
can leave partial reclamation or snapshot expiration committed. Error details report
observed partial progress; current data and originals remain usable and retry is safe.

This application reads and creates metadata schema **17** with telemetry layout
**typed_payload version 1**. Unknown metadata and layout versions are rejected
independently on the operation's attachment before application writes. Automatic
DuckLake migration is disabled. Errors keep versions and paths in details.
Use a matching application/runtime or rebuild older libraries from original logs.
Keep backups with their matching runtime. Maintenance is not a corruption-repair tool.

## Integrated catalog delivery

See the [current interpretation and Epic 4 handoff](docs/interpretation-handoff.md) for the current contracts, the bundled comparison verifier and the pending person-performed native acceptance journey.

See [catalog delivery and epic 3 handoff](docs/catalog-handoff.md) for packaged verification, named fixtures, operational budgets and the user-accepted native Windows checklist. The bundled verifier checks integrated catalog lifecycle operations; story 2.11 human acceptance was confirmed by the user on 2026-11-12.

## Sample-driven analytical queries

`names discover --robot ID` lists each robot's published relations, readable
column names, session and source keys and executable examples. `names find --robot
ID "shooter speed"` suggests columns from everyday words; common FRC synonyms such as
flywheel and shooter match each other. Tested queries for summaries, time above a
threshold, value changes and values at a moment are in
[the SQL recipes](skills/hawk-scope/sql-recipes.md). Each robot has three readable
views, quoted by its published name:

| View | One row per | Values |
| --- | --- | --- |
| `observations."<robot>"` | recorded value | sparse; null where another field was logged |
| `epochs."<robot>"` | session, source and timestamp | the last value logged at that time |
| `signals."<robot>"` | the same rows as `epochs` | each signal filled forward with `<name>_origin_time_us` |

Filter by `session_key` and `source_key`; other filters do not narrow the telemetry
read. Name only the signals you need. Comparing sessions requires an explicit
projection, UNION or JOIN; SQL alone selects data, independently of Catalog selection.
The [agent query guide](skills/hawk-scope/query-contract.md) has the full contract.

Each source file has one continuous clock. `signals` fills values in time order
within one session and source, and values logged late (common in Hoot logs) take
their place by time. Compute a value's age as `source_time_us - <name>_origin_time_us`.
There is no implicit expiry. Values from another source come only from the
documented cross-source query in the agent query guide.

The first successfully imported WPILog 1.0 or supported Hoot 19 in each session
declares its local reference. Its `session_time_us` is its original source time with
offset zero; file starts are never subtracted. Other sources have null
`session_time_us` unless clock evidence places them as described below. Selecting
another reference recomputes placement atomically. Relative identity alone does
not synchronize files. Regeneration and backup preserve the declaration and evidence.

Readable views use the same starting snapshot, exact value encodings, limits,
cancellation and read-only query boundary as the internal `raw.robot_ID` view.

### Equivalent field names

Select a field in Catalog and choose **Add shared name** (or **Edit shared names**).
Choose source fields on that robot, review their source/session/type/unit/meaning
and enter a signal name plus any other names, one per line. Shared names affect
analytical SQL only. Original field columns, raw queries and retained logs remain
unchanged. Save runs in the background; rerun SQL explicitly to use a later edit.

CLI uses the same operations. Discover field IDs and names before writing SQL:

```text
hawk-scope --library PATH catalog fields --robot ROBOT_ID
hawk-scope --library PATH robot signal --robot ROBOT_ID create --name speed --alias old_speed --alias new_speed --field OLD_FIELD_ID --field NEW_FIELD_ID
hawk-scope --library PATH robot signal --robot ROBOT_ID list
hawk-scope --library PATH catalog signal_names --robot ROBOT_ID
hawk-scope --library PATH robot signal --robot ROBOT_ID edit --signal SIGNAL_ID --expected-revision 1 --name speed --alias velocity --field OLD_FIELD_ID --field NEW_FIELD_ID
hawk-scope --library PATH robot signal --robot ROBOT_ID remove --signal SIGNAL_ID --expected-revision 2 --confirm SIGNAL_ID
```

Edits replace the full name, aliases and field membership. Each typed column can belong to one explicit mapping. An exact WPILog path identifies one signal per robot across matches. Hoot signals also include the CAN bus and device identity. Recorded units and meanings remain source metadata. A new SQL type adds a typed column under the same signal ID. Explicitly mapped columns must have the same SQL type.
Case-insensitive duplicate names, generated provenance collisions, reserved
`_hs_`, `f_`, `carried_` prefixes and cross-robot fields are rejected atomically.

Generated robot, session, source and field names keep their recorded spelling,
including case and punctuation such as `/Drive/Speed`. Only control characters
and surrounding spaces are removed. Names that differ only in case collide.

`names discover` includes each signal's names. A signal and its aliases are columns
of the robot's views. Quote column names as SQL identifiers, doubling embedded
double quotes. For example:

```sql
SELECT session_key, source_key, source_time_us, "speed", "speed_origin_time_us"
FROM signals."ROBOT"
WHERE session_key = 'SESSION_KEY'
ORDER BY source_key, source_time_us;
```

Every name selects the same latest value from any associated field, including the
last source sequence at equal timestamps. Filling stays within one session and
source. Mappings do not align sources or sessions.
A held query snapshot keeps its mapping and durable view definitions after another
client saves an edit.

A stale revision rejects saving/removal. Desktop retains the entire draft; refresh
the catalog, review current names and choose **Use current revision** before
saving again. Removal identifies the signal, robot and affected field/name counts
and requires confirmation. The library and its backups persist and validate
signal identities, revisions, aliases and direct field associations through
reopen, regeneration and backup/restore. Earlier metadata and archives are rejected
without mutation or conversion; there is no upgrade command or automatic migration.

`catalog alignments --robot ID` reports each source's offset, method,
measured residual, warning and evidence. `catalog sources` summarizes each source's method.

Only WPILog 1.0 `/SystemStats/EpochTimeMicros` int64 observations preceded by true
`/SystemStats/SystemTimeValid` boolean are epoch anchors. The wall clock is read
partway through each loop, so every anchor is late by a positive delay; a source's
epoch offset is its smallest epoch-minus-source value, and its uncertainty is how
far the 10-second minima drift above it after startup (3–6 ms on real matches).
Drift above 100 ms means the wall clock was stepped, and the anchors are refused.
Two sources with anchors are placed by the difference of their offsets.

Otherwise enable transitions place a source: the WPILog's `/DriverStation/Enabled`,
or a Hoot log's bus-level `RobotEnable` boolean (per-device Phoenix enable strings
only when that is missing). Same-direction edges within 100 ms are one event and an
event reversed within 100 ms is dropped. At least three events well inside the
overlap must pair in order within 100 ms at exactly one offset; the offset is the
median difference and its uncertainty the largest miss (18–34 ms on real matches).
Initial states are not transitions; periodic patterns remain ambiguous. Header
dates, names and recording membership never establish alignment. Uncertainty is
the measured spread of the evidence, not a bound on a delay both sources share.

Use the `snapshot_id` from discovery as the expected revision:

```text
hawk-scope --library PATH catalog alignments --robot ROBOT
hawk-scope --library PATH alignment --session SESSION --reference SOURCE --expected-revision REVISION
hawk-scope --library PATH alignment --session SESSION --expected-revision REVISION
```

The chosen reference source has relative offset zero. Both operations recompute
atomically and reject stale revisions. Discovery and desktop refresh show the
committed interpretation; an existing query result does not silently refresh.

Session time is source time plus offset. The cross-source query takes a strictly
earlier value inside the overlapping time ranges of placed sources. When several
sources log the signal at the same time, equal values give that value and different
values give null. Equal-time updates within a source keep sequence order. Unplaced
sources keep their own values. Raw telemetry is unchanged.

### Preview and apply an alignment correction

Discover source and field IDs with `catalog alignments` and `catalog fields`.
Save a request JSON outside the library (replace IDs with discovered values):

```json
{"session":"SESSION","source":"TARGET","field":"TARGET_FIELD","reference_source":"REFERENCE","reference_field":"REFERENCE_FIELD","proposal":{"method":"manual_offset","offset_us":-100}}
```

```powershell
hawk-scope --library LIB --json alignment-preview --request request.json --output review.html
hawk-scope --library LIB --json alignment-apply --artifact review.html --digest DIGEST_FROM_PREVIEW
```

Open `review.html` offline and review its before/after plots, observation table,
source IDs, proposed offset and digest before applying. Output must be a
new file outside the library. Preview never changes catalog metadata. Apply uses
the exact reviewed report and explicit digest; changed reports or stale catalog
inputs fail without changing alignment. The digest checks selection/integrity,
not authorship. Existing query snapshots remain unchanged.

For manual event matching use `{"method":"manual_event","reference_time_us":30,
"target_time_us":130}`. Times must identify observations of the selected fields.
For correlation use `{"method":"correlation","min_offset_us":-130,
"max_offset_us":-70,"step_us":10}`. Select compatible numeric measurements from the same recorded signal or from paths linked by an explicit signal mapping.
Correlation uses Pearson similarity on exact matching timestamps at each lag,
without interpolation; at least four pairs and half the smaller signal are
required. Each selected field allows 4096 samples and the range allows 1001
lags. Integer correlation values must fit exact double precision (absolute value
at most 2^53). Duplicate times, flat/nonfinite inputs, arithmetic overflow, and best-score
ties within 1e-9 are rejected. Similarity is not timing confidence. No drift or
automatic application occurs.

Manual/correlation placements keep measured uncertainty and residual unknown and
allow only source-local carry. New imports preserve corrections when the
source's time range and reference placement are unchanged. Explicit `alignment`
recomputation or reference selection clears corrections. Regeneration and backup
preserve accepted placements. Older application versions reject the new methods;
use this version when reopening or restoring corrected libraries.

## Headless agent skills

Use the portable Hawk Scope skill with Codex or Claude Code to discover a prepared
library and answer scoped questions through bounded CLI queries. See
[agent setup and verification](docs/agent-skills.md) for packaging, local installation,
evidence capture and the pending person-performed acceptance checks.

Ask for an offline HTML report to include findings, positional SVG charts, exact
results, executed SQL and source context in one movable file. The packaged
`write_report.py` renders retained query evidence without reopening the library.
Reports use unique files under `<output-root>/reports/` (current directory by
default), outside contributing libraries, with a 10,000-row / 16 MiB limit.
See [report setup and verification](docs/agent-skills.md#offline-analysis-reports).


### Sourced knowledge

Use `knowledge search --robot ID` or `--season YEAR` to recall applicable sourced
notes; `--all` is explicit maintenance inspection. Use `knowledge get --id ID` to
inspect retained evidence without executing SQL. Knowledge commands require an
explicit `--library PATH`. Create/update consume bounded JSON with stable operation
identities; updates require the expected revision. Knowledge requires metadata 12; archive 6 backups restore into new libraries. See [the knowledge handoff](docs/knowledge-handoff.md) and
[agent contract](skills/hawk-scope/knowledge-contract.md) for requests and recovery.

### Query history

Use **History** in SQL to search prior desktop and CLI queries and open one as an
editable draft. Existing edits require Cancel/Replace SQL; only **Run** executes it.
Previous results remain visible with their original provenance.

```text
hawk-scope --library PATH history search --text "battery" --limit 20
hawk-scope --library PATH history get --id ID
hawk-scope --library PATH history export-sql --id ID --output draft.sql
hawk-scope --library PATH history rerun --id ID
hawk-scope --library PATH history retry --operation-id OPERATION_ID
hawk-scope --library PATH history recover
```

History-save status is separate from query outcome. Save retries never execute
SQL. Search supports literal text, outcome, requested robot/session/source context,
and `--before` cursors for older pages. See [history handoff](docs/history-handoff.md)
for history behavior, recovery, limits and backup coverage.
