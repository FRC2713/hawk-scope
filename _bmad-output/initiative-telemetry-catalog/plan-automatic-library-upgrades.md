---
title: Open and upgrade existing libraries automatically
type: bugfix
ticket: ''
created: '2026-11-13'
status: built
baseline_revision: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [AGENTS.md]
---

<frozen-after-approval>
## Intent

Existing libraries fail every import because Hawk Scope now writes a different telemetry layout. Upgrade supported libraries automatically before normal desktop use or ordinary CLI operations, keeping the library directory and original logs unchanged. The user approved this approach and implementation in the conversation; do not request another plan approval.

Use DuckLake transactional DDL/DML to convert stored sparse observations into typed observations in replacement tables in the same catalog. Persist per-source progress and atomically publish the verified layout and application version. Present progress, cancellation, and retry without requiring commands, folder choices, or manual library switching.

## Boundaries & Constraints

Always preserve identities, metadata, revisions, timestamps, sequence, raw-column ordering, controls, original files, and exact values. Reuse existing lifecycle/writer locks, background jobs, decoder-independent stored data, and DuckLake cleanup. Preserve unrelated dirty workspace changes and do not commit them. User authorization covers implementation in this existing dirty workspace. Existing manual separate-destination migration remains available for explicit recovery/export; it must not automatically upgrade its origin first. Backup/runtime/storage inspection may remain read-only and must be documented clearly. Library::open can remain a cheap handle constructor: app/CLI startup explicitly invokes the upgrade coordinator before ordinary work. Core writers retain protective version checks.

Never add a generic migration platform, schema-diff tool, new dependency, wizard, dual-write system, automatic downgrade, folder swapping, or copied original-log archive. No live user-library upgrades as a test. Unknown future versions and invalid legacy data must fail without replacing the authoritative layout. Do not enable DuckLake engine-format upgrades as part of this application-layout change.

## I/O & Edge-Case Matrix

| Scenario | Expected behavior |
| --- | --- |
| Fresh or current library | No conversion; ordinary startup/import works. |
| Valid schema 1 | Same path and originals; exact stored observations and associations survive; import works after automatic upgrade. |
| Cancellation/interruption after a source commit | Old layout remains authoritative; next attempt resumes committed work without duplicates. |
| Failed final cutover | Table names and application version change together or neither changes; retry succeeds. |
| Invalid sparse rows or unsupported version | Actionable library-level error; old tables and original files preserved. |
| Concurrent app/CLI or maintenance | Existing exclusive lifecycle/writer coordination prevents conversion races; busy error allows retry. |
| Desktop upgrading or failed startup | No import/query/edit can start; updating phase and actual source counts, Cancel, and Retry are available; success loads catalog. |
| Ordinary CLI against schema 1 | Upgrade before operation; progress on stderr does not corrupt JSON stdout. Explicit migrate retains old behavior. |
</frozen-after-approval>

## Code Map

- `src/core/migration.rs`: current separate-directory migration, `legacy_raw_columns`, exact comparison helpers and small legacy test fixture. Reuse/refactor checks where practical, keeping existing migration tests valid. New in-place functionality may use a separate module to keep this file readable.
- `src/core/storage.rs`: cheap `Library::open`, `connect_inner`, schema validation, typed table SQL, shared/exclusive lifecycle locks and writer lock. `connect(false)` rejects schema 1; privileged upgrade uses validated read plus controlled internal connection, not recursive upgrade in connect.
- `src/core/import/regenerate.rs`: existing migration re-decodes originals; automatic conversion should instead use typed SQL from old tables. Current sparse contract is exactly one populated field per observation, with per-field binding by source.
- `src/core/maintenance.rs`: exclusive lifecycle protects snapshot expiration and cleanup. Completed upgrades should not leave active extra telemetry tables that violate backup/migration inventory. Interrupted staging must coexist safely with read-only inspection and explicit migration, or refuse clearly.
- `src/desktop.rs`: `Desktop::new/reload`, `catalog_job`, `poll`, cancellation and busy state. Reuse jobs and progress channels. Gate startup on successful upgrade; avoid taking exclusive upgrade locks on every ordinary refresh once ready.
- `src/desktop/catalog.rs`, `src/desktop/tests.rs`: catalog loading/error rendering and headless egui interaction tests. Review rendered labels in context; audience is robot-log users opening a library, short action labels such as “Updating library”, “12 of 48 logs”, “Cancel”, “Retry”.
- `src/cli.rs`: dispatch after Library::open and before ordinary operations; preserve explicit Migrate and read-only recovery operations.
- `README.md`, `docs/catalog-handoff.md`: update documented normal upgrade path and remaining explicit command.

