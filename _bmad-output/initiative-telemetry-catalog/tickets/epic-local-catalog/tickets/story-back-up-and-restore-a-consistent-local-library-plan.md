---
title: 'Back up and restore a consistent local library'
type: feature
ticket: 8
created: '2026-11-12'
status: built
baseline_revision: 'a51ad948baed805362034b9aa24e36e00c47f1d8'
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

**Problem:** Users cannot recover a complete local library from a consistent portable backup.

**Approach:** Add shared backup/restore operations and structured CLI commands using a versioned logical directory archive of all application tables and referenced originals. Include derived telemetry in the first format, restore separately, and document compatibility and future durable-entity extension rules.

## Boundaries & Constraints

**Always:** Preserve durable IDs, relationships, provenance, practice metadata and exact raw observations at one recovery point. Include every durable application table, including future schemas. Protect active work across processes with existing lifecycle/writer locks and transactions. Validate completeness, lengths, hashes, safe paths and supported versions before publication. Use private staging and publish only complete output without replacing any existing destination. Bound copy buffers, honor cancellation, retain existing readers and originals. Verify recovery without external inputs or the source library.

**Never:** Overwrite an existing library/backup, silently migrate incompatible versions, execute manifest-provided SQL, depend on original external paths, delete retained sources, implement scheduling/cloud destinations/new desktop UI, or claim historical query-result retention. Do not edit ticket entries or mark this plan done; no push.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Recovery | Mixed WPILog/Hoot, practice metadata, extra durable table; external inputs and source library unavailable | Separate restore preserves all tables, IDs, provenance and raw results; retained-source regeneration works | Structured success |
| Invalid backup | Missing/corrupt file, unsupported version, unsafe relative path or link | No published partial library; existing targets unchanged | Structured explicit rejection |
| Destination conflict | Existing backup/library or backup nested in source library | Existing contents unchanged | Explicit rejection |
| Interrupted operation | Cancellation during backup/restore | No published incomplete result, source preserved | Cancellation reported |
| Concurrent publication | Held reader and competing process publication during backup | Backup contains one complete recovery point; existing reader remains usable | Bounded wait/busy acceptable |

</intent-contract>

## Code Map

- src/core/storage.rs: Library::open creates paths; restore must bypass it until destination policy checked. initialize defines catalog tables; library stores stable ID/schema version/sequence. connect attaches DuckLake with packaged SQLite WAL checks; lifecycle shared and writer exclusive locks are existing lock order.
- src/core/locking.rs: cross-process locks with bounded acquisition and cancellation. Hold lifecycle then writer over backup snapshot and original copying.
- src/core/mod.rs: expose backup module; reuse Control, Error, SQL string/path escaping and InterruptGuard; quote identifiers safely separately.
- src/core/import.rs: originals promoted/synced before publication; copy only catalog.sources referenced files. Safe originals/<source-id>.<extension>, length/hash verified with bounded buffers.
- src/core/import/regenerate.rs: exact version/schema/field binding checks; reuse public regenerate for restored-source validation. It advances revision/token/sequence intentionally.
- src/core/query.rs: Snapshot retains shared lifecycle transaction; public snapshot disables external access, so exports need private connect plus transaction/interrupt guard.
- src/cli.rs: global --library; dispatch restore before unconditional Library::open; add backup --destination and restore --backup, reuse JSON errors and longer timeout default.
- tests/regeneration.rs, tests/common/fixture.rs, tests/cli.rs, tests/concurrency.rs: small mixed-format fixtures, metadata comparisons and subprocess/held-reader patterns.
- README.md: replace statement that backup is unimplemented and document commands, consistency, versions and extension obligations.

## Tasks & Acceptance

**Execution:**
- [x] src/core/backup.rs, src/core/mod.rs and src/core/storage.rs as needed -- implement versioned manifest, snapshot export, safe staged restore and validations; prove Parquet round-trip types with pinned runtime before expanding.
- [x] src/cli.rs and README.md -- expose/document commands, destination policy, compatibility, recovery and future schema coverage.
- [x] tests/backup.rs, tests/cli.rs and focused private tests as needed -- cover every matrix row with short fixtures, actual CLI round-trip, cross-process writer contention and retained-original regeneration.

**Acceptance Criteria:**
- Given an imported library whose external inputs and original library are unavailable, when CLI backup/restore has completed into a separate path, then reopened catalog records, practice search, source provenance and raw results match, and regeneration succeeds from restored originals.
- Given incomplete or incompatible backup input and an existing target, when restore is invoked through CLI, then a structured error is returned and the existing target remains unchanged.
- Given a future durable application table, when backup and restore run, then its contents survive without hard-coding its name.

## Implementation Notes

