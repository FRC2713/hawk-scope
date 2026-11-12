---
title: 'Regenerate telemetry from retained originals'
type: feature
ticket: 7
created: '2026-11-12'
status: built
baseline_revision: 'e3f2f6c64863485c7f2269787af096cc468776fd'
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

**Problem:** Retained originals cannot explicitly regenerate derived telemetry without reimporting and changing durable identity.

**Approach:** Provide a shared per-source regeneration operation and structured CLI command, reusing existing decoders and atomic publication. Verify retained bytes and compatibility, preserve durable associations, and replace only that source's derived rows.

## Boundaries & Constraints

**Always:** Use only managed originals; preserve robot/session/recording/source/field IDs, physical field bindings, provenance, practice metadata and interpretation associations. Protect active operations with lifecycle locks; serialize final publication, detect stale state and reconcile uncertain commits using the new publication token. Keep existing readers usable. Support current compatible decoder/format/schema versions explicitly and reject unsupported ones safely. Use bounded buffers and short deterministic fixtures.

**Never:** Fall back to external originals; recreate durable identities; delete originals or reclaim files; silently migrate decoder semantics; implement backup/restore or new desktop flows. Do not edit ticket entries, mark this plan done, or invoke tickets.py mark. Completion belongs to the orchestrator. Ignore user-authorized .codex/hooks.json.bak and never stage it.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Retained mixed formats | WPILog and Hoot, external inputs removed | Exact observations/controls restored; identities, bindings, metadata and provenance unchanged; revision/token/sequence advance | Structured success |
| Invalid retained input | Missing/corrupt bytes, unsafe path, incompatible schema/decoder/format or field bindings | Existing committed state unchanged; external paths never consulted | Explicit structured error |
| Interrupted replacement | Cancellation during writing or before commit, held reader | Prior rows/revision remain usable for held and fresh readers | Cancellation reported |
| Concurrent replacement | Held reader and stale competing source revision | Success preserves old snapshot; stale operation cannot overwrite newer publication | Conflict reported |
| Uncertain commit | Commit result unavailable | New token proves success; old token cannot prove success; unreadable result stays indeterminate | Reconciliation independent of caller cancellation |

</intent-contract>

## Code Map