## Tasks & Acceptance

- [x] Implement a small supported-upgrade coordinator with a no-op fast path and progress phases/counts.
- [x] Convert legacy data into internal staged tables via typed SQL; preserve exactness and validate malformed/null/duplicate rows. Store checkpoints with converted rows in the same transaction. Verify resumed checkpoints against the immutable legacy source; bind progress to captured library identity/state.
- [x] Under exclusive lifecycle and writer coordination, validate all staged data, then rename/drop obsolete active tables, create required ordering/layout metadata, and update version in a single final transaction. Retain historical data through DuckLake until normal cleanup, without claiming snapshots are independent backups. Cancellation before cutover leaves authoritative old data usable; interruption during cutover is atomic.
- [x] Wire desktop startup/retry and CLI preparation; keep UI responsive, disable dependent actions until ready, and automatically load normal workspace after success.
- [x] Add small meaningful regression and failure-injection tests, and refresh documentation.

Given a valid old library, when opened in the desktop or used by an ordinary CLI command, then it upgrades at the same path and accepts new imports without manual migration.

Given interruption, invalid data, or contention, when conversion cannot finish, then the old authoritative data and originals remain intact and the user can retry without duplicate conversion.

Given current or empty libraries, when opened, then startup remains functional without unnecessary exclusive coordination.

## Implementation Notes

Approved research direction uses DuckLake transactional schema/data changes, source checkpoints, and one atomic final cutover. The pinned packaged runtime must prove these properties; docs alone are insufficient. Use compact synthetic data rather than user's 80 MB+ logs. Existing code has many unrelated uncommitted changes; preserve all of them. Implementer may adjust internal staging representation to fit the pinned runtime while preserving the specified behavior.

## Plan Change Log

## Review Triage Log

Independent quick review: no findings. Parent inspection confirmed startup gating, per-source transactional checkpoints, exact-value verification and final table/version transaction. No deferred findings.

## Verification

- `cargo fmt --check`
- Targeted library upgrade tests covering all core matrix scenarios on the packaged DuckLake runtime.
- Targeted rendered desktop upgrade/cancel/retry/gating tests.
- Targeted CLI auto-upgrade/JSON and explicit-migration behavior tests.
- Existing migration, catalog, and affected storage/backup tests to catch compatibility regressions. Record exact commands/results here; failures remain unfinished work. Avoid concurrent cargo processes and oversized private-fixture tests.

### Implementation verification, 2026-11-13

