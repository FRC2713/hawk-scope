---
title: 'Search and reuse execution history safely'
type: 'feature'
ticket: 8
created: '2026-11-15'
status: done
baseline_revision: '2ccfd52815bf3f5614021c1b3395a502c68c34f9'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: true
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-search-and-reuse-execution-history-safely.md', 'C:/Users/wtoth/Src/hawk-scope/docs/interpretation-handoff.md', 'C:/Users/wtoth/Src/hawk-scope/docs/knowledge-handoff.md']
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Explicit desktop and CLI queries have no shared durable, searchable execution history. Reusing SQL must preserve current edits and honestly distinguish execution from persistence outcomes.

**Approach:** Implement all nine approved story criteria through a shared submission lifecycle, durable recovery and bounded read-only history, with safe desktop draft opening and explicit CLI rerun.

## Boundaries & Constraints

**Always:** Assign identity before validation/snapshot; confirm initial commit before execution. Preserve actual result separately from save status. Persist complete retry input with stable operation identity, and establish owner inactivity before recovery. Preserve current API envelopes, typed values, limits, cancellation and previous-result labels. Read-only access never migrates. Store history in existing DuckLake catalog; retain requested versus proven context distinction.

**Never:** Execute on retry/search/inspect/open; archive rows or retain historical snapshots; guess contribution from column names; increment telemetry change sequence for history; introduce report/workspace/group entities. Fresh installed-agent history acceptance belongs to 5.3, release acceptance to 5.6; existing human 3.7 gate remains pending.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Submit | SQL available, selected library | One identity before validation; confirmed start precedes execution | Failed/uncertain start reports not run, retains SQL |
| Settle | Success, rejection, cancellation, timeout | Actual distinct outcome, known timestamps/snapshot/limits | Final save failure keeps actual result and durable retry input |
| Recover | Dead or live owner, retained terminal input | Lock-proven dead owner reconciles terminal input or interruption/unknown | Live owners unchanged; changed retry input/stale revision rejected |
| Search/reuse | Literal text/context filters, selected record | Bounded newest-first pages, exact inspect/export SQL, explicit new linked rerun | No history/no matches/missing/error distinct; no implicit execution |
| Draft open | Dirty editor or active query | Existing Cancel/Replace protection; active query blocks replacement | Preserve edits, provenance and previous results |
| Upgrade/restore | Supported old library/archive | Atomic preparation, preserved identities and retry facts | Read-only no migration; corruption/newer versions no publication |

</intent-contract>

## Code Map

