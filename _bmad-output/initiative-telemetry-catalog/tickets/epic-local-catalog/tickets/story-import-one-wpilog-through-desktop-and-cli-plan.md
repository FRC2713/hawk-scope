---
title: 'Import one WPILog through desktop and CLI'
type: 'feature'
ticket: 1
created: '2026-11-11'
status: blocked
baseline_revision: '644d7a986ebb3a845a9e6aed23ecae92c608c058'
route: 'full'
route_source: 'auto'
risk: 'high'
review: ''
review_source: ''
lenses_ran: []
review_loop_iteration: 0
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/tickets/story-import-one-wpilog-through-desktop-and-cli.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/storage-contract-proposal.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/query-cli-contract-proposal.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/fixture-inspection.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md'
warnings: [oversized]
deferred: []
blocked_at: "2026-11-11"
blocked_reason: "implementation verification incomplete: Windows native human desktop journey and Windows clean-host packaging remain unverified; Linux/macOS checks are deferred to release preparation"
---

<intent-contract>

## Intent

**Problem:** Hawk Scope has only a synthetic GPUI/SQLite prototype. Analysts need the first real, offline WPILog import/discovery/raw-query journey in CLI and egui.

**Approach:** Implement shared Rust application services with retained originals, one DuckLake catalog backed by SQLite-WAL, faithful pinned wpilog-polars decoding, process coordination, read-only analytical SQL, exact structured CLI output, and an egui catalog shell. All nine requirements of the context story are binding acceptance.

## Boundaries & Constraints

**Always:** Explicit season-specific robot identity; newest-created default; durable IDs, source provenance and change sequence. Original bytes retained and external files untouched. Source rows and telemetry publish atomically; final duplicate check and publication serialize across processes. Query snapshots retain membership and files. Offline minimal packaged extensions; shared enforced read-only service, bounded cancellable waits and queries. Pin and record actual dependency/runtime builds, SQLite WAL mode and WAL-reset fix. Preserve historical GPUI evidence. GUI-free core/CLI builds.

**Never:** Aggregate equal-time observations, forward-fill, align, silently reassign cross-robot duplicates, claim hostile-SQL sandboxing, publish partial imports, replace DuckLake with another backend, commit private logs, or claim missing platform/human checks passed. Hoot, REV, charts, saved analysis/history, full batch/resolution UX, regeneration, backup and cleanup operations are later work.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Real import | Empty library, explicit robot, Q5/practice | Byte-identical originals, Q5 match metadata, one practice session, persistent associations | Actionable import failure |
| Decoder fidelity | Repeated timestamps, entry reuse, scalars/arrays/custom/schema records, supported incomplete tail | Same observation values/types/order/timestamps as pinned record API; payload/schema retained | Decoder error remains unpublished |
| Publication failure | Existing source, injected read/decode/write fault or cancellation/termination | Existing data usable; no successful partial source | Reconcile uncertain commit by durable identity before retry or indeterminate |
| Duplicates | Renamed same bytes, same name changed bytes, cross-robot same bytes | Same-robot skip; changed bytes eligible; cross-robot required-choice without publication | Serialized fresh check prevents racing duplicates |
| Raw queries | Reads, invalid SQL/IDs, exact integer/blob/list/null, result limit/timeout/cancel | Shared discovery and exact typed results, explicit truncation | Actionable invalid/busy/cancel/timeout errors, never empty success |
| Query mutation | Direct DML/DDL, external writes, reachable indirect helpers | Reject through shared actual runtime; data/schema unchanged | Structured rejection |
| Concurrent processes | Held reader and distinct publishing writer; held writer | Original reader snapshot stable; later query sees new source; no file reclamation | Bounded cancellable writer busy result |

</intent-contract>

## Code Map

- `Cargo.toml`, `Cargo.lock`: current single package mandates GPUI and SQLite; split dependency graph into independent core/CLI and optional egui desktop. Preserve old code in historical package/examples with its existing evidence.
- `src/data.rs`: synthetic in-memory SQLite; cancellation concept only is reusable, not storage or read-only enforcement. `src/main.rs`: replace prototype command dispatch. `src/ui.rs`, `src/chart.rs`, `src/telemetry_plot.rs`: GPUI evidence to preserve.
- `tests/cli.rs`, `tests/windows_interrupt.py`: existing process/cancellation patterns. `.github/workflows/build.yml`: existing three-OS matrix needs production checks.
- `../wpilog-polars/src/datalog.rs`: public DataLogReader record API preserves order, typed values and incomplete-tail behavior. Pin clean revision fb2a65bae3a825692f5dfb43dd1f102385208977 from https://github.com/willtoth/wpilog-polars. High-level DataFrame converter groups timestamps: do not use it as multiplicity oracle.
- Real Q5: `C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q5/akit_26-03-14_16-24-15_marea_q5.wpilog`; practice: `C:/Users/wtoth/Downloads/2713_logs/Practices/2024-W38/Log_24-09-18_14-06-58.wpilog`. Configure private fixture paths through environment.

