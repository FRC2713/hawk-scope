---
title: 'Review mixed batches and recover per-file outcomes'
type: feature
ticket: 5
created: '2026-11-11'
status: done
baseline_revision: 'c3b5c3d61a9bb7f8e3c5c52e578a618ff28c1f90'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 1
followup_review_recommended: false
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md']
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Desktop accepts a single file/run and collapses successful per-file outcomes. Analysts cannot review and resolve a mixed batch before committing it or retain individual choices through recovery.

**Approach:** Compose existing WPILog/Hoot import services behind a shared whole-batch review/request contract, expose decision/ready/excluded groups in desktop and the same explicit choices in headless CLI, and retain all per-file outcomes for retry.

## Boundaries & Constraints

**Always:** Preserve intake and decisions through contextual robot creation/cancel and nonmodal hide/reopen. Require explicit ambiguous Hoot destination and cross-robot permission. Recheck ownership under existing publication locks. Preserve source/run provenance, separate replay recordings, retained bytes, committed successes and cancellation/indeterminate semantics. Use existing egui widgets and short synthetic tests. Keep robot ownership permissions scoped to their reviewed target.

**Never:** Infer a native run from loose parent folders, align clocks, silently assign unresolved files, rewrite established atomic publication, mutate ticket entries, mark this ticket done, or run tickets.py mark outside HALT.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Mixed review | WPILog, loose Hoot, declared run, excluded input | Whole batch shows ready/decision/excluded groups without publication | Unsupported/unavailable inputs remain identifiable |
| Decisions | New/attached session and cross-robot content | Explicit per-group choices; ownership and recording boundaries preserved | Unresolved entries do not publish |
| Robot form | Populated batch, create/cancel/validation | Paths and choices survive; new robot selected | Stale ownership/attachment choices invalidated on target change |
| Partial recovery | Success, decode failure, cancellation, remaining work | Ordered per-file outcomes; committed source discoverable after reopen | Remaining work not attempted; uncertain outcome prevents blind retry |
| Retry/race | Prior success, changed ownership after review | Retry skips same-robot bytes; final checks still require ownership choice | Never silent reassignment |

</intent-contract>

## Code Map