- `src/core/query.rs` — `Library::query` validates before snapshot; `Snapshot::execute` currently assigns late run ID. Add supplied-identity helper; retain internal unrecorded path. Snapshot ID is `catalog.library.modified_sequence`.
- `src/core/history.rs` (new), `src/core/mod.rs` — explicit submission service, records/transitions, search and recovery. No result rows retained.
- `src/core/knowledge.rs` — reuse lifecycle then writer locks, transaction, immutable operation input/replay and independent bounded commit reconciliation; do not copy modified-sequence update.
- `src/core/locking.rs` — fs2 owner lock guard/nonblocking probe; retain lock files to avoid inode replacement races. Validate path IDs.
- `src/core/storage.rs` — schema 5/6 read compatibility, new schema 7 and atomic first-write preparation (including knowledge tables for 5). History-only DDL leaves telemetry sequence unchanged.
- `src/core/backup.rs`, `src/core/import/regenerate.rs` — hard-coded schema gates; dynamic exports, private staging validation and old schema upgrade. Include recovery inputs in backup coverage and restore nonterminal runs as interrupted, never resumed.
- `src/cli.rs` — Query dispatch after SQL file read; preserve API-v1 envelope/query data and exit distinctions; add history search/get/export/rerun/retry with explicit library.
- `src/desktop.rs`, `src/desktop/query_ui.rs`, `src/desktop/model.rs`, new `src/desktop/history_ui.rs` — Query job/result, `use_sql` dirty confirmation and active-query guard. Carry source-history identity through pending replacement, apply only on acceptance, clear on catalog replacement. Standard egui window with asynchronous search/inspection and retained filter/selection retry.
- `src/desktop/tests.rs`, `tests/cli.rs`, `tests/backup.rs` — small rendered UI, child-process and restore fixtures. Existing previous-result/snapshot regression tests remain authoritative.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/history.rs`, `src/core/query.rs`, `src/core/mod.rs`, `src/core/locking.rs` — implement submission, transition/replay, owner liveness, durable recovery input, literal bounded paginated search/inspection and captured context.
- [x] `src/core/storage.rs`, `src/core/backup.rs`, `src/core/import/regenerate.rs` — atomic compatibility and validation, pending recovery archive coverage, separate restore and nonterminal recovery.
- [x] `src/cli.rs`, `tests/cli.rs` — submit queries through service; inspect/search/export/explicit rerun/retry, independent expected ledger and real process termination/live-owner checks.
- [x] `src/desktop.rs`, `src/desktop/query_ui.rs`, `src/desktop/history_ui.rs`, `src/desktop/tests.rs` — standard History window, safe draft replacement and linked Run; rendered error/empty/filter/page/retry/selection and previous-result checks.
- [x] `src/core/history.rs`, `tests/backup.rs` — small fault/concurrency/replay/upgrade/restore tests covering matrix and lost acknowledgements, including recovery-retention failure.
- [x] `docs/history-handoff.md`, `docs/interpretation-handoff.md`, `docs/knowledge-handoff.md`, `README.md`, `scripts/package_application.py` — command/schema/resource bounds and recovery/legacy backup documentation, package handoff.

**Acceptance Criteria:**
All detailed story criteria 1–9 are binding; verify at their desktop/CLI surfaces.
- Given submitted desktop/CLI SQL, when valid/invalid/cancelled/timed-out requests settle, then one pre-validation identity and exact SQL are inspectable after restart; internal reads and pre-submission argument/file errors add no executions.
- Given failed or uncertain initial persistence, when submitting or retrying its save, then execution count remains zero and SQL is retained until a later explicit Run.
- Given completed and interrupted history, when inspected, then known times/limits/errors/snapshot/name/origin/context and unknown facts match an independent tiny ledger; requested context never claims contribution.
- Given concurrent owners and actual process termination, when recovering, then live executions remain live and dead executions recover retained finalization or interrupted/unknown, preserving identity and snapshot.
- Given finalization failure/lost acknowledgement, when retrying after restart, then actual query outcome survives separately, identical input returns original committed outcome without execution/duplication, and changed/stale input cannot overwrite it; failed recovery retention is explicit.
- Given mixed desktop/CLI history, when literal search/filter/page/inspect is used, then case-insensitive expected matches and deterministic older pages are complete and bounded; no history/no matches/missing/error differ and desktop retry preserves filters/selection.
- Given dirty SQL/active query and selected history, when Open in SQL/Cancel/Replace/Run is used, then existing protection holds, only explicit Run executes visible SQL against current inputs with a new linked identity, and original history stays unchanged; CLI export/rerun is equivalent.
- Given previous result and editable SQL, when reuse/persistence failure/cancel occurs, then results and changed-SQL/changed-input labels remain accurate; bookkeeping alone never changes telemetry identity.
- Given schemas 5/6 or archive 4 and schema 7 history, when first writing/restoring, then atomic upgrade preserves all data and retry links; read-only inspection does not migrate, corrupt/newer input does not publish, and restored nonterminal records do not claim resumption.

## Implementation Notes

- Explicit adapters use `Library::submit_query`; internal `Library::query` remains unrecorded. The supplied identity reaches `Snapshot::execute_identified`.
- Schema 7 stores records, searchable plain columns (the offline runtime has no JSON extension), and immutable operation outcomes in DuckLake. History never updates telemetry's modified sequence.
- Synced immutable recovery inputs and retained OS owner-lock files support failed/uncertain starts, terminal retries, live-owner protection and process-death recovery. Backups hash retry inputs and validate their operation bindings; restore reconciles them in private staging.
- Query outcome stays separate from save status. Successful CLI envelopes carry `history_save` beside bounded `data`; errors carry it in `error.details`. The desktop retains previous results and pending draft provenance. Requested context is captured; contribution remains explicitly unavailable.
- The existing strict cancellation check exposed an uncancellable initial lock wait. Preparation now honors cancellation arriving during that wait while retaining complete terminal input. Finalization uses an independent bounded control and reuses the established history connection.

### Acceptance-to-evidence map

1. Identity/rejection/typed values: `history_tiny_ledger_limits_literal_pages_and_unchanged_snapshot`, `history_cli_literal_ledger_export_and_explicit_linked_rerun`, `history_cli_cancelled_submission_keeps_exit_and_inspectable_identity`.
2. Failed starts/no execution on retry: `history_failed_start_finalization_ack_and_retention_are_independent`, `history_cli_failed_start_retains_sql_and_retry_does_not_run`, `rendered_history_save_retry_preserves_actual_result_and_failed_start_keeps_draft`.
3. Known/unknown facts and captured context: independent core/CLI ledgers plus `backup_history_roundtrip_preserves_links_context_and_retry_and_rejects_corruption`.
4. Live/dead owners: `history_live_owner_replay_conflict_stale_and_backup_recovery`, real-child `history_cli_live_process_is_not_interrupted_and_killed_owner_recovers_unknown`, and existing rendered cancellation regression.
5. Failed finalization/lost acknowledgements/retention/changed and stale retries: the two core fault tests, `history_uncertain_ack_and_snapshot_refusal_retry_never_execute`, and the rendered save-retry test.
6. Literal search/pages/states/retry: core and CLI ledgers plus `rendered_history_empty_filter_paging_retry_and_safe_linked_draft`.
7. Exact export/linked rerun/protected draft: CLI ledger, rendered history test, `history_open_during_active_query_preserves_draft_link_and_result`, existing SQL replacement regression.
8. Prior-result/snapshot/limits: all three existing exact desktop regressions, core ledger unchanged-snapshot check, `history_query_payload_byte_limit_is_independent_of_save_status`.
9. Compatibility/restore/corruption: `history_read_only_legacy_and_atomic_first_write` (schemas 5 and 6, interrupted DDL, prior archive 4), knowledge upgrade/backup regression, backup history roundtrip/corruption, full backup integration target, and legacy CLI refusal without history sidecars.


## Plan Change Log

## Review Triage Log

### 2026-11-15 — Review pass
- verdicts: 2 findings — high 2, medium 0, low 0, false 0, maybe-false 0
- findings:
  - [high] [patch] Oversized desktop SQL leaves an unretryable recovery file — verified the unrestricted editor calls submit_query, retain publishes before validate_operation rejects SQL above the query bound, and backup/recover validate every retained input. Fixed by validating serialized recovery input before publication and retaining execution-invalid SQL within the independent 16 MiB recovery bound; exact invalid_sql rejection and subsequent recovery/backup/restore regression passed.
  - [high] [patch] Concurrent recovery can retain stale interruption input — verified the search page precedes owner-lock acquisition and no re-read guards a later recoverer after the first commits. The resulting operation is retained before revision conflict and poisons subsequent recovery/restore. Fixed by re-reading under the owner lock and skipping settled or changed-owner records before retention; deterministic stale-page concurrent recovery and subsequent backup/restore regression passed.

## Design Notes

Full route exceeds 100 lines and five files; high risk inherited from approved story. Repository initially clean and metadata refresh passed. Master is consistent with prerequisite 5.2's recorded branch authorization. No applicable ticket-8 run documents found. Prerequisite knowledge persistence is built, with schema 6 and operation-ledger precedents.

Use OS owner locks, not PID or elapsed-time heuristics. Retain complete immutable finalization before bounded uncancelled save/reconciliation, and retain snapshot facts before executing. Backup must cover pending recovery input rather than silently omit it. Search uses limit+1 and stable creation/identity keyset ordering. Contribution unavailable is explicit for arbitrary SQL; requested labels do not imply predicates.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --locked history`
- `cargo test --locked backup`
- `cargo test --locked --test cli`
- `cargo test --locked --lib desktop::tests::sql_replacement_protects_edits_but_not_generated_or_exported_sql -- --exact`
- `cargo test --locked --lib desktop::tests::failed_and_cancelled_reruns_keep_previous_result_provenance -- --exact`
- `cargo test --locked --lib desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation -- --exact`
- New rendered history tests and child-process tiny ledger oracle must cover all acceptance states above, including killed/live owners, lost acknowledgement, pagination and persistence retries executing no SQL. Record exact commands and results; never substitute code inspection for required surface checks.

