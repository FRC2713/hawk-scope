---
title: "Publish concurrent imports without duplicates or partial success"
type: feature
ticket: 2
created: "2026-11-11"
status: built
baseline_revision: "3a4754800723b9e744a7f4dfcccc686d93f43cee"
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: []
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** The opening tracer lacks explicit additional-robot imports and shared per-file mixed outcomes. Concurrent publication and retry must remain correct when identical content belongs to several robots.

**Approach:** Extend the existing safe publication path and expose a simple request/result contract through core, CLI and the existing single-file desktop. User decision: explicitly importing the same content under an additional robot is allowed; keep checks simple.

## Boundaries & Constraints

**Always:** Same-robot duplicates skip before considering other owners. Default cross-robot matches return structured unresolved choice without publication or held locks. Explicit additional-robot import preserves existing assignments and provenance. Prepare concurrently, serialize final checks/publication across processes, reconcile uncertain commits, preserve held-reader snapshots and committed per-file successes. Retain originals and exact observations. Windows development verification; small synthetic fixtures preferred.

**Never:** Silent reassignment, generic operation frameworks, reviewed-owner-set tokens, new storage backends, global cleanup, or full mixed-batch desktop UX. No decoder changes needed. Existing source UUID and robot/content identity supply durable recovery/retry identities.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Cross-robot | A owns bytes; B submits | Default structured choice; explicit permission creates B source | No existing assignment changes |
| Retry | A and B own bytes | Each robot skips to its own source | No arbitrary other-owner selection |
| Concurrent publication | Same and distinct files, including explicit extra robot | One publication per robot/content; distinct files both publish | Bounded lock wait; no lock held for choice |
| Mixed batch | Valid, invalid, duplicate, unresolved files | Ordered per-file outcomes preserve successes | Retry skips committed files |
| Cancellation/disk exhaustion | Failure before commit or during batch | Existing sources intact; no unfinished success; remaining files distinguished | Accurate cancellation/failure, safe retry |
| Interrupted/uncertain commit | Source publication interrupted | Reconcile durable marker before retry | Indeterminate stays explicit |
| Held reader | Writers publish after snapshot starts | Held raw rows unchanged; new reader sees commits | Preserve lifecycle guards |

</intent-contract>

## Code Map