## Tasks & Acceptance

**Execution:**
- [ ] `Cargo.toml`, `Cargo.lock`, `historical/gpui/` -- preserve prototype, establish production core/CLI and optional desktop, resolve latest stable compatible dependencies and reproducible decoder pin.
- [ ] `src/core/storage.rs`, `src/core/locking.rs` -- implement DuckLake application records, per-robot typed telemetry, raw attribution views, SQLite-WAL initialization, lifecycle-then-writer OS locks, stable IDs/revisions and snapshot lifetime. Durable records stay in DuckLake; transient UI preferences separate.
- [ ] `src/core/import.rs` -- copy/hash/decode staging with record-level wpilog-polars, entry lifecycle/schema retention and event metadata; flush/promote original before atomic publication; reconcile uncertain outcomes and serialize duplicate checks.
- [ ] `src/core/query.rs`, `src/core/mod.rs` -- implement shared discovery, read-only separate query runtime with parsed single result query, minimal extensions/config lockdown, cancellation/timeouts and typed values.
- [ ] `src/main.rs`, `src/cli.rs` -- expose robot creation/list, import, sessions/recordings/sources/fields/schema discovery and raw query with versioned structured success/error output and exact values.
- [ ] `src/desktop.rs` -- implement accepted egui catalog/navigation/import/field inspection/editable raw SQL journey using shared services and accurate outcomes.
- [ ] `tests/catalog.rs`, `tests/cli.rs`, `tests/concurrency.rs`, `tests/fixtures/` -- test every matrix row through CLI/shared actual runtime, pinned decoder oracle, two processes and publication process termination; synthetic tests supplement real logs.
- [ ] `scripts/verify-story-2-1.ps1`, `.github/workflows/build.yml`, `README.md`, `docs/runtime-baseline.md` -- package runtime/extensions offline, verify all matrix tests and real fixtures, document effective limits/commands/exact versions/OS and native human evidence gaps.

**Acceptance Criteria:**
- Given the real Q5 and practice files and an empty library, when desktop/CLI import and reopen, then robot identity, match/practice metadata, recordings/sources/fields and faithful exact values persist and agree with the pinned decoder.
- Given a committed library, when failures, cancellation, termination, duplicates and simultaneous writers occur, then matrix outcomes hold and previous sources remain usable with no partial success.
- Given packaged offline query runtime, when analytical reads or direct/indirect mutation attempts execute through desktop/CLI, then reads work and mutations fail without changing managed data/schema; SQL alone selects data.
- Given two processes, when a writer publishes while a reader holds its starting snapshot, then the reader remains stable and a subsequent query sees new membership; lock waits are bounded/cancellable.
- Given installed desktop on Windows x64, when a human performs native import/browse/raw-query and CLI runs offline, then the accepted shell works, core/CLI omit GUI dependencies, shutdown releases resources, SQLite-WAL and its packaged WAL-reset fix are evidenced. Missing Windows evidence is incomplete acceptance. Linux/macOS checks are release-preparation work and do not gate development.

## Implementation Notes

- Added shared core/CLI, optional egui shell, retained-source DuckLake publication, lifecycle/writer locks, record-level pinned decoding, snapshot queries, typed results and read-only SQL validation/runtime restrictions. Preserved the original GPUI package and lockfile under `historical/gpui`.
- Stock DuckDB 2.0 SQLite extension reported SQLite 3.38.1 and DELETE mode. Rebuilt its pinned source with SQLite 3.54.1; application probes now verify that version and WAL. Bundled rusqlite only initializes journal mode. Runtime binaries are local ignored artifacts, with reproducible packaging source and recorded hashes.
- Corrected Windows path/flush/lock mapping, stack allocation, and sparse appender memory problems encountered by executable tests. Publication uses one live telemetry appender and 8192-observation narrow buffers. Imports default to 30 minutes, analytical queries to 120 seconds.
- Full implementation diff was staged and inspected, including new files. Generated dependency lockfiles accompany the production dependency graph; historical source files preserve their original Git blob identities. No commit was created.
- Final local suite: 6 catalog, 2 CLI, 4 process tests passed; desktop compile and formatting passed. Full real Q5/practice oracle passed before two narrow output/provenance corrections, whose focused public checks subsequently passed. Detailed evidence and limits: [runtime baseline](../../../../../docs/runtime-baseline.md).