### Recorded implementation checks (Windows, 2026-11-15)

- `cargo check --locked --tests --features desktop` passed during integration.
- `cargo test --locked history -- --test-threads=1` passed: 10 library, 1 alignment, 1 backup and 4 CLI matches (16 executed, not zero-match acceptance).
- `cargo test --locked backup -- --test-threads=1` passed: 7 library, 1 backup integration and 1 mapping integration matches.
- `cargo test --locked --test cli -- --test-threads=1` passed: all 24 tests, 558.13 seconds.
- Exact SQL replacement and failed/cancelled previous-result regressions each passed.
- The exact combined rendered snapshot/cancellation regression initially failed its unchanged two-second lock-wait cancellation assertion, both concurrently and in isolation. After the control fix it passed in isolation (48.55 seconds total). The threshold was not relaxed.
- The initial search tests exposed unavailable offline JSON functions; explicit searchable columns fixed them. Test fixtures use typed NULL for the established typed-result contract.
- Final targeted follow-up results are recorded below after the envelope byte-bound and cancellation fixes.

Final focused follow-ups after the status/connection fixes:

- `cargo test --locked --lib history -- --test-threads=1`: **11 passed**, 298.66 seconds. Includes byte-bound separation, both fault/recovery tests, schemas 5/6 archive compatibility, and rendered History states/draft/save-retry checks.
- `cargo test --locked --test cli history -- --test-threads=1`: **4 passed**, 73.15 seconds, including actual child termination and new envelope placement.
- `cargo test --locked --test backup -- --test-threads=1`: **6 passed**, 138.43 seconds; this runs the entire integration target, not just name-filter matches.
- `cargo test --locked --test cli cli_rejects_legacy_library_without_automatic_upgrade -- --exact`: **1 passed**, 2.73 seconds, including no history recovery/owner sidecars on unsupported input.
- `cargo test --locked --lib desktop::tests::rendered_history_empty_filter_paging_retry_and_safe_linked_draft -- --exact`: **1 passed**, 22.26 seconds, after checking the truly empty (not-yet-initialized) library state without migration.
- `cargo fmt --all -- --check`: passed at handoff.