- `src/core/import.rs`: shared ImportBatchOutcome/FileOutcome and import_batch_with_progress/import_selection_with_progress already preserve success and stop conditions. Reuse import_assigned atomic publication and recover_run_assignment partial-run anchors. hoot_evidence/run_files provide explicit run evidence. Add adjacent review module rather than replacing safe importer.
- `src/desktop.rs`: Intake is single path/global destination, picker uses pick_file, multiple drops rejected. Poll refreshes catalog after partial failure; retain this. Extend intake and mutation results for batch review.
- `src/desktop/import_ui.rs`: reuse nonmodal Window, ComboBox, robot form and background Job/cancel. Replace success collapse with typed per-file outcomes and group controls.
- `src/cli.rs`: existing multi-file command has global destination/ownership flags; retain compatibility and add heterogeneous review/execute manifest interface using shared rules.
- `tests/catalog.rs`, `tests/hoot.rs`, `tests/cli.rs`, `src/desktop/tests.rs`: small synthetic fixture and public catalog/CLI/controller patterns. Preserve partial_run_retry_recovers_assignment_before_repaired_first_file coverage.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/import.rs`, `src/core/import/review.rs` -- add nonpublishing review, resolved-group execution and ordered outcomes using existing safe publication, grouping and stop contracts.
- [x] `src/desktop.rs`, `src/desktop/import_ui.rs` -- support multiple files/runs, group decisions/exclusion, retained choices through robot form, per-file outcomes and retry/cancel.
- [x] `src/cli.rs`, `README.md` -- expose and document same per-group review/execute choices headlessly, preserving simple flags.
- [x] `tests/batch_review.rs`, `tests/cli.rs`, desktop tests -- verify every matrix row using small fixtures and public outcomes, with deterministic fault injection.

**Acceptance Criteria:**
- Given mixed desktop intake, when reviewing and resolving groups, then ready/decision/excluded categories and explicit create/attach/ownership controls appear before publication, and creation/cancellation preserves all intake.
- Given equivalent CLI review choices with desktop closed, when executing them, then selected sources appear under the same robot/session/recording rules and excluded or unresolved files are never silently assigned.
- Given a mixed batch with an injected failure and cancellation of remaining work, when reopening and retrying, then committed files remain discoverable, all file outcomes remain visible, retries skip content duplicates and unresolved choices stay explicit.

## Implementation Notes

Repair implementation: pending ownership inspection, lossless native-path requests, invalid empty-group rejection, content-free exclusions, expanded run stop outcomes, and content-anchor loose-session recovery are added. Review jobs now retire without blocking edits/reset and use debounced refresh. Failed publication workers produce explicit per-file indeterminate outcomes. New rendered interaction test covers robot form, ownership/destination, Cancel import, retry and session navigation; CLI attachment and focused core repairs are covered. Independent verification: 43 core/CLI tests and 29 desktop tests; two private fixtures intentionally ignored.

- Added shared nonpublishing review and per-group execution in `src/core/import/review.rs`, reusing atomic publication and run retry anchors. Permission binds to destination robot; final checks remain authoritative.
- Desktop supports multiple files/runs, background review, per-group choices and exclusion, contextual robot creation, retained typed attempt history, hide/reopen and cancellation. Reviewed run membership is frozen.
- CLI adds bounded JSON manifest `import-review` and `import-execute`; existing flags remain compatible. README documents envelopes and recovery.
- Small tests cover mixed review, scoped ownership, failure/cancel/reopen/retry, run anchors/replays, robot creation/cancel/validation and uncertain results. No private large-log sweep or manual native session was performed.

## Plan Change Log

### Repair 1 — whole-batch recovery and desktop acceptance
Review exposed lost review-stop membership, pending ownership conflicts, loose-group session drift, UI-thread review waits and missing interaction evidence. Amend implementation tasks to close these demonstrated states. KEEP shared typed review/outcomes, existing atomic importer and final ownership checks, declared-run recovery, separate loose/replay recordings, manifest compatibility, contextual robot form, retained attempt history and all passing regression coverage. First implementation saved outside repo at `C:/Users/wtoth/AppData/Local/Temp/hawk-2-5-preserve-first-implementation.patch` as preservation reference; re-derive against corrected requirements rather than restoring known-bad behavior.

Additional execution requirements:
- `src/core/import/review.rs`: reject empty groups; avoid all content reads for explicit exclusions; keep expanded run membership in stop outcomes; consider identical pending bytes across target robots during whole-batch review; ensure serialization remains safe for non-Unicode paths without substituting executable paths.
- `src/core/import.rs`, review module: preserve the chosen session of a partially successful loose multi-file CreateSession group on retry, including repaired-first ordering. Use committed content/group evidence, never label-only association; reject conflicting anchors and keep separate recording identities.
- `src/desktop.rs`, import UI: do not synchronously join active review workers on edits/reset; debounce review changes and invalidate stale readiness, provide review cancellation with consistent import budget. Publication worker failure must retain/reconstruct explicit per-file uncertainty and prevent blind retry.
- Tests: add empty/excluded/pending-owner/review-stop/loose-retry regressions and retained-run-membership-after-added-file test. Add a realistic rendered egui interaction journey covering mixed-format destinations/ownership, actual robot form cancel/create, actual Cancel import, partial results/retry and Open session. Add CLI attachment check. OS file picker invocation itself need not be automated; intake is tested through the same picker/drop handler. Preserve small deterministic fixtures and avoid large logs.

## Review Triage Log

### 2026-11-11 — Review pass 1
- verdicts: 20 findings — high 1, medium 18, low 0, false 1, maybe-false 0
- findings (lens report order):
  - `[medium]` `[patch]` Edge: empty group disappears into complete success — empty paths yield no outcomes and all(empty) is true; reject malformed groups or retain invalid completion.
  - `[medium]` `[patch]` Edge: excluded content can abort review — excluded flag is checked only after fingerprint/header reads; skip content reads for explicitly excluded groups.
  - `[medium]` `[bad_plan]` Edge: review cancellation loses expanded run paths — error fallback uses original unexpanded request; preserve discovered membership when reporting review stops.
  - `[medium]` `[patch]` Blind: empty group reports success — same verified empty-outcome defect above.
  - `[medium]` `[bad_plan]` Blind: pending cross-robot duplicates appear ready — ownership query sees only committed sources, so later group conflicts only after first commits; include pending ownership evidence before execution.
  - `[medium]` `[patch]` Blind: excluded groups still read bytes — same verified exclusion defect above.
  - `[medium]` `[bad_plan]` Blind: replacing review joins UI thread — Job::drop joins synchronously and refresh_review replaces an active job; retain cancelled workers until completion without UI joining.
  - `[medium]` `[bad_plan]` Blind: each label keystroke rehashes batch — changed text triggers refresh_review immediately; defer/debounce expensive rereview while keeping stale decisions non-executable.
  - `[medium]` `[patch]` Blind: desktop review budget differs — review Job uses 120 seconds versus 1800 for imports/CLI; use consistent budget and review cancellation control.
  - `[high]` `[bad_plan]` Blind: loose-group retry splits session — importer allocates fresh session and recover_run_assignment returns immediately without run_directory; preserve explicit group session across partial retry without merging recordings or unrelated same-label sessions.
  - `[medium]` `[bad_plan]` Blind: cancelled run review loses files — same expanded-membership fallback defect above.
  - `[medium]` `[patch]` Blind: review request PathBuf serialization can fail — raw request embeds paths unlike display-safe file review; make non-Unicode serialization safe without silently executing substituted paths.
  - `[medium]` `[bad_plan]` Blind: worker failure permits blind retry — error branch only stores import_error and has_uncertain_import examines history; retain per-file uncertainty/reconciliation state and block retry on failed publication worker.
  - `[medium]` `[patch]` Verification: frozen run membership lacks regression — pre-verified test gap; add file after review, refresh/execute, assert only original membership imported.
  - `[medium]` `[bad_plan]` Intent: desktop journey is controller-only — tests call methods and mutate choices rather than controls; add interaction coverage of actual egui controls at realistic viewport.
  - `[medium]` `[bad_plan]` Intent: mixed-format recovery is split across scenarios — desktop recovery uses only WPILog; exercise mixed-format create/attach/ownership and recovery together.
  - `[medium]` `[bad_plan]` Intent: Cancel control untested — callback cancels Control directly; exercise rendered Cancel action with deterministic paused worker.
  - `[medium]` `[bad_plan]` Intent: attachment only has service-level coverage — add desktop attachment control and CLI manifest attachment journey.
  - `[medium]` `[bad_plan]` Intent: Open session navigation untested — click rendered action and verify catalog selection after partial success.
  - `[false]` `[reject]` Intent: durable intake differs from durable publication — ticket requests preservation through Create robot/cancel, not process restart; in-memory intake plus reopened committed-source tests meet that stated scope.

### 2026-11-11 — Review pass 2
- verdicts: 19 findings — high 1, medium 11, low 1, false 5, maybe-false 1
- findings (lens report order):
  - `[medium]` `[patch]` Blind: invalid/excluded pending groups contaminate ownership — pending map is populated before eligibility validation; filter contributors to viable publication candidates.
  - `[false]` `[reject]` Blind: one unavailable member excludes whole group — group is the explicit destination/eligibility unit and review visibly excludes it with per-file reasons before execution; no promise allows partially resolving a single declared group. Independent desktop files already have independent groups.
  - `[medium]` `[patch]` Blind: excluded run still traversed — expand_request precedes exclusion; skip directory expansion for explicit exclusions and retain directory result.
  - `[medium]` `[patch]` Blind: enumeration ignores cancellation — run_files has no checks and expansion precedes Control; add bounded checkpoints preserving discovered membership.
  - `[medium]` `[patch]` Blind: missing Cancel review — spinner has no action despite existing job cancellation method; wire the action and preserve intake.
  - `[high]` `[patch]` Blind: arbitrary content overlap overrides Create session — new recover_loose_assignment accepts any existing content; replace implicit recovery with an explicit attachment decision whenever new content overlaps committed anchors. Fully duplicated retry may skip without new publication.
  - `[medium]` `[patch]` Blind: conflicting anchors appear Ready — review lacks the check execution performs; surface required attachment before publication, using the same committed-session evidence.
  - `[low]` `[reject]` Blind: expanded manifest may exceed 1 MiB — true for very large selections, but execution accepts the original run manifest and documented input bound is explicit. Large frozen manifests are uncommon; changing the public size policy is disproportionate here. Residual limit recorded.
  - `[medium]` `[patch]` Blind: empty execution loses validation detail — complete=false fixed prior false success, but CLI emits empty batch_incomplete; reject malformed empty manifests at input validation with invalid_arguments.
  - `[medium]` `[patch]` Blind: final-lock ownership race lacks direct test — existing new test races before rereview; inject competing publication at Prepared to prove final check.
  - `[medium]` `[patch]` Verification: desktop membership regression still missing — carried: same verified gap as pass 1; core test manually freezes request, so add the originally required desktop controller test. This previously routed patch remains outstanding rather than a second independent defect.
  - `[medium]` `[patch]` Edge: blocking nonregular input — fingerprint opens supported paths without regular-file check; reject nonregular content before opening, including header path.
  - `[medium]` `[patch]` Edge: enumeration cannot cancel — same demonstrated traversal defect above.
  - `[medium]` `[patch]` Edge: no review cancellation action — same missing UI action above.
  - `[false]` `[reject]` Intent: selective execution differs from strict gate — ticket requires whole-batch review and no silent unresolved assignment, not all-groups gate; unresolved groups are explicitly not attempted.
  - `[false]` `[reject]` Intent: harness bypasses picker and initial start — native picker is not an acceptance requirement; same intake handler and start_batch_import are exercised through retry button, with injected job only to deterministically pause cancellation.
  - `[false]` `[reject]` Intent: restart intake persistence absent — carried: ticket requests form/cancel preservation, not process-restart workflow restoration.
  - `[false]` `[reject]` Intent: CLI cancellation mainly core-tested — shared Control and batch result mapping remain exercised; reviewer describes evidence distribution without showing a missing changed cancellation branch.
  - `[maybe-false]` `[reject]` Intent: accepted layout cannot be determined from diff — companion UX was examined during planning and scopes prior tracer; reviewer has no concrete layout defect. Would need a specified conflicting accepted layout to establish even cosmetic harm.

Patch routing: existing request, destination, outcome, cancellation and UI surfaces suffice. Fixes are local validation/control wiring plus targeted tests; no new public operation or durable entity is required. Loose overlap is made an explicit choice using existing AttachSession rather than inferred identity.
Pass 2 patch outcomes: all nine grouped patch entries were fixed and inspected (one high, eight medium). Pending owners now come from otherwise valid groups; excluded runs bypass enumeration; traversal checks Control and retains discovered members; nonregular paths fail before reads. Cancel review preserves intake. Loose CreateSession overlap now requires explicit AttachSession rather than automatic recovery; duplicate-only retry remains safe. CLI validates empty manifests. Final-lock ownership race and desktop retained-membership regression tests were added. No findings deferred. Rejected rows above retain individual reasons.

## Design Notes

Full route: several hundred lines across core and adapters. Existing master holds preceding epic work and clean metadata refresh passes. Story 2.3 continuity carries explicit declared-run membership and retry anchors; story 2.2 supplies structured outcomes and additional-robot choices. Existing UX companions describe the tracer and defer batch choices; retain their nonmodal/form behavior while implementing this ticket's whole-batch extension. No matching ticket-specific research run or human-only external action exists.

## Verification

- `cargo fmt --all -- --check` -- formatting passes.
- `cargo test --locked --no-default-features` -- short core, CLI, grouping and process regressions pass; private large fixtures stay ignored.
- `cargo test --locked --features desktop --lib` -- rendered/controller and actual background-job batch/form/outcome tests pass.
- `git diff --check` -- whitespace clean.


## Follow-up review repair — 2026-11-11

Orchestrator constraints: preserve the existing plan status (built), never mark done or call tickets.py mark except HALT, never edit existing deferred-work ledger entries. Do not change the intent-contract. Existing code is committed at 4aff8d7d541b3ef898c628fc50d857f5af4a49b8; this follow-up has no uncommitted implementation to revert. Preserve this committed implementation and re-derive the affected paths below. No source changes from this follow-up have yet been made.

KEEP: all prior working behavior, atomic importer and publication locking, shared per-file contract, native paths, declared-run identities, explicit attachment, nonblocking review retirement, rendered journey and small synthetic fixtures. Do not restore first-pass known-bad behavior. Existing triage rows and deferred entries remain unchanged.

Repair tasks (dependency order):
- src/core/import/review.rs, src/desktop.rs, README.md: represent whether a run's membership has already been expanded, including the empty set. Add a defaulted request flag if needed; old nonempty requests remain frozen and old directory-only requests still expand once. Desktop must retain expansion state through refresh and robot changes. Given an empty reviewed run, when a file appears later and its returned request is refreshed/executed, then no unseen file is imported. Test core and desktop, including serde round-trip.
- src/core/import/review.rs and src/core/import.rs: reuse existing run-anchor destination validation during nonpublishing review so an attachment conflicting with an already committed run is Decision, not Ready. Do not duplicate SQL/anchor logic or publish during review. Given partial run membership anchored to session A, when attached to B, review explains the conflict and execution publishes nothing. Test both conflict and valid same-session retry.
- src/desktop/import_ui.rs: give the editable session label a stable explicit ID scoped by group so changing categories/evidence does not lose keyboard focus. Add a small rendered focus regression.
- src/desktop.rs and src/desktop/import_ui.rs: worker failure must preserve explicit exclusions as NotAttempted/excluded; retain review-time group/destination context for every attempt, including failure history, so repeated paths aimed at different robots can be distinguished. Keep core's shared ImportBatchOutcome contract; desktop may store parallel attempt context, and batch errors can carry context in existing Error.details rather than adding a new result envelope. CLI failures must identify group index and requested robot in existing structured error details; existing error detail fields must be preserved. Test repeated paths under two robots and worker failure with an excluded group.
- src/desktop.rs and src/desktop/import_ui.rs: ordinary New batch/reset must not erase an indeterminate attempt. Require an explicit acknowledgment that committed sources were checked before clearing uncertainty; preserve access to catalog and existing results until that action. No automatic reconciliation claim. Test ordinary reset retains guard/history and the explicit acknowledgment permits starting over.
- tests/hoot.rs: add a direct import_selection_with_progress loose CreateSession repaired-first partial-retry test. It must return required_choice and leave source/session counts unchanged; this specifically bypasses review_batch to cover legacy CLI's guard.
- src/desktop/tests.rs: exercise successful attachment publication through the desktop job after selecting attachment, and assert the source's actual session. Existing mixed journey clears attachment by changing robots and therefore does not cover this result.

## Review Triage Log — follow-up pass 1

- verdicts: 17 findings — high 0, medium 9, low 2, false 6, maybe-false 0
- findings (report order):
  - [medium] [bad_plan] Blind: empty reviewed run is re-expanded — expand_request tests only empty inputs, so later files can become executable. Repair explicit expansion state and desktop retention.
  - [medium] [bad_plan] Blind: run-anchor attachment conflict appears Ready — review checks session ownership but recover_run_assignment alone checks anchored destination. Reuse that check during review.
  - [false] [reject] Blind: one unavailable member excludes group — carried: prior pass 2 establishes explicit group eligibility; the whole group is visibly excluded, not silently lost.
  - [low] [reject] Blind: expanded manifest exceeds size bound — carried: documented 1 MiB policy and original run manifests; expanding the limit for unusually large selections is disproportionate.
  - [low] [reject] Blind: pauses while typing can rehash sources — 300ms debounce and cancellable off-thread inspection already fix per-keystroke blocking; pauses can still re-read content, but a persistent evidence cache adds invalidation complexity for this intermittent cost.
  - [medium] [patch] Blind: text editor identity moves with category — egui auto widget identity includes layout position even inside push_id; assign explicit stable group-scoped label ID.
  - [medium] [bad_plan] Blind: worker failure labels explicit exclusions uncertain — executing_paths drops exclusion state. Preserve known excluded outcomes in recovery.
  - [medium] [bad_plan] Blind: failed repeated paths lack destination identity — failures carry only path/error and desktop renders only these, unlike completed outcomes. Preserve per-attempt context and add group/robot details to structured failures.
  - [medium] [bad_plan] Blind: ordinary New batch erases uncertainty — reset_intake unconditionally replaces Intake. Require explicit acknowledgment of checking committed sources.
  - [false] [reject] Blind: pending ownership absent until other decisions resolved — incomplete destinations cannot execute and are already Decision; after resolution the next mandatory review shows ownership before any publication. No silent assignment or false Ready occurs.
  - [medium] [patch] Verification: direct legacy loose-retry guard lacks regression — accepted pre-verified gap; test import_selection_with_progress directly, bypassing review rejection.
  - [medium] [bad_plan] Edge: empty reviewed run imports later files — same verified membership defect; explicit expansion-state repair.
  - [false] [reject] Intent: strict whole-batch gate — carried: ticket permits explicitly unattempted unresolved groups; no all-groups gate is specified.
  - [false] [reject] Intent: durable intake/history restoration — carried: form/cancel and in-session retention are requested; process-restart intake persistence is not.
  - [medium] [bad_plan] Intent: desktop attachment is cleared before publication — rendered journey changes robot after selecting attachment; add successful desktop attachment outcome coverage.
  - [false] [reject] Intent: integrated journey uses paused job and distributed tests — carried: deterministic Cancel path plus actual Retry job and complementary grouping tests cover specified behavior without requiring every variant in one test.
  - [false] [reject] Intent: accepted design provenance unestablished — carried: no concrete conflicting layout is identified; prior planning examined companions.

## Plan Change Log — follow-up repair 1

Triggered by empty-set membership, run-anchor readiness, failure context, uncertainty reset and desktop attachment evidence. Amendments above close these demonstrated gaps. KEEP instructions above preserve the committed implementation; there are no uncommitted code changes to revert. Review loop iteration for this follow-up is 1; plan status remains orchestrator-owned.

### 2026-11-11 — Follow-up review pass 2

- verdicts: 16 findings — high 0, medium 3, low 5, false 8, maybe-false 0
- findings (report order):
  - [medium] [patch] Blind: failed enumeration freezes empty membership — run_expanded is set before checking traversal success. Set it only on success; test missing-run recovery after access is restored. The existing unavailable-run reason remains visible; no successful membership is claimed on failure.
  - [false] [reject] Blind: cancellation discards reviewed membership — cancelled review never completed or returned an accepted reviewed selection; desktop retains original intake. Successful review membership is frozen and executed cancellation outcomes retain discovered members. Refreshing an incomplete review does not violate the completed-review freeze contract.
  - [false] [reject] Blind: unavailable member excludes healthy siblings — carried: explicit group eligibility and visible per-file reasons; prior passes rejected changing the group boundary.
  - [false] [reject] Blind: no deliberate run reselect — Choose run directory adds a newly selected group and Exclude this group preserves all other groups/decisions; New batch is not required. Refresh review intentionally preserves reviewed membership.
  - [low] [reject] Blind: expanded manifest can exceed input bound — carried: documented 1 MiB bound; original manifests remain accepted. Additional large-selection protocol is disproportionate for this rare limit.
  - [low] [reject] Blind: label pauses rehash content — carried: cancellable background work and debounce address UI blocking; persistent evidence invalidation adds complexity for this intermittent cost.
  - [low] [reject] Blind: run-anchor validation rereads content — true extra sequential read for committed anchors, but changing shared assignment validation to accept externally cached evidence increases consistency complexity; no incorrect outcome or violated latency requirement shown.
  - [low] [patch] Blind: prepare ownership SQL per file — same statement is prepared in the loop; prepare once and reuse. Digest-level query caching is unnecessary for the direct correction.
  - [false] [reject] Blind: CLI must parse recovery prose — clients can discover sessions through the existing structured catalog and choose AttachSession; review provides actionable reasons. No contract requires automatic extraction of suggested session IDs from review.
  - [low] [patch] Blind: native path accepts unknown fields — add serde deny_unknown_fields to native-path variants; malformed-object regression protects strict validation without changing valid manifests.
  - [medium] [patch] Verification: missing containment review regression — accepted pre-verified gap; test existing outside-run Hoot input returns Excluded with boundary reason and no publication.
  - [medium] [patch] Edge: transient traversal failure permanently freezes — same verified expansion-flag defect; successful traversal alone sets the flag.
  - [false] [reject] Intent: initial mixed publication job injected — carried: deterministic cancellation harness exercises actual Cancel and Retry; separate attachment test clicks actual initial Import and proves publication.
  - [false] [reject] Intent: complementary attachment and recovery scenarios — no requirement puts all variants into one uninterrupted UI test; both actual attachment and mixed recovery are observed.
  - [false] [reject] Intent: handler intake and service reopening — carried: native picker automation and process-restored intake are not acceptance requirements; shared intake handler and durable reopened catalog outcomes are covered.
  - [false] [reject] Intent: process-level mixed CLI cancellation absent — carried: shared Control, outcome mapping, CLI process envelope and cancellation tests exercise the changed contract; no untested changed process cancellation branch identified.

Pass 1 repair verification: 53 core/CLI tests passed, 37 desktop-feature tests passed, two private-fixture tests intentionally ignored; fmt and whitespace checks passed. The initial concurrently run baseline desktop suite hit two 5-second harness deadlines; isolated baseline and repaired suites passed without timeout changes. Final suites run sequentially.

Pass 2 patch groups: one medium implementation correction (failed expansion), one medium verification gap (containment), two low direct corrections (statement reuse, strict native objects). No deferred additions and no existing deferred-work ledger entries changed. Follow-up recommendation is false if final verification passes: no high patch in this follow-up pass.

## Auto Run Result

Status: built. This was a follow-up thorough review of ticket 2.5. The plan's existing built status was preserved throughout; the ticket entry was not edited and tickets.py mark was not run. The orchestrator owns final completion. No human decision or human-only external action remains.

Delivered shared mixed-format review/execution and desktop/CLI choices from the committed implementation, with follow-up repairs for frozen empty-run membership, failed-traversal recovery, run-anchor readiness, stable label focus, destination-specific failure context, known exclusions during worker failure, and explicit acknowledgment before clearing uncertainty. Legacy loose-group retry, desktop attachment publication, directory boundaries and native-path strictness now have direct regressions.

Files changed in this follow-up:
- src/core/import/review.rs: successful-expansion state, shared run-anchor validation, group/robot failure diagnostics, reusable ownership statement, strict native-path objects.
- src/desktop.rs: retain expansion and attempt context, preserve exclusions on worker failure, guard ordinary reset.
- src/desktop/import_ui.rs: stable label ID, readable result destinations, explicit checked-sources acknowledgment.
- tests/batch_review.rs: empty-run freeze/recovery, conflicting anchors, error context, containment and malformed-path regressions.
- tests/hoot.rs: direct legacy loose-group repaired-first retry guard.
- tests/cli.rs: real CLI process verifies repeated-path failure destination identity.
- src/desktop/tests.rs: rendered label focus, uncertainty/reset behavior, empty run retention and actual attachment publication.
- README.md: expansion flag and structured failure-context guidance.
- This plan: append-only review findings, repair requirements and final verification; followup_review_recommended set false. Existing deferred list and ledger entries untouched.

Review: four independent lenses ran twice in this invocation. Follow-up pass 1 recorded 17 findings (9 medium, 2 low, 6 false), triggering one repair loop and closing its two targeted patch findings. Pass 2 recorded 16 findings (3 medium, 5 low, 8 false). Its four grouped patches are complete: 2 medium (failed expansion and containment verification), 2 low (statement reuse and strict path validation), 0 high. No items deferred. Every rejection and its reason is retained in the triage rows, including carried group-boundary, manifest-limit, restart-persistence, picker, distributed-test and CLI-cancellation findings. No substantive intent contradiction was found. Follow-up review recommendation: false, because this follow-up's final patch pass contained no high entry; no specific outstanding high-risk repair remains unverified.

Final independent verification after all patches:
- cargo test --locked --no-default-features: 56 passed (5 library, 22 batch, 11 catalog, 9 CLI, 5 concurrency, 4 Hoot); 2 private-fixture tests intentionally ignored.
- cargo test --locked --features desktop --lib: 37 passed.
- cargo fmt --all -- --check: passed.
- git diff --check: passed before final metadata and checked again for commit.

Matrix audit: mixed review is covered by mixed_review_is_nonpublishing_and_never_assigns_unresolved_inputs and rendered_mixed_batch_form_cancel_recovery_and_navigation; explicit choices by ownership_is_rechecked_and_permission_is_bound_to_its_target, pending_identical_bytes_require_permission_before_publication and rendered_attachment_publishes_through_desktop_job_into_selected_session; robot form by mixed_batch_review_retains_groups_and_robot_form_choices and the rendered journey; partial recovery by failure_cancel_reopen_and_retry_preserve_all_file_outcomes, background_batch_retains_each_outcome_and_retry_history and worker_failure_retains_exclusions_destination_context_and_reset_guard; retries/races by publication_lock_rechecks_ownership_created_after_whole_batch_review, declared-run anchor tests, direct loose_create_repaired_first_retry_requires_explicit_attachment, and frozen-membership tests. All named tests ran and passed in final verification.

Residual limits: no manual native picker session, large private-log sweep or installed Linux/macOS check in this development increment. Native desktop interaction is verified with real egui events and actual background publication jobs. Intake history remains in-session. Manifests remain bounded to 1 MiB. Review may reread large content after settled edits and for run anchors; cancellation is checked between OS operations. These are recorded limitations, not new deferred ledger entries. Changes are committed locally without pushing.