- `src/core/import.rs`: `Library::import_with_progress` already prepares outside writer lock, uses unique staging/source IDs, flushes originals and commits source/fields/telemetry atomically. Reuse `reconcile_commit`. Replace arbitrary all-robot first-match lookup with selected-robot-first checking; add simple explicit permission and structured choice details.
- `src/core/mod.rs`: `Error.details` is available; add narrow disk-exhaustion classification and shared batch outcomes as needed.
- `src/core/locking.rs`: retain lifecycle shared and bounded exclusive writer locks; no new coordination layer.
- `src/cli.rs`: current single-file import; preserve existing single-file output compatibility while adding explicit cross-robot permission and ordered multi-file outcomes using core rules.
- `src/desktop/import_ui.rs`, `src/desktop.rs`: current single-file job/intake; use a standard explicit-choice button, structured owner details and attempt-scoped permission. Preserve catalog and SQL UI.
- `tests/catalog.rs`, `tests/cli.rs`, `tests/concurrency.rs`: reuse small fixtures, real runtime/process tests and existing durable reconciliation/termination assertions. Decoder oracle remains unchanged.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/import.rs`, `src/core/mod.rs` -- implement shared explicit resolution/options and per-file batch contract; retain safe publication/reconciliation and classify disk exhaustion.
- [x] `src/cli.rs` -- expose explicit additional-robot flag and mixed per-file results, documenting exit/envelope behavior.
- [x] `src/desktop/import_ui.rs`, `src/desktop.rs` -- expose explicit additional-robot action without carrying permission to a different intake.
- [x] `tests/catalog.rs`, `tests/concurrency.rs`, `tests/cli.rs` and adjacent desktop unit tests -- verify matrix through public core/CLI and actual process/runtime behavior using short fixtures and accurately labeled fault injection.
- [x] `README.md` -- document resolution, batch outcomes and retry behavior.

**Acceptance Criteria:**
- Given content under A, when B imports through CLI or desktop without permission, then a choice is shown; explicit additional-robot import succeeds under B and both A/B retries skip to their own original IDs.
- Given simultaneous same/distinct imports and a held reader, when publication settles, then exactly one source per robot/content is visible and held raw rows remain unchanged.
- Given mixed valid/invalid/duplicate/unresolved inputs, when CLI imports and retries, then results retain each file outcome and previously successful sources are not republished.
- Given cancellation, injected disk exhaustion or terminated publication, when reopening/retrying, then old retained bytes/raw rows remain intact and incomplete sources are never successful; uncertain outcomes are reconciled or reported indeterminate.

## Implementation Notes

- Implemented selected-robot-first deduplication, structured owner details, and attempt-scoped `ImportOptions::allow_additional_robot`; publication locks, transaction boundaries and durable-marker recovery remain in the established path.
- Added ordered core batch results (`completed`, `failed`, `not_attempted`) and CLI multi-path imports. CLI single-file envelopes remain compatible; incomplete batch details retain every per-file result and stop reasons.
- Added the desktop explicit additional-robot action using structured owners, with permission passed only to the launched job. New intake resets the outcome and changing the destination hides the previous choice action.
- Classified OS/database disk-exhaustion errors narrowly, including reconciled failed commits. Added small core/CLI/process fixtures and rendered/controller desktop tests. Disk-full coverage injects an OS-classified error at the pre-commit callback; it does not claim actual filesystem exhaustion.

## Plan Change Log

- User resolved the prior intent gap: content may also be imported under an additional robot, with no elaborate checks. Resume planning despite the prior blocked status; the sole untracked file was this run-generated plan, not unrelated user work. No implementation existed before this decision.

## Review Triage Log

### 2026-11-11 - Quick review pass
- verdicts: 1 finding - high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Non-Unicode batch paths could discard all CLI per-file results during serialization after publication. Verified `PathBuf` serialization rejects non-Unicode paths and both batch branches serialize after processing. Fixed with a display serializer on the existing path field; the Rust path remains intact and ordered outcomes retain association even when display labels collide. Regression covers completed, failed and not-attempted outcomes.

## Design Notes

Full route: expected changes exceed 100 lines across core, adapters and tests. High risk reflects publication correctness, not a need for new infrastructure. Existing source markers and robot/content identity are sufficient; preserve established atomicity and recovery.

## Verification

- `cargo fmt --all -- --check` -- formatting passes.
- `cargo test --locked --no-default-features` -- Windows verification passed: 3 core unit, 11 catalog, 4 CLI and 5 process tests; unchanged private decoder oracle remains separately ignored.
- `cargo test --locked --features desktop --lib` -- Windows verification passed: all 26 desktop/core library tests, including real background-job and rendered-choice/reset tests.
- `git diff --check` -- no whitespace errors.

## Auto Run Result

Prior run blocked on undefined cross-robot choices without code changes. User clarification now resolves that blocker. Baseline and clean-tree check were confirmed before implementation. Initial investigation reused accepted story 2.1 continuity and found no matching story-specific research run. Final status: built. Implementation, quick review, and post-patch verification are complete.



### Verification matrix audit

All matrix rows have executed passing coverage in both initial and final post-patch verification.
- Cross-robot/retry: `additional_robot_preserves_owners_and_retries_own_source`, `cli_mixed_batch_and_explicit_additional_robot`, `desktop_explicit_action_imports_and_next_attempt_requires_choice`.
- Concurrent publication/held reader: `simultaneous_identical_imports_publish_once`, `simultaneous_distinct_and_additional_robot_publications_preserve_snapshot`, `snapshot_survives_other_process_publication`, `writer_wait_is_bounded_across_processes`.
- Mixed batch: `cli_mixed_batch_and_explicit_additional_robot`.
- Cancellation/disk exhaustion: `batch_cancellation_and_injected_disk_full_preserve_commits`, `injected_failures_and_cancellation_are_atomic`.
- Interrupted/uncertain commit: `termination_during_publication_does_not_publish_partial_source`, `uncertain_commit_reconciles_durable_source_identity`.

### Delivered files

- `src/core/import.rs`: explicit additional-robot permission, selected-robot-first checks, structured choices, ordered batch outcomes and safe path serialization.
- `src/core/mod.rs`: narrow disk-full classification.
- `src/cli.rs`: multi-path imports, explicit permission flag and complete mixed-result envelopes.
- `src/desktop/import_ui.rs`: standard explicit-choice button, structured owners, attempt-scoped dispatch and UI/controller tests.
- `tests/catalog.rs`, `tests/cli.rs`, `tests/concurrency.rs`: small real-runtime/process regressions for ownership, mixed outcomes, recovery and snapshots.
- `README.md`: documented options, result/exit contract, retry and display-path behavior.
- This plan: resolved user decision, execution, review and verification record.

Review: quick lens, one medium patch applied; no deferred or rejected findings. Follow-up review recommendation: false (one medium patch with direct regression coverage; no unresolved specific risk).

Limits: disk-full evidence is OS-error injection at pre-commit, not physical volume exhaustion. Desktop evidence is rendering plus actual background-job tests, not a new interactive native acceptance session. The decoder and private-fixture path are unchanged; the multi-million-row private oracle was not repeated. Linux/macOS execution remains release-preparation work. No new cleanup mechanism or generalized operation identity system was introduced.

Final post-patch verification: formatting passed; core/CLI/process suite passed 23 tests (3 unit, 11 catalog, 4 CLI, 5 process); desktop library suite passed 26 tests. The unchanged private decoder oracle was explicitly ignored. A documentation-only trailing blank line found by the whitespace check was removed, and the check rerun. Review introduced one medium correction, no high/low corrections, no deferrals or rejections. Finalization commits the reviewed files locally without pushing.