All implementation tasks are complete. Parent full-route review remains required; no commit was created. Windows automated evidence does not complete the explicitly excluded installed-agent, release, or person-performed native acceptance gates.

Parent verification: formatting passed; full history filter 17 executed passed; backup filter 9 executed passed; full CLI 24 passed (473.28 seconds); all three exact desktop regressions passed, including combined snapshot/cancellation (47.26 seconds). All six matrix rows have executed passing coverage in the acceptance-to-evidence map. Staged unified diff read in full before verification.

## Auto Run Result

Status: built. Shared durable execution history is implemented for desktop and CLI, with bounded search/inspection, protected draft opening, explicit linked reruns, separate save outcomes, owner-lock recovery and schema-7/archive-4 compatibility.

Files changed:
- README.md — history commands and safe reuse guidance.
- This plan — implementation, acceptance mapping, review triage and verification record.
- docs/history-handoff.md — history API, bounds, lifecycle, recovery and backup contract.
- docs/interpretation-handoff.md — current schema and history contract reference.
- docs/knowledge-handoff.md — shared schema compatibility.
- scripts/package_application.py — include history handoff in packages.
- src/cli.rs — submission adapter and history search/get/export/rerun/retry/recover commands.
- src/core/backup.rs — validate/archive/restore history and complete recovery inputs.
- src/core/history.rs — durable lifecycle, immutable transitions, search, recovery and fault/concurrency tests.
- src/core/import/regenerate.rs — accept schema 7.
- src/core/knowledge.rs — update legacy-schema test fixture.
- src/core/locking.rs — nonblocking execution-owner locks.
- src/core/mod.rs — history module and requested timeout retention.
- src/core/query.rs — supplied execution identity and separate nonserialized save status.
- src/core/storage.rs — schema 7 initialization/read compatibility and recovery-aware reset.
- src/desktop.rs — history state, query outcome handling and protected draft provenance.
- src/desktop/catalog.rs — clear history selection/provenance on library deletion.
- src/desktop/history_ui.rs — standard asynchronous History window and explicit recovery/retry.
- src/desktop/query_ui.rs — History action, submission and independent save error/retry.
- src/desktop/tests.rs — rendered history/draft/failure/retry and active-query checks.
- tests/backup.rs — history/context/link/retry round-trip and corruption refusal.
- tests/cli.rs — independent ledger, exact export/rerun, failed-start retry, actual live/killed owner and legacy refusal.