- `cargo fmt --check`: passed.
- `cargo test --lib core::upgrade --no-default-features`: initial six upgrade tests passed (25.63s).
- `cargo test --lib core::`: 42 passed (70.51s), including existing migration, storage, backup, maintenance and query tests. Subsequent changes were confined to upgrade performance and its tests; the final upgrade suite below verifies them.
- `cargo test --lib core::upgrade`: final eight tests passed (29.28s). Covers empty/current/future versions; lifecycle and writer busy errors followed by successful retry; all payload types, scalar/list NaN and signed-zero bits, empty lists and integers above 2^53; exact source-checkpoint resume without a supported decoder; malformed/null/duplicate rows; changed metadata/checkpoints; continued import; backup/migrate refusal during interrupted updates; and final cutover failure after both table renames and version update, followed by successful rollback/retry.
- `cargo test --lib wide_legacy_library_upgrades_with_shallow_validation_expression`: passed with 1,006 fields and six rows. Balanced validation avoids expression-depth limits. Empty-field pruning reduced this isolated check from 117.79s to 19.23s; the final eight-test run also includes batched raw-order publishing.
- `cargo test --lib desktop::tests`: 47 passed (37.62s), including real legacy startup and rendered update counts, Cancel, Retry and workspace gating.
- `cargo test --test cli cli_auto_upgrade_keeps_json_clean_and_explicit_migrate_keeps_origin`: one passed (10.48s); explicit migration leaves origin at schema 1, then ordinary CLI query updates it at the same path, with clean JSON stdout and progress on stderr.
- `cargo test --test catalog`: 16 passed (39.13s).

Initial test-only failures were corrected: the all-types fixture needed WPILog string-array count prefixes, and schema INTEGER assertions needed numeric JSON values. All final checks pass. Tests used temporary synthetic libraries and the packaged runtime; no live library was opened or upgraded. No commits were made and unrelated workspace edits were preserved.

The implementation intentionally refuses backup and explicit separate-directory migration while upgrade staging exists; ordinary opening resumes it. Runtime/storage inspection and core read-only queries remain available. Historical DuckLake snapshots are retained until normal cleanup and are not independent backups. Production-size performance was not benchmarked.

Final whitespace check (`git diff --check`) passed. Debug application binary was built during integration verification. Changes remain uncommitted because this implementation builds on substantial preexisting uncommitted storage work; unrelated edits were preserved.


### Cancellation follow-up

Real-library use exposed excessive per-populated-field conversion/verification cost and delayed, misleading cancellation feedback. Added immediate Cancelling state, normal Update cancelled outcome, upgrade-boundary normalization of interrupted database errors to the requested cancellation/timeout, and cancellation checks between field operations and control-row serialization.

Passed: `cargo fmt --check`, `cargo test --lib cancelled_upgrade_reports_cancellation_instead_of_database_error`, `cargo test --lib startup_update_renders_counts_cancel_retry_and_gates_workspace`, and `cargo build`. The running release process was left untouched; the debug executable contains this correction. These checks do not establish bounded cancellation latency inside DuckDB or fix the outstanding populated-data upgrade performance problem.


## Approved performance repair — 2026-11-13

User reported minutes at 0/7, delayed Cancel and a raw interrupt error; cancellation UI/classification was patched, but per-populated-field conversion and verification remain unacceptable. User now explicitly authorizes fixing bulk conversion performance. Implement this repair using the existing plan's preservation/atomicity/resume constraints. The work is authorized in the dirty workspace; no additional approval or live-library migration is needed.

### Implementation handoff

