---
title: 'Keep running queries consistent during changes'
type: 'feature'
ticket: 5
created: '2026-11-14'
status: 'built'
baseline_revision: '3ceca1a5717e363adac52cb6a55b95e6296e52aa'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/AGENTS.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md'
  - 'C:/Users/wtoth/Src/hawk-scope/docs/catalog-handoff.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Existing snapshot tests cover individual changes, but do not establish that running desktop and CLI queries retain one interpretation across combined import, mapping and alignment publication.

**Approach:** Verify the existing DuckLake transaction through both adapters with bounded deterministic concurrency fixtures, repair integration gaps, and protect reader setup with the existing lifecycle lock.

## Boundaries & Constraints

**Always:** Preserve one starting telemetry/identity/mapping/alignment snapshot, existing run identities, explicit rerun, changed-catalog notice, Previous result, limits and cancellation. Use public mutation APIs and tiny synthetic imports. Master is the established epic lane, initially clean with writable metadata. Retain 3.4's unknown uncertainty, raw timestamps, source-local manual correction continuity, revision checks and atomic failure semantics.

**Never:** Add a snapshot/version engine, copied dataset, history store, schema/archive change, automatic rerun, desktop alignment editor or new UI scope. Do not infer equivalence or cross-source continuity.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
| --- | --- | --- | --- |
| Held query | Snapshot before import, alias/binding edit and alignment apply | Old rows, field names, provenance and times remain stable, including lazy views | Existing error identities retained |
| Explicit rerun | Same SQL after committed changes | New membership/interpretation and snapshot ID, unique run ID | Removed names fail explicitly |
| Failed mutation | Stale mapping/alignment/candidate or cancelled write | Prior rows and publication sequence unchanged | Actionable existing error |
| Cancel reader | Query pinned or waiting for lifecycle protection | Prompt cancellation, worker ends, lifecycle handle released | Previous result retained in desktop |

</intent-contract>

## Code Map

- `src/core/query.rs::Library::snapshot`, `Snapshot::execute`, `prepare_analytical_view`: BEGIN plus modified_sequence pins the transaction; fields, mappings and SQL alignments already share self.conn and per-Snapshot caches. Acquire lifecycle lock before connect/validation. Drop rolls back and releases handles.
- `src/core/mappings.rs`, `src/core/alignment.rs`, `src/core/alignment_candidates.rs`, `src/core/import.rs`: reuse current serialized mutation transactions and revision checks; no alternate writes.
- `src/cli.rs` query dispatch and envelopes; `src/desktop/query_ui.rs` Run/Cancel and result_status; `src/desktop.rs::poll`; `src/desktop/model.rs::Catalog::load`: retain adapters and notice semantics. External edits are detected through existing Catalog Refresh.
- `tests/concurrency.rs`, `tests/cli.rs`, `src/desktop/tests.rs`: existing process and rendered action harnesses. `tests/common/interpretation_fixture.rs`, `tests/common/alignment_fixture.rs`: tiny imported observations and fresh 30-second controls.
- Existing mapping/alignment/candidate tests cover individual lazy snapshots and rejection/recovery; extend acceptance without repeating costly broad fixtures unnecessarily.

## Tasks & Acceptance

**Execution:**
- [x] `tests/common/query_consistency_fixture.rs` -- define a small shared imported fixture and literal expected old/new rows before implementation, including attribution, origins, field membership and times.
- [x] `src/core/query.rs` -- protect connection setup by acquiring lifecycle first; add narrowly scoped deterministic query synchronization for tests, excluded from production behavior, reusing current snapshot boundary.
- [x] `tests/concurrency.rs` -- verify eager and lazy held readers across combined normal imports and mapping/alignment APIs, failed mutations, identities and lifecycle release. Exercise real CLI writes where practical.
- [x] `src/cli.rs`, `tests/cli.rs` -- exercise actual CLI dispatch/envelopes with a held query and subsequent run. A test-only injectable dispatcher is acceptable; clearly identify in-process versus executable evidence. Avoid timing-based huge queries or production environment backdoors.
- [x] `src/desktop/tests.rs` -- use rendered Run/Refresh/Cancel actions and actual worker query across writes; verify old result, changed notice, explicit rerun, Previous result and reader release. Repair adapter gaps if exposed.
- [x] `docs/catalog-handoff.md` -- record verified concurrency/lifecycle contract and precise evidence limits.