Quick review reported two findings, both verified high and patched with local corrections: oversized SQL poisoning recovery storage, and a stale interruption transition from concurrent recovery. No findings were deferred or rejected. Patched entry counts: high 2, medium 0, low 0. The deterministic regressions and subsequent recovery/backup/restore checks passed.

Follow-up review recommended: true. The patches address demonstrated cases, but combined recovery races involving concurrent backup, reset and failed finalization have not had a second independent inspection. This recommendation follows the workflow's high-patch rule; the implemented acceptance checks pass.

Final parent verification after patches:
- cargo fmt --all -- --check — passed.
- cargo test --locked history -- --test-threads=2 — passed 19 executed matches: 13 library, 1 alignment, 1 backup and 4 CLI. Both review regressions ran.
- cargo test --locked backup -- --test-threads=2 — passed 9 executed matches.
- cargo test --locked --test cli -- --test-threads=2 — all 24 passed, 222.60 seconds.
- All three exact desktop regression commands in Verification — passed, including the unchanged strict cancellation assertions (combined test 44.89 seconds).
- The implementer also ran the full six-test backup integration target before review, and the two review regressions cover backup/restore after each corrected fault.
- Matrix audit: all six rows have executed passing coverage through the acceptance-to-evidence mapping and the two added review regressions.

Residual limits: the existing untyped SQL NULL decoding panic was observed during implementation; typed NULL::BIGINT uses the established lossless contract and passes. This pre-existing decoder issue was not changed. Fresh installed-agent history journeys remain assigned to 5.3, release acceptance to 5.6, and the existing 3.7 person-performed acceptance and other-platform checks remain pending. No result-row archive or historical snapshot retention is introduced.

Local reviewed commit only; no push.
### Epic 5 acceptance reconciliation (2026-11-16)

Status: **done — passed**. The user accepted all remaining checks in story 5.6 and explicitly requested reconciliation of Epic 5 tracking. See [final acceptance](story-verify-the-first-release-handoff-acceptance.json) and [handoff evidence](story-verify-the-first-release-handoff-plan.md). This closes this story's carried acceptance obligations and supersedes earlier pending/built/blocked statements in this chronological record. Existing implementation, review and test evidence is retained; no new test run or environment details are claimed.