- Replace observed_fields/per-field INSERT SELECT and per-field verification in `src/core/upgrade.rs`. Exploit the validated legacy invariant of exactly one populated field per row: generate a flat CASE for field_id and typed COALESCE/CASE expressions for each payload column, projecting only fields owned by this source. Aim for one source scan/conversion, not UNION ALL branches or queries per field. Do not turn this into a new framework. Keep scalar/array exact types and field ownership. Handle no-field/empty sources and typed NULL outputs explicitly.
- Verify in bulk. Prefer database-side verification if the pinned runtime can establish exact values, multiplicity, ordering identity and float/list bit fidelity without a large custom mechanism. A bounded fixed-width pair of ordered streams compared exactly once per source is an acceptable fallback if measured performant; never keep per-field scans, and never weaken existing exact NaN/signed-zero/list checks or silently accept extra rows. Ordinary SQL equality/hash alone does not establish floating-bit equality. Test bit fidelity independently against expected values, not merely that the upgrader accepts its own output.
- Reuse the existing in-place checkpoint schema/manifest so interrupted real upgrades can resume with the new code. Do not require user deletion or a new destination. Preserve per-source transaction plus final atomic cutover. Existing upgrade_state snapshot comparison must remain compatible with old checkpoints unless a documented, safe restart strategy is actually necessary.
- Emit honest phases before expensive operations, e.g. Converting log / Checking log, alongside completed/total logs; avoid pretending 0 complete means no activity. Keep Cancel immediate feedback and interruption normalization. Check actual long-query cancellation with a bounded small stress fixture and retain rollback/retry coverage. Fix cancellation checks/worker scope if actual tests expose gaps; do not claim constant latency DuckDB cannot guarantee.
- Add compact populated performance fixtures (hundreds of populated fields, tens/hundreds of thousands of observations, not merely empty columns). Measure old vs new on the SAME fixture and same build profile/runtime; preserve old-path comparison as test/benchmark-only code or a temporary source snapshot, not production. Record end-to-end and conversion/verification timings, rows, fields, profile and memory if available. Avoid timing assertions that will flake in normal CI; test query shape/operation scaling where sensible. Use a bounded release benchmark and measure a larger populated workload only after a small baseline passes. Read-only inspection of real library metadata is allowed if useful, but NEVER invoke ordinary CLI query on it (it auto-upgrades), mutate it, or benchmark against it. No production-size private file decode needed.
- Keep existing all-types, interrupted resume, final rollback, busy, corruption, desktop/CLI startup tests passing; only rerun affected suites. Add/adjust relevant tests for multi-source/mixed types, exact-bit corruption detection, old checkpoint resume, populated scale and actual cancellation.
- Build an optimized usable executable after tests (user runs target/release/hawk-scope.exe). If Windows locks that exe, do not kill user process; build to an alternate output artifact using cargo rustc link output or another minimal safe means, or report replacement blocked after completing implementation/testing. Do not launch against the user's library.
- Update README/handoff only where behavior changes, and append concise measurement evidence and exact test commands/results to this plan. No commits of preexisting work. Return completed implementation, measurements and limitations for independent review.

### Performance repair acceptance

Given populated legacy data, upgrading uses a bounded number of source-level database operations independent of signal count, with a measured material end-to-end speedup on an identical representative fixture. Given old interrupted staging, retry succeeds without new folder/manual cleanup. Given cancellation during actual SQL work, the operation returns cancellation, rolls back unfinished work and can retry. Given float/array/large integer values or corrupted checkpoints, exact preservation remains enforced. Existing imported sessions, original files and library path stay unchanged.

### Performance repair evidence — 2026-11-13

Implemented one flat source projection (CASE field identity and native typed payload expressions) per conversion. Verification compares one pair of ordered, fixed-width streams with the existing bit-exact scalar/list comparator; expected row counts and source ownership are also checked. The old per-field implementation exists only in `#[cfg(test)]` benchmark/resume support. Snapshot/checkpoint representation and application version remain unchanged.

Progress now distinguishes Converting log and Checking log, with explicitly completed log counts. Immediate Cancelling / Update cancelled behavior and interrupt normalization remain intact. Diagnostics record phase and total elapsed time.

Controlled release measurements used deterministic populated sparse tables with separate committed Parquet fragments, not private logs. Fixture preparation is excluded; total includes the complete upgrade coordinator, validation, commits and cutover. Old/new runs used the same generator, values, dimensions, build profile and packaged runtime (Windows AMD64, DuckDB v2.0.0, SQLite 3.54.1; runtime manifest DuckLake SHA-256 `7911b129dc10b725c7d8ba59b840f5dadf64622f751ebed250aa9d28242b1bbf`). Verification timing includes checkpoint publication.