**Acceptance Criteria:**
- Given a held desktop query and CLI query, when imports, mappings and accepted alignment changes commit, then each returned ordered result retains literal starting rows, available names, provenance and times with its original snapshot ID.
- Given committed changes and a retained desktop result, when Catalog Refresh and explicit Run occur, then the changed notice appears before rerun, the retained result stays unchanged, and rerun shows literal new membership/interpretation with new execution identity; the CLI subsequent run shows the same new data.
- Given stale or cancelled mutation requests, when attempted through existing APIs, then errors are reported and fresh query rows and snapshot identity remain unchanged.
- Given a pinned or lifecycle-blocked query, when cancelled through its adapter/control, then the worker terminates within a bounded wait and an exclusive lifecycle lock can be acquired afterward; desktop retains Previous result.

## Implementation Notes

- Defined the independent shared fixture first: two x/y observations per initial source, an extra import with a new field, x-to-y signal rebinding/alias replacement, and accepted -100 us manual correction. Literal rows include attribution, origin fields/sources/sequences/times, unchanged raw times and unknown uncertainty.
- Moved shared lifecycle acquisition before `connect(true)` in `Library::snapshot`. Kept the existing DuckLake transaction and caches.
- Added unit-test-only, library-scoped pinned-query and actual-lock-contention rendezvous. Pinned waits are cancellation-aware and bounded at 30 seconds. No executable/environment backdoor exists.
- Extracted existing CLI dispatch/envelope handling without changing arguments or output. The integration test includes that real module and injects only a real snapshot executor; subsequent query and concurrency import run the executable with 30-second process deadlines.
- Rendered desktop Run/Refresh/Cancel actions exercise actual workers. Both pinned cancellation and actual lifecycle contention complete within two seconds and retain Previous result. No desktop production behavior repair was needed.
- A deliberately absent name aborts its DuckDB transaction; expected-error assertions therefore run last on a held reader. Error run/snapshot identities are checked, without adding transaction recovery behavior.

Focused development evidence (Windows, test execution durations excluding compilation):

- `cargo test --locked --no-default-features --test cli dispatched_cli_query -- --test-threads=1`: passed, 1 test, 32.54 s.
- `cargo test --locked --features desktop --lib rendered_query_retains_snapshot -- --test-threads=1`: passed, 1 test, 34.44 s.
- `cargo test --locked --no-default-features --test concurrency -- --test-threads=1`: passed, 7 tests, 129.52 s. After this compilation the lifecycle regression was moved to the core unit suite and strengthened to wait for actual contention; the final integration suite has 6 tests.
- `cargo test --locked --no-default-features --lib lifecycle_blocked_reader -- --test-threads=1`: passed, 1 test, 0.03 s.
- `cargo fmt --all` and `git diff --check`: passed. Gate helpers were subsequently restricted to desktop unit-test builds to avoid unused-helper warnings in headless tests.
- Matrix audit: held queries and explicit reruns have core, real CLI dispatch/executable rerun, and rendered desktop evidence; stale/cancelled publication invariants are asserted in the combined core test; pinned cancellation is exercised through CLI and desktop, actual lifecycle contention through desktop and the core unit regression.
- Full planned independent verification remains the parent workflow's next step; these focused runs do not substitute for it.

## Plan Change Log

## Review Triage Log

### 2026-11-14 — Review pass
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- findings: none. Independent Quick reviewer inspected the plan, context, repository rules and complete baseline diff and returned no findings.

## Design Notes

Full route: integration fixtures and adapter concurrency exceed 100 lines. Existing metadata reads already use the pinned connection; focus on observable proof and lifecycle ordering. Deterministic gates must signal after snapshot pinning, remain cancellation-aware, use bounded waits and be isolated to tests. Do not replace real query execution with fabricated results. No new durable state is needed.