- src/core/import.rs: Library::import_assigned stages/hashes/prepares fields and publishes telemetry/controls. Extract reusable decode/write helpers; Field entry/lifecycle/schema matches durable bindings, flush_field uses 8192-value batches. DECODER and HOOT_DECODER define current compatibility. Existing reconcile_commit tests source existence and is unsafe for replacement: check new token/revision instead.
- src/core/storage.rs: source revision/token/decoder/format/hash/length/retained path, fields and recording alignment exist. lifecycle, writer, connect provide cross-process locks and DuckLake transactions. Preserve optional practice metadata/provenance and legacy read behavior from 2.6.
- src/core/query.rs: Snapshot owns transaction and lifecycle lock; retain old readers through transactional replacement, no cleanup.
- src/cli.rs: existing envelopes, cancellation and timeout conventions; expose source-ID regeneration.
- tests/common/fixture.rs, tests/fixtures/*.hoot, tests/concurrency.rs, tests/cli.rs: generated WPILog/public Hoot and subprocess/held-snapshot patterns.

## Tasks & Acceptance

**Execution:**
- [x] src/core/import.rs and adjacent core module as useful -- extract reusable decoder/write path; implement verified managed-original preparation, compatibility/schema binding checks, lock-protected stale-state check and atomic source-only replacement with token reconciliation.
- [x] src/cli.rs, README.md -- expose/document source regeneration, same-version compatibility and restore prerequisites (durable catalog and derived table schema available; no backup implementation).
- [x] tests/regeneration.rs, tests/cli.rs and private helper tests -- prove every matrix row including real CLI execution, both formats, cross-process held snapshots, stale publication, precommit interruption and token reconciliation.

**Acceptance Criteria:**
- Given imported WPILog/Hoot and unavailable external paths, when regeneration runs through core and CLI, then exact expected rows/controls and stable identity/provenance/metadata remain after reopen, and retained bytes are unchanged.
- Given a held reader, when another process regenerates or an operation is interrupted, then the reader retains its starting results and fresh readers observe either the complete replacement or unchanged prior commit.
- Given incompatible or invalid retained state, when regeneration is requested, then a structured failure leaves prior committed results and durable relationships unchanged.

## Implementation Notes

Extracted shared field preparation and telemetry writing; added src/core/import/regenerate.rs with retained path/hash/length validation, exact compatibility and field binding checks, stale publication detection and token reconciliation. CLI and README document the per-source operation. tests/regeneration.rs and private/CLI tests cover matrix behavior. Input decoders retain a contiguous byte vector as existing import does; reads/hash and field output use bounded chunks. Implementer verification: 65 core/CLI tests passed (2 existing private ignores), 43 desktop tests passed serially. Earlier overlapping suites hit existing timing deadlines; serial reruns passed.

## Plan Change Log

## Review Triage Log

### 2026-11-12 — Review pass 1
- verdicts: 3 findings — high 0, medium 2, low 0, false 1, maybe-false 0
- findings:
  - [false] [reject] Whole-file Vec violates bounded-buffer requirement — verified existing decoder APIs consume contiguous byte slices and existing import holds the same input allocation. The plan requires bounded processing buffers, not a new streaming decoder or file-size-independent input representation; read/hash chunks and output batches are bounded. Input-sized memory remains an explicit residual limitation, not an unmet streaming requirement.
  - [medium] [patch] Repeated Hoot inference inside publication blocks writers and ignores cancellation during added scans — verified infer_schema scans frames and extraction invoked it three times in import. Private helper parameters now reuse the prepared reader/report, retaining one scan before publication. No new public surface.
  - [medium] [patch] Missing connection-lifetime interrupt guard prevents cancellation of long SQL — verified connect drops its setup guard and update_practice retains its own. Regeneration now retains guards, drops them before rollback/disposal, normalizes cancellation errors and preserves indeterminate commit handling. A focused six-row SQL interruption test proves cancellation/timeout rollback.

## Design Notes

Full route exceeds 100 lines across core, CLI and tests. LC-8 leaves compatibility to implementation: initially require exact supported decoder and format, validate decoded field schema, preserve IDs. Do not reuse import duplicate logic/new IDs. Source-only transactions support restore's later orchestration. Existing master contains preceding epic work. No matching ticket research runs; prerequisite 2.6 plan loaded. Initial dirty-tree halt cleared by explicit user authorization to ignore .codex/hooks.json.bak; generated plan is owned work.

## Verification

- cargo fmt --all -- --check -- formatting passes.
- cargo test --locked --no-default-features -- core and real CLI tests including every regeneration matrix test pass; existing private-fixture ignores remain.
- cargo test --locked --features desktop --lib with RUST_TEST_THREADS=1 -- desktop regressions pass.
- git diff --check -- whitespace passes.

## Auto Run Result

Resumed after initial dirty-tree halt: user explicitly authorized ignoring .codex/hooks.json.bak. No other pre-existing changes detected; generated plan belongs to this run.

Status: built. Implemented source-specific retained-original regeneration with verified bytes, compatible decoder/schema, preserved durable identity and associations, atomic replacement, stale-state rejection and cancellation-safe publication reconciliation.

Files changed:
- src/core/import.rs: shared decoder/telemetry helpers reuse prepared Hoot schema.
- src/core/import/regenerate.rs: public operation, validation, transactional replacement, interruption and reconciliation tests.
- src/cli.rs: structured regenerate --source command with import-length timeout default.
- tests/regeneration.rs: mixed formats, unavailable external paths, stable metadata, subprocess snapshots, cancellation, corruption and stale preparation.
- tests/cli.rs: actual regeneration command success and structured missing-source failure.
- README.md: command, compatibility and restore prerequisites.
- This plan: intent, implementation, review and verification evidence.

Review: 3 findings; two medium patches, zero high/low patches, zero deferred. Rejected bounded-buffer finding because input-sized storage follows existing contiguous decoder APIs and bounded processing does not promise file-size-independent input memory. Repeated Hoot scans removed; SQL interruption guards added. Follow-up review recommendation: false; both concrete repair paths were inspected and tested, with no specific unverified repair risk remaining.

Independent final verification after patches:
- cargo fmt --all -- --check: passed.
- cargo test --locked --no-default-features with RUST_TEST_THREADS=1: 66 passed; 2 existing private-fixture tests ignored.
- cargo test --locked --features desktop --lib with RUST_TEST_THREADS=1: 44 passed.
- git diff --check: passed.
- Full implementation diff and subsequent repair diff inspected.

Matrix audit: mixed_formats_regenerate_with_stable_identity_and_cross_process_snapshot covers retained mixed formats, CLI/core, identity/provenance/practice preservation and held revisions; cancellation_corruption_and_stale_preparation_preserve_publication covers cancellation, stale publication and corrupt/missing originals; restores_missing_rows_rejects_incompatible_state_and_reconciles_exact_token covers compatibility/bindings/path errors, restored rows and exact-token/indeterminate reconciliation; interrupted_sql_rolls_back_rows_and_publication_before_reopening covers in-SQL cancellation/timeout rollback. All ran and passed.

Residual limits: decoders require whole-file contiguous input memory; Hoot's single preparation schema scan inherits its existing non-interruptible decoder API but runs before taking the writer lock. Compatibility is exact current schema/decoder/format; restore must supply existing derived table schema. Large private fixtures and Linux/macOS release acceptance were not run. Initial overlapping test suites encountered existing timing deadlines; serial final runs passed without relaxed assertions.

Local commit only; no push. User-authorized .codex/hooks.json.bak remains untouched and excluded. Final ticket completion remains with the orchestrator.