Implemented generic logical table export, integrity manifest, retained-original copying, private staged restore, cancellation and no-replace publication in src/core/backup.rs. CLI dispatches restore before opening destination. README and tests/backup.rs document and verify recovery. Pinned-runtime probe proved Parquet types and revealed absolute DuckLake root and retired initializer paths; trusted generated SQLite metadata is relocated transactionally before publication, requiring every absolute path to remain inside staged data root. Tests assert no staged paths remain, delete original library and archive, regenerate both formats, write and reopen. src/core/storage.rs exposes existing path normalization internally. Initial design expectation that logical export entirely avoids relocation was disproved and corrected without changing intent. Independent core/CLI verification: 72 passed, two existing private-fixture ignores. Matrix coverage: mixed CLI recovery plus private extra-table/type probe; invalid/conflict and linked-archive tests; cancellation/competing-writer test; publication-race test. All passed.


## Plan Change Log

## Review Triage Log

### 2026-11-12 — Review pass 1
- verdicts: 2 findings — high 1, medium 1, low 0, false 0, maybe-false 0
- findings:
  - [high] [patch] Missing telemetry manifest entry publishes unusable recovery — verified initialize creates no robot tables while query snapshots bind every robot table. Added prepublication robot-table/base-column and field-column/source/robot binding checks; focused missing-table/base-column/field-column regressions pass. Small local validation correction, no public surface.
  - [medium] [patch] Supported legacy backup cannot restore without optional practice_metadata — verified legacy catalog test and conditional discovery handling. Restore now permits absence of this one known optional table and drops initializer copy, preserving absence and source state; legacy round-trip test passes. Small local correction to required-table check.

## Design Notes

Full route exceeds 100 lines across storage, CLI and tests. Use logical Parquet table exports plus a JSON integrity manifest to avoid SQLite WAL copying and DuckLake absolute-path relocation. Enumerate lake base tables in all application schemas. Restore table schema/data without executing arbitrary manifest SQL, replacing initializer records including temporary library identity. Initially require exact supported archive/schema/runtime compatibility; include telemetry so no dynamic schema reconstruction is needed before regeneration. Future owning epics add durable entities within catalog application schemas and extend round-trip acceptance; external durable files must extend archive coverage explicitly. Master contains preceding epic work, tree and metadata refresh are clean. No matching ticket research runs; prerequisite story 7 continuity loaded.

## Verification

- cargo fmt --all -- --check -- passes.
- cargo test --locked --no-default-features with RUST_TEST_THREADS=1 -- core/CLI and matrix tests pass.
- cargo test --locked --features desktop --lib with RUST_TEST_THREADS=1 -- desktop regressions pass.
- git diff --check -- passes.
## Auto Run Result

Status: built. Implemented consistent versioned logical library backups and separate staged restores, retaining all application tables, originals, identities, provenance, practice metadata and exact telemetry. Actual CLI recovery works with external inputs and source library unavailable; regeneration and subsequent writes succeed after archive removal.

Files changed:
- src/core/backup.rs: snapshot archive, integrity/compatibility validation, staged restore, metadata relocation, no-replace publication and focused regression tests.
- src/core/mod.rs: public backup module.
- src/core/storage.rs: expose existing path normalization internally.
- src/cli.rs: backup and restore commands, timeout defaults, safe restore dispatch.
- tests/backup.rs: mixed-format CLI recovery, invalid inputs, cancellation, contention, links and destination races.
- README.md: commands, recovery guarantees, versions and extension rules.
- This plan: implementation, review and verification evidence.

Quick review: two findings, both patched (high 1, medium 1). No deferred or rejected findings. Added missing-telemetry/base-column/field-binding checks and supported legacy optional-table recovery. Follow-up review recommendation: false; despite a high repair, no specific unverified repair risk remains after direct diff inspection and focused plus full regression checks.

Independent final verification after repairs:
- cargo fmt --all -- --check: passed.
- cargo test --locked --no-default-features with RUST_TEST_THREADS=1: 75 passed, two existing private-fixture tests ignored.
- cargo test --locked --features desktop --lib with RUST_TEST_THREADS=1: 48 passed.
- git diff --check and staged whitespace check: passed.
- Full implementation diff and repair diff inspected. Every matrix row has executed passing coverage: mixed CLI recovery and private future-table/type probe; invalid/conflict and link checks; cancellation/competing writer test; publication race test. Additional review regressions validate legacy recovery and missing telemetry bindings.

Residual limits: exact archive/schema/runtime compatibility, including pinned DuckLake metadata relocation; derived telemetry is included in format 1. New durable object kinds or external files require an archive-format extension. Windows verified; Linux/macOS release acceptance and private real fixtures not run. No scheduler/cloud/UI additions. Integrity hashes detect damage, not authenticity. Automatic approval review rejected cleanup of disposable temporary metadata probe hawk-backup-probe-1fa2bafe43ab4c5fa5057d163e7991a7 as blocked by policy without further reason; it remains outside the repository.

Local commit only; no push. Ticket completion remains with the orchestrator.
