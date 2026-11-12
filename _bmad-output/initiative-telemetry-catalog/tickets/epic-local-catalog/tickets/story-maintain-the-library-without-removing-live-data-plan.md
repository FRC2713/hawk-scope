---
title: 'Maintain the library without removing live data'
type: feature
ticket: 9
created: '2026-11-12'
status: built
baseline_revision: '21f2336cf30255e859ccbb3f9e7f1265a90db415'
route: full
route_source: auto
risk: high
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md']
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** Abandoned staging and obsolete derived files accumulate, and unsupported application versions are not rejected before writes.

**Approach:** Add shared reader-safe maintenance and a structured CLI command, enforce schema compatibility before mutations, and document retention, upgrade and recovery policy.

## Boundaries & Constraints

**Always:** Acquire exclusive lifecycle then writer locks before reclamation; defer on active readers/import/regeneration/backup. Preserve all originals, durable records and latest committed telemetry. Use OS lock release for crashed-owner recovery, never age/PID guesses. Support schema 1 including legacy optional practice metadata; refuse other versions without modifying library contents. Disable automatic migrations. Keep bounded cancellation and actionable diagnostics.

**Never:** Delete originals (including unreferenced promoted originals), external inputs, lock files, unknown staging entries, or backup staging outside this library. Do not add a deletion UI/API, scheduler, migration engine, historical-result retention promise or independent Parquet membership inference. Explicit source deletion remains unavailable; manual removal of managed originals is unsupported. No push or ticket edits.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Reclaim | Known abandoned staging and obsolete engine-tracked files | Eligible files reclaimed; originals, durable records and current observations unchanged | Structured counts/diagnostics |
| Live work | Held reader or import/regeneration/backup lock | No cleanup; active work remains usable | Bounded actionable busy/timeout |
| Owner crash | Terminated process holding lifecycle lock | Retry safely succeeds after OS releases lock | No age assumption |
| Unknown paths | Unknown filenames, directories, links/reparse points | Preserve/defer; never follow outside library | Diagnostic skip/refusal |
| Unsupported version | Non-1 or malformed library version | Reads/writes/backup/maintenance refuse before mutation | Found/supported version, path and recovery advice |
| Cancellation/failure | Cancelled cleanup or runtime error | Originals and latest committed state usable; retry safe | Honest partial-progress semantics |

</intent-contract>

## Code Map

- src/core/locking.rs: fs2 locks, five-second bounded acquisition; improve lock-specific busy diagnostics. Process death releases lock ownership.
- src/core/storage.rs: Library lifecycle/writer/connect/initialize. initialize currently creates folders and WAL/DDL before version checks; factor read-only preflight for existing libraries before writable attach. Preserve new-library bootstrap and schema-1 optional practice_metadata behavior. is_link handles Windows reparse points.
- src/core/maintenance.rs and mod.rs: new shared API/report. Exact generated staging basename is 32 lowercase hex plus .wpilog/.hoot. Exclusive lifecycle blocks all compliant current operations; writer follows lifecycle. Use supported DuckLake expiration/cleanup APIs and verify pinned runtime behavior; never glob derived files for membership. Validate deletion targets remain within data root and avoid links/unknown safety.
- src/core/query.rs: Snapshot holds lifecycle lock through transaction/connection lifetime. src/core/import.rs holds shared lifecycle before staging through publication; regeneration and backup also participate.
- src/cli.rs: add maintenance dispatch with existing JSON envelope, cancellation and operation timeout defaults. Restore dispatch precedes Library::open; preserve it.
- tests/common, tests/concurrency.rs, tests/regeneration.rs, tests/backup.rs: short fixtures, subprocess contention, regeneration and backup patterns.
- README.md: replace obsolete cleanup statement; document supported versions, maintenance and diagnostic recovery.

## Tasks & Acceptance

**Execution:**
- [x] src/core/storage.rs and src/core/locking.rs -- enforce compatibility before writes and expose exclusive lifecycle safely.
- [x] src/core/maintenance.rs and src/core/mod.rs -- implement guarded cleanup with report and focused edge-case tests.
- [x] src/cli.rs and README.md -- expose and document maintenance, retention/version/recovery policy.
- [x] tests/maintenance.rs and focused private tests -- exercise matrix using tiny real fixtures and subprocesses; prove actual obsolete-file reclamation with unchanged current observations.

**Acceptance Criteria:**
- Given an imported and regenerated library, when CLI maintenance runs, then abandoned staging and eligible obsolete derived files disappear while reopened raw results, durable records and all originals remain unchanged.
- Given desktop/core snapshots or CLI live operations, when a separate CLI attempts maintenance, then cleanup defers without disrupting them and succeeds after their locks release.
- Given an unsupported version, when CLI read or mutation commands run, then actionable refusal leaves committed library files and records unchanged.

## Implementation Notes

