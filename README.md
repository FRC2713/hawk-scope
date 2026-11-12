# Hawk Scope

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

**Import log** opens the native file picker and a nonmodal import window. Choose the explicit robot, or choose **Create robotâ€¦** inside its selector. New intake defaults to the newest-created robot. Closing the import window only hides it; the same top-row control reopens the pending operation or result. Running imports can be cancelled while catalog browsing and SQL remain usable. Successful and duplicate outcomes open the actual committed session after the catalog refreshes.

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

Hoot decoding is built in: the raw reader is vendored from `hoot-polars@9e61d0695fd5b401fec48f2626d124a1d74bd984`, MIT OR Apache-2.0. See `vendor/hoot-reader/UPSTREAM.md`; packages include its licenses/notices. `runtime` reports both decoder identities.

Choose a destination explicitly for Hoot:

```powershell
hawk-scope --library ./library import --robot ROBOT_ID --new-session "Match 48" --run-directory ./run-a
hawk-scope --library ./library import --robot ROBOT_ID --session SESSION_ID --run-directory ./replay-b
hawk-scope --library ./library import --robot ROBOT_ID --new-session "Practice" ./rio.hoot
```

In desktop, use Import log for `.hoot` or `.wpilog`, or More > Import Hoot run for a directory. Choose Create session or Attach to session; only sessions belonging to the chosen robot are accepted. Filename and Hoot header time are evidence for the human choice, never automatic match association.

An explicitly selected run directory groups its descendant Hoot bus files into one recording. Separate run imports attached to the same session retain separate recording IDs. Loose files each receive their own recording; their parent directories do not establish runs. Grouping does not align clocks: `_hs_source_time_us` remains the decoded recording timestamp, while header Unix seconds remain separate provenance.

Original bytes are retained. Query `catalog.source_provenance` for run directory, relative path, bus, header JSON and schema/unsupported-frame/recovered-tail diagnostics. Field metadata retains the full signal definition, including support status. HootReader raw updates preserve timestamp collisions, values, declared types and multiplicity. Order queries by `_hs_source_sequence` within a source; SQL without ORDER BY promises no ordering. Raw payloads use BLOB/base64, not lossy text. Unsupported records and recovered tails limit completeness; supported observations do not imply complete CAN decoding.

Deduplication remains robot-scoped. Retry preserves committed sources; `--allow-additional-robot` explicitly permits identical bytes under another robot. Batch errors contain per-file outcomes, so inspect committed successes before retrying. Empty failed or duplicate attempts do not create successful recording rows.

Fast verification uses tiny synthetic fixtures, including all value families and over 8192 colliding updates. The optional `small_real_hoot_matches_raw_reader` test compares one 81,920-byte Q48 rio fixture with the pinned raw reader. Constructed run layouts validate grouping but are not intact native/replay captures. Large-log, intact-native/replay provenance and cross-platform package acceptance remain follow-up checks.

### Mixed batch review and execution

The desktop import window retains a mixed batch, its per-group choices, and every file result when hidden and reopened. Groups appear as ready, decision required, or excluded. Creating or cancelling a robot form preserves intake; changing a target robot clears choices tied to the old target. Resolve Hoot destinations and additional-robot permission before importing. Retry retains committed successes and skips their bytes under the same robot.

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
Existing catalogs remain readable without a write; the additive metadata table
is created when the next mutation initializes the catalog.

Regenerate one source from its managed original with `hawk-scope --library PATH regenerate --source SOURCE_ID`. The JSON result includes its new revision and publication token. External import paths are never consulted. Regeneration verifies the retained SHA-256 and length, preserves all durable IDs, field bindings, provenance, practice metadata and interpretation associations, and atomically replaces only the source's telemetry and controls. Readers already open keep their snapshot.

Compatibility is deliberately limited to catalog schema 1, WPILog 1.0 with the current WPILog decoder, and Hoot compliancy 19 with the current Hoot decoder. Unsupported versions and mismatched fields fail without changing committed data. Regeneration does not recreate missing schema, migrate decoder semantics, or reclaim files.

## Back up and restore a local library

```powershell
hawk-scope --library ./hawk-library backup --destination ./library-backup
hawk-scope --library ./recovered-library restore --backup ./library-backup
```

Both destinations must be new directories with existing parent directories. Backup destinations must be outside the source library. Existing directories, even empty ones, are never replaced. Commands return the standard JSON envelope with the library ID, recovery-point sequence, table/original counts and published path. Backup and restore default to a 30-minute timeout; `--timeout-seconds` overrides it, and Ctrl+C cancels. Failed or cancelled operations clean up their private staging directory and never publish an incomplete destination.

Archive format 1 is a portable directory containing `manifest.json`, logical Parquet exports of every application table in every DuckLake schema, and all referenced managed originals. The manifest records logical column types, row counts, file lengths and SHA-256 hashes. Backup holds the lifecycle and writer locks over one read transaction and original-file copying. Other writers wait or report a bounded timeout; existing readers retain their snapshots. Unreferenced files, external import paths, intermediate staging, and historical query results are not recovery inputs.

Restore verifies archive paths (rejecting links), compatibility, file integrity, required tables, identity and original-file bindings before publishing a separate library. It executes no manifest-provided SQL. Format 1 requires catalog schema 1 and the same DuckDB, DuckLake and SQLite extension runtime versions; incompatible archives are rejected without migration. Logical types that Parquet cannot preserve are rejected during backup. Keep the matching packaged runtime with long-lived backups. This integrity check detects damage, not authenticity: use backups from a trusted source.

Restored libraries preserve IDs, relationships, practice metadata, provenance, exact observations and derived telemetry. After restore, `search`, `catalog`, and `query` work without the source library or external files. `regenerate --source SOURCE_ID` can rebuild telemetry from restored originals under the decoder compatibility rules above. The private restored catalog's DuckLake data root is relocated to the final directory before publication; no staged data path is needed afterward.

Future durable entities must live in application tables so automatic table enumeration includes them. Their owning change must extend round-trip recovery acceptance with their types and relationships. New durable files outside the existing referenced-original convention must explicitly extend archive coverage and compatibility. Format 1 preserves table data and logical column types; adding constraints, defaults, views, sequences, or other durable database objects requires an archive-format extension before relying on them for recovery. Scheduling, cloud destinations and desktop backup controls are outside this feature.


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

This application supports library schema **1**, including older schema-1 libraries
without optional practice metadata. Unsupported or malformed library versions are
rejected through a read-only preflight before writable attachment, staging or schema
initialization. Automatic DuckLake migration is disabled. An `unsupported_schema`
error reports the library path, found version and supported version. Use a matching
application and packaged runtime, or restore a compatible backup into a new directory;
do not edit version records to force an upgrade. Keep backups with their matching
runtime. Library maintenance is not a migration or corruption-repair tool.

## Integrated catalog delivery

See [catalog delivery and epic 3 handoff](docs/catalog-handoff.md) for packaged verification, named fixtures, operational budgets and the user-accepted native Windows checklist. The bundled verifier checks integrated catalog lifecycle operations; story 2.11 human acceptance was confirmed by the user on 2026-11-12.