| Observations / fields / fragments | Path | Total | Conversion | Verification + checkpoint |
| --- | --- | ---: | ---: | ---: |
| 32,768 / 128 / 16 | Old per-field | 11.486 s | 2.329 s | 7.637 s |
| 32,768 / 128 / 16 | Bulk | 1.731 s | 0.082 s | 0.183 s |
| 1,048,576 / 256 / 64 | Old per-field | 56.951 s | 15.892 s | 37.331 s |
| 1,048,576 / 256 / 64 | Bulk | 7.136 s | 0.764 s | 2.701 s |

This is 6.6x and 8.0x end-to-end improvement. Larger-fixture verification was 37.9% of total, so an additional custom Arrow comparator was not warranted. A mid-run OS sample reported 696 MiB peak working set for the benchmark process, including fixture setup; memory was not profiled per phase or path. Timings are representative measurements, not CI assertions or promises for the real library.

Commands and results:

- `cargo test --release --lib benchmark_populated_upgrade -- --ignored --nocapture`: small comparison passed (24.28 s including fixture preparation).
- With `HAWK_UPGRADE_FIELDS=256`, `HAWK_UPGRADE_ROWS=1048576`, `HAWK_UPGRADE_FRAGMENTS=64`, the same release benchmark command passed (122.34 s including both fixture preparations). Each upgrade has a 300-second limit. The larger comparison was run only after the small comparison passed.
- `cargo test --lib core::upgrade -- --nocapture`: final 15 tests passed, 1 explicit benchmark ignored (62.05 s). Includes populated fragmented data, old per-field checkpoints across mixed-type sources, empty sources, malformed field types, expected scalar/list float bits after reopen, native bit-corruption rejection, tiny-source persisted NaNs, final rollback, contention, invalid rows, and cancellation/rollback/retry during actual populated SQL.
- Actual SQL cancellation on 131,072 observations / 256 fields returned after 137 ms from conversion-phase entry in the final debug run, including a 20 ms delayed request. A preceding release run measured 60 ms. Unfinished staged rows and checkpoints were absent, and retry succeeded. This does not promise constant DuckDB cancellation latency under all I/O/commit conditions.
- `cargo test --lib startup_`: 2 passed (8.31 s), including actual legacy startup and rendered completed counts, Cancel, Cancelling, normal cancellation, Retry and workspace gating.
- `cargo test --test cli cli_auto_upgrade_keeps_json_clean_and_explicit_migrate_keeps_origin`: 1 passed (9.57 s).
- `cargo fmt --check` and `git diff --check`: passed.

The new native corruption fixture exposed a separate pinned-runtime preservation issue: SQLite-backed tiny-write inlining normalized noncanonical NaN bits at commit, after in-transaction verification. A six-row legacy fixture proved `0x7ff8000000000042` became `0x7ff8000000000000` after a successful cutover. Replacement tables now receive table-scoped `data_inlining_row_limit=0`, including on resume; unrelated library settings are untouched. The regression now checks the original persisted bits and the final value after reopening. Already-corrupted completed checkpoints still fail exact comparison rather than publish silently. [DuckLake documents the inlining controls](https://ducklake.select/docs/stable/duckdb/advanced_features/data_inlining); NaN normalization was established by the local pinned-runtime test. The benchmark workloads exceed the inlining threshold; the later preservation fix adds a scoped table-option operation without changing their measured bulk conversion/verification algorithm.

No live library was upgraded, no private file was decoded, and no commits were made. Production-scale elapsed time and per-phase peak memory remain unmeasured.

- `cargo build --release`: passed (1m 57s). Updated optimized executable: `target/release/hawk-scope.exe`. The executable was not launched against the user's library.


Performance repair final review: independent quick review reported no findings. Parent inspected the scoped diff and verified the rebuilt release executable runs `--version` successfully. `target/release/hawk-scope.exe` was rebuilt at 2026-11-13 16:51:28 local time (70,632,960 bytes). No findings deferred from this review. Existing dirty work and user library remain intact; no commit was made.