## Plan Change Log

## Review Triage Log

## Design Notes

Full route: a new cross-layer production slice substantially exceeds 100 changed lines. High risk follows durable publication and mutation boundaries. Physical observations carry source ID, signed microseconds and source sequence; generated field columns retain explicit binding metadata. Lifecycle shared locks protect readers/imports; writer exclusive locks cover duplicate recheck through settled commit. No cleanup operation is introduced.

Only Windows x64 is locally available; no Git remote is configured to dispatch Linux/macOS CI. Implement and verify on Windows. Under the 2026-11-11 user decision, Linux/macOS evidence is deferred to release preparation and cannot block development; Windows native human evidence remains outstanding. Cached DuckDB v2.0.0 extensions are leads only, not verified packaged dependencies.

## Verification

**Commands:**
- `cargo fmt --all -- --check` -- formatting passes.
- `cargo test --no-default-features` -- production core/CLI and complete matrix suite pass without GUI dependencies.
- `cargo check --features desktop` -- egui shell compiles.
- `powershell -NoProfile -File scripts/verify-story-2-1.ps1` -- runs real Q5/practice decoder comparisons, offline import/reopen/discovery/query, mutation probes, two-process snapshots/exclusion and interrupted-publication checks; fails rather than silently skips missing fixtures/runtime.

**Manual checks:**
- Native desktop launch/import/browse/query on Windows x64; record tested OS/build, runtime and WAL fix evidence separately. Linux/macOS equivalents are deferred release-preparation checks, not story or epic handoff gates.

## Auto Run Result

Status: blocked.

Current blocking condition (updated by user decision 2026-11-11): Windows native human desktop journey and Windows clean-host packaging remain unverified. Linux/macOS execution, native journeys and packaging checks are deferred to release preparation and no longer block this or later development. This workspace has only Windows x64 and wasm Rust targets and no configured Git remote. Human checks cannot be substituted with compilation or agent assertions.

Implemented code remains staged and uncommitted. The ticket source was not edited. Step 3 verification halted before the independent step-4 review; no review approval or full story acceptance is claimed. Execution task checkboxes remain open until complete acceptance and review.

Observed automated results:

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --no-default-features`: 12 passed; private oracle explicitly ignored in this ordinary suite, then executed separately below.
- `cargo check --locked --features desktop`: passed.
- `powershell -NoProfile -File scripts/verify-story-2-1.ps1`: exited 0; real Q5 1,228,819 and practice 7,529,124 observations matched ordered decoder values/timestamps/sequence, retained bytes, Q5 metadata and one practice session. Private oracle duration: 1439.41 seconds.
- Actual packaged runtime diagnostics: DuckDB v2.0.0, rebuilt SQLite 3.54.1, journal_mode WAL. Final public logs and runtime JSON are under `target/`; the private-fixture evidence file is explicitly labeled observed excerpts, not continuous stdout.
- `git diff --cached --check`: passed.

Matrix evidence: real import/fidelity map to `private_fixtures_match_pinned_record_api` and `retained_faithful_duplicate_and_reopen`; failure/cancellation to `failed_decode_preserves_existing`, `injected_failures_and_cancellation_are_atomic`, and termination/retry; duplicates to retention/reopen and simultaneous-import process tests; raw queries/mutation to catalog exact-output/rejection, timeout and CLI tests; concurrency to held snapshot and bounded writer process tests. This coverage is not a claim that native/manual acceptance or exhaustive failure recovery has passed.

Additional limitations: clean full-CMake extension packaging has not been independently verified (local Windows build reused the matching Cargo native library); process termination does not establish power-loss durability. Desktop design fidelity, interaction and shutdown need native verification. Fixed SQL ARRAY and nested UHUGEINT results are explicitly rejected because the binding cannot encode them losslessly; WPILog LIST arrays are supported. See the runtime baseline for exact versions, hashes and evidence scope.

## Platform policy amendment - 2026-11-11

User explicitly removed Linux/macOS incremental verification gates across development while retaining support and builds. Updated acceptance, manual checks and blocked reason accordingly. Previous cross-platform halt rationale is superseded; Windows checks and independent review remain outstanding. No missing check was marked passed.