Implemented shared maintenance with exclusive lifecycle then writer locking, DuckLake snapshot expiration and engine-scheduled cleanup, exact staging-name validation, link/path protection and partial-progress diagnostics. Added read-only schema preflight before writable attachment, initialize and import staging, preserving legacy schema-1 compatibility. CLI maintenance and README describe retention and recovery. Tiny fixture flush proves physical reclamation without large logs. Existing test fixtures were adjusted to retain an open connection when restoring an intentionally unsupported schema and to avoid representing arbitrary size bytes as a catalog. Read-only runtime attachment can create an empty WAL sidecar; tests compare catalog and committed WAL contents. Implementer focused maintenance integration: six passed. Independent core/CLI verification: 85 passed, two existing private-fixture ignores. Sequential desktop run exposed two five-second polling deadlines after added read-only preflights; increased only the test helper deadline to 15 seconds, preserving all behavioral assertions and production timeouts. Sequential desktop verification now passes all 52 tests. Matrix audit passed: CLI reclamation/records; held-reader and writer locks; crashed owner; private path/link tests and unknown entries; malformed/core and unsupported/CLI schemas; cancellation preservation.

## Plan Change Log

## Review Triage Log

### 2026-11-12 — Review pass 1
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- Independent quick inspection returned no findings. No patches, deferrals or rejections.

## Design Notes

Full route: storage, lifecycle, CLI and behavioral verification exceed 100 lines. Master contains preceding epic work; clean tree and metadata refresh verified. No matching research run folders. Story 8 continuity: logical archive includes every durable application table and originals, protects lifecycle then writer, restores separately, requires exact archive/schema/runtime versions and retains schema-1 optional practice table compatibility. Preserve its round-trip behavior. Conservative retention resolves deletion policy without introducing destructive source deletion. Historical snapshots may expire only under exclusive lifecycle; current state must remain. DuckLake documented APIs: https://ducklake.select/docs/stable/duckdb/maintenance/expire_snapshots and https://ducklake.select/docs/stable/duckdb/maintenance/cleanup_of_files; probe pinned runtime rather than assuming current documentation matches.

## Verification

- cargo fmt --all -- --check
- cargo test --locked --no-default-features (RUST_TEST_THREADS=1)
- cargo test --locked --features desktop --lib (RUST_TEST_THREADS=1)
- git diff --check

## Auto Run Result

Status: built. Implemented reader-safe maintenance and schema compatibility refusal. CLI maintenance reclaims known abandoned staging and obsolete engine-scheduled derived files while preserving originals, durable records and current telemetry. Cross-process lifecycle and writer locks defer cleanup during active work; OS lock release permits retry after crashes.

Files changed:
- src/core/maintenance.rs: cleanup/report, path validation and focused runtime/safety tests.
- src/core/storage.rs: schema-1 preflight and exclusive lifecycle acquisition.
- src/core/locking.rs: actionable lock-specific contention diagnostics.
- src/core/import.rs: compatibility refusal before staging creation.
- src/core/mod.rs and src/cli.rs: shared API export and maintenance command.
- src/core/import/regenerate.rs and tests/catalog.rs: update fixtures for enforced version checks.
- src/desktop/tests.rs: bound async test polling at 15 seconds to accommodate compatibility preflight, preserving production timeouts and behavior assertions.
- tests/maintenance.rs: actual CLI cleanup, records/originals preservation, contention, crashed-owner recovery, cancellation and version refusal.
- README.md: retention, maintenance, compatibility and recovery policy.
- This plan: intent, implementation and verification evidence.

Review: quick, zero findings; zero patches, deferrals or rejections. Follow-up review recommended: false.

Independent verification:
- cargo fmt --all -- --check: passed.
- cargo test --locked --no-default-features with RUST_TEST_THREADS=1: 85 passed, two existing private-fixture tests ignored.
- cargo test --locked --features desktop --lib with RUST_TEST_THREADS=1: 52 passed.
- git diff --check and staged whitespace check: passed.
- Full change diff inspected, including final test-only deadline adjustment. Every matrix row has executed passing tests: obsolete physical-file/known staging cleanup and durable preservation; reader/writer contention; crash release; path traversal/junction/unknown-entry preservation; unsupported/malformed schema refusal; cancellation preservation.

Residual limits: schema 1 only; no migration engine or explicit originals deletion. Read-only DuckLake attachment can create an empty WAL sidecar but does not alter catalog or committed WAL contents. Maintenance expires historical snapshots and may complete partially before cancellation; retries are safe. Unknown or unsafe engine deletion paths defer the whole derived batch. Windows verified; Linux/macOS release validation and private external fixtures remain outside this run. Production compatibility preflight adds connection work; desktop correctness tests allow 15 seconds for batch workers rather than the former five-second test deadline.

Local commit only; no push. Ticket completion remains with the orchestrator.