## Verification

Sequential Windows checks; tiny operations use fresh 30-second deadlines. Record actual durations and exact assertions. Tests may span several operations; do not impose one shared deadline across all fixture setup.

- `cargo fmt --all -- --check`
- `cargo test --locked --no-default-features --test concurrency --test mappings --test alignment --test alignment_candidates -- --test-threads=1`
- `cargo test --locked --no-default-features --test cli -- --test-threads=1`
- `cargo test --locked --no-default-features --lib -- --test-threads=1`
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`
- `cargo build --locked --features desktop`
- `git diff --check`

Audit every matrix row against executed tests. Adapter evidence must include real dispatch/rendered actions; a core-only proxy does not satisfy adapter acceptance. Human installed acceptance remains story 3.7.

### Parent verification — 2026-11-14

Inspected the complete baseline diff, including all new files. Sequential Windows verification passed all 126 tests. Log: `target/story-3-5-verification.log`. Durations include compilation.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed, 1.08 s |
| `cargo test --locked --no-default-features --test concurrency --test mappings --test alignment --test alignment_candidates -- --test-threads=1` | 18 passed, 542.38 s |
| `cargo test --locked --no-default-features --test cli -- --test-threads=1` | 19 passed, 292.74 s |
| `cargo test --locked --no-default-features --lib -- --test-threads=1` | 37 passed, 224.64 s |
| `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1` | 52 passed, 293.13 s |
| `cargo build --locked --features desktop` | Passed, 20.16 s |
| `git diff --check` and `git diff --cached --check` | Passed |

Matrix audit passed: held queries and reruns are covered by `combined_publication_preserves_eager_and_lazy_interpretation`, `dispatched_cli_query_retains_starting_interpretation_and_cancel_identity` and `rendered_query_retains_snapshot_across_combined_changes_and_cancellation`; failed mutations by the combined test's stale candidate and rejected-write assertions; reader cancellation by both adapter cases and `lifecycle_blocked_reader_cancels_and_releases_handles`. All named tests ran and passed. Existing candidate rejection, mapping validation and desktop failed-rerun tests also passed.

## Auto Run Result

Status: built. Reader connection setup now acquires lifecycle protection first. Combined publication acceptance establishes that held core, desktop and CLI-dispatched queries retain starting interpretation and telemetry, while explicit subsequent runs see committed imports, mappings and alignment. Cancellation releases reader resources and desktop keeps Previous result.

Files changed:
- `src/core/query.rs`: lifecycle ordering, desktop-test-only pinned rendezvous, cancellation regression.
- `src/core/locking.rs`: unit-test-only lock-contention notification.
- `src/cli.rs`: shared dispatch/envelope path with test-only injection entry point; normal executable uses Library::query.
- `tests/common/query_consistency_fixture.rs`, `tests/common/mod.rs`: tiny shared imports and independent literal old/new results.
- `tests/concurrency.rs`: eager/lazy interpretation, executable publication, stale/cancelled mutations and resource release.
- `tests/cli.rs`: held real dispatch, executable rerun and cancelled envelope/resource checks.
- `src/desktop/tests.rs`: rendered Run/Refresh/Cancel, changed notice, exact results and resource release.
- `docs/catalog-handoff.md`: concurrency contract and precise evidence limitations.
- This plan: intent, implementation, verification and review record.

Review: zero findings, patches, deferrals or rejections. Patched counts: high 0, medium 0, low 0. Follow-up review recommended: false; no unresolved review risk identified.

Verification: parent read the complete diff and ran all planned commands successfully; 126 tests passed, formatting/build/diff checks passed, all matrix rows have executed coverage. Detailed commands and measured durations are above.

Limits: held CLI query evidence uses real in-process dispatch with an injected real snapshot executor, not a paused executable or OS Ctrl+C. Executable checks cover import and subsequent query. Desktop evidence is automated rendered interaction with actual workers, not native installed human acceptance. Windows development evidence does not establish Linux/macOS runtime acceptance or real-capture alignment accuracy. Human installed acceptance remains story 3.7. No implementation work is deferred. Commit locally without push.
