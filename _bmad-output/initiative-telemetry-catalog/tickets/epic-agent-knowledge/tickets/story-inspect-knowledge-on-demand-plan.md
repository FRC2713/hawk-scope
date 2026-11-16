---
title: 'Inspect knowledge on demand'
type: 'feature'
ticket: 4
created: '2026-11-15'
status: done
baseline_revision: '6cf9ea6b929ec7cf259aab58c5a0d7e0c3c033f0'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-inspect-knowledge-on-demand.md', 'C:/Users/wtoth/Src/hawk-scope/docs/knowledge-handoff.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md']
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Saved sourced knowledge can be inspected through CLI but has no desktop inspection surface.

**Approach:** Add a standard nonmodal Knowledge window under More in Catalog and SQL. Share authoritative read-only scope/search services and display complete retained evidence with honest loading, refresh and recovery states. All seven approved story criteria are binding.

## Boundaries & Constraints

**Always:** Initially All knowledge; explicit robot identity or season scope; robot includes its own/season/global notes, season includes season/global only. Filter in the database before bounding. Keep contradictions separate. Render details entirely from one committed Note revision. Preserve SQL edits, active query/cancellation, previous result provenance and changed-input labels. Preserve filters across close/reopen and errors. Historical evidence is retained, not freshly verified.

**Never:** Editing/confirmation/deletion controls, hidden Catalog-selection filtering, retained-SQL execution, history creation, schema migration, permanent navigation, report browser, status filtering, pagination framework, cross-launch state or broader human acceptance claims.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Scope/search | All, robot, season and title/claim text | Correct literal membership; honest bounded results | Empty library versus no matching knowledge distinct |
| Selection/evidence | Saved note with long claim and independent evidence | Selectable complete details, exact typed values and excerpt/limits | Missing original document/report does not hide retained evidence |
| Async changes | Rapid searches/selections, delayed reads | Only current request publishes; hidden selection clears with explanation | Never substitute another note; old jobs do not block UI |
| Refresh | Concurrent refinement, matching or hidden/missing selection | Same filters, current coherent committed revision if applicable | Prior content clearly Last loaded with its context on failure |
| Retry | First or later list/detail read failure | Local error, relevant recovery, same requested read and filters | Never empty success; no wrong-note details |
| Integration | Dirty SQL, active query, old results, unsupported schema | Read-only inspection, preserved SQL behavior, keyboard/local scrolling | Actionable schema/read error without migration |

</intent-contract>

## Code Map

- `src/core/knowledge.rs`: `knowledge_search` filters SQL before limit (1-100), returns JSON summaries and `more`; `knowledge_get` reads a complete typed Note. Read-only transaction/schema gates already exist. Add minimal typed desktop read support/global has-knowledge fact in same transaction. Summary scope has irrelevant null fields: do not deserialize blindly into deny-unknown Scope. Validate selected membership independently of first bounded page. Seasons may exist without Catalog robots.
- `src/core/storage.rs`: existing read-only schema 5/6/7 support; reuse, no migration changes.
- `src/desktop/knowledge_ui.rs` (new): viewer state, generation-aware workers, list/details and failure states. Reuse standard Window/ScrollArea/ComboBox/TextEdit/Label patterns from history_ui, but not its busy-request suppression or stale selection behavior.
- `src/desktop.rs`: Job drop cancels and joins; retire superseded jobs until finished as with retired_reviews, or serialize latest-request scheduling. Add independent viewer state, More entry, polling/busy/cancel/render integration. No focus stealing on completion.
- `src/desktop/model.rs`: Catalog::robot_label supplies readable disambiguated robot names; no selected robot filter. Scope must support arbitrary saved seasons.
- `src/desktop/catalog.rs`: reset clears viewer state and invalidates workers alongside History.
- `src/desktop/tests.rs`: rendered frame/click/keyboard helpers, poll_until and History tests; add focused viewer contract checks. Existing strict combined snapshot/cancellation test must run alone.
- `tests/cli.rs`, `scripts/verify_knowledge.py` if present: existing create/search/get fixtures. Add a small CLI-created native-inspection fixture/harness as needed, preserving independent literal expectations.
- `docs/knowledge-handoff.md`: document entry point, state/read semantics and bounds.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/knowledge.rs` — add only needed read support for accurate global-empty/scopes/selected membership and test exact applicability, bounded search and unsupported-schema immutability.
- [x] `src/desktop/knowledge_ui.rs`, `src/desktop.rs`, `src/desktop/catalog.rs` — implement independent viewer with standard widgets, stale-response suppression, complete evidence and context-preserving recovery.
- [x] `src/desktop/tests.rs`, `tests/cli.rs` or a focused `scripts/verify_knowledge_viewer.py` — cover all matrix edges using small fixtures, real CLI creation/refinement, independent expected membership and retained exact evidence.
- [x] `docs/knowledge-handoff.md`, this plan — document behavior and record exact automated and agent-operated Windows evidence and residual release gates.

**Acceptance Criteria:**
- Given Catalog or SQL and an open library, when More > Knowledge is opened, filtered, closed and reopened, then a nonmodal read-only window retains explicit filters and begins with All knowledge.
- Given two robots in one season, one in another and global/season/robot notes, when desktop searches titles/claims within each scope, then literal expected membership is visible, contradictions stay separate and bounds are disclosed; a selected matching note outside the first bounded page stays inspectable.
- Given a CLI-created note with long content, unavailable original document and retained telemetry evidence, when inspected in desktop, then complete claim, scope/status, revision/times, assumptions/limits, sources, attribution/capture time, confirmation, SQL, available identities, exact large integer/null and original outcome/limits/excerpt labels are selectable and scrollable.
- Given empty, filtered, delayed or failing reads, when rendered and retried, then local Loading, No knowledge, No matching knowledge and errors differ, filters persist, stale content is labeled Last loaded, and no other note's details appear.
- Given rapid search/selection changes and concurrent CLI refinement, when old workers settle or Refresh is used, then obsolete results cannot publish, current applicable selection shows one complete revision, and hidden/missing selection clears with explanation.
- Given dirty SQL, active query and previous result, when all viewer actions occur, then SQL, cancellation, result identity/labels remain intact and knowledge/history/telemetry identities do not change; unsupported schema remains unchanged after actionable error.
- Given reduced window size and Windows scaling, when navigating by keyboard and inspecting long content in the native app, then labeled search/scope/selection/recovery, visible focus and local scrolling remain usable without background focus changes.

## Implementation Notes

- Added `knowledge_inspect`: one read-only transaction returns bounded search summaries,
  library-wide emptiness, saved/robot seasons and an independently matched selected Note.
  CLI and desktop share the literal SQL membership predicate. No schema changes.
- Viewer uses a single current inspection job for coherent list/detail refresh, plus
  cancelled retired jobs which are joined only after exit. Superseded responses cannot
  publish. Inspection failures are local to the window and retry the same combined read.
- Details expose readable claim/source/outcome/confirmation labels plus a selectable,
  locally scrollable complete JSON record for exact values and every retained identity.
- Native CLI fixture: `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-viewer-20261115`.
  `oracle.json` contains eight created notes and literal expected scope membership;
  `commands.json` retains all real CLI creation/search/query responses.
  Launch `target/debug/hawk-scope.exe --library C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-viewer-20261115/library`.
  After inspecting the long robot-A claim, run
  `python scripts/verify_knowledge_viewer.py --binary target/debug/hawk-scope.exe --output C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-viewer-20261115 --refine`
  in another terminal, then Refresh. This prepared refinement has not yet been executed.


## Plan Change Log

## Review Triage Log

### 2026-11-15 — Quick review pass
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - [medium] [patch] Fresh uninitialized library reported missing_library — verified Catalog accepts absent catalog.sqlite while inspection connected unconditionally. Added fallible empty/reset probes under lifecycle protection; rendered no-initialization and affected service regressions passed.
  - [medium] [patch] Required acceptance verification remained pending — verified recorded CLI/SQL/native gates were outstanding when the reviewer ran. Completed the final-gate commands, native Windows inspection and post-inspection read-only audit below. This finding required verification work, not a product change or weakened acceptance.

## Design Notes

Full route: substantially more than 100 lines, cross-layer UI/state/verification. Medium business risk from incorrect scope or stale evidence. Clean master baseline and writable metadata verified; master is consistent with prerequisite plans' recorded user authorization. Story 5.3 is done; person-performed acceptance deferred to 5.6 remains separate. No applicable ticket-4 run documents found. Prior story's guidance preserves exact evidence and separates history-save outcomes; no provider mutation changes are needed here. Bigdata offers read-without-execution principles, no native UI to port.

## Verification

Focused implementation checks followed by affected broader checks after review:
- `cargo fmt --all -- --check`
- `cargo test --locked --lib knowledge -- --test-threads=2` (all new rendered viewer checks must match this filter, or run their exact names separately)
- `cargo test --locked --test cli knowledge -- --test-threads=2`
- `cargo test --locked --lib desktop::tests::sql_replacement_protects_edits_but_not_generated_or_exported_sql -- --exact`
- `cargo test --locked --lib desktop::tests::failed_and_cancelled_reruns_keep_previous_result_provenance -- --exact`
- `cargo test --locked --lib desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation -- --exact --test-threads=1`
- `cargo check --locked --tests --features desktop`
- `cargo build --locked --features desktop`, then agent-operated Windows native inspection with small CLI-created fixture: More entry in both views, explicit scope/filter persistence, long exact evidence, keyboard selection/retry, reduced size/scaling, concurrent CLI refinement and SQL preservation. Record actual observations, not widget-default assumptions.

Use one Cargo coordinator; do not rebuild an executable while native inspection uses it. Record command, features/environment, baseline plus content fingerprint including new files, executed test count/result and supporting log path. Reuse unchanged successful evidence. Missing required native inspection blocks completion; existing 3.7 and 5.6 person/release gates stay separate.



### Implementation verification evidence (2026-11-15)

Coordinator: implementation agent; Cargo invocations were serial, no native executable
was running during the build. Environment: Windows x64, PowerShell, rustc
`1.96.0 (ac68faa20 2026-05-25)`, cargo `1.96.0 (30a34c682 2026-05-25)`.
Baseline `6cf9ea6b929ec7cf259aab58c5a0d7e0c3c033f0` plus the working changes.
Build-input manifests include tracked and untracked Rust/build inputs (including the
new viewer module), normalized to LF before SHA-256. They are stored in
`target/knowledge-viewer-evidence/`. Initial and retry manifests reconstruct those
stages by removing the subsequently appended independent test and, for initial only,
restoring the invalid fixture's empty identities. Production code is identical in all
three test stages.

| Check | Tested source / features | Executed count and result | Supporting output |
|---|---|---|---|
| `cargo test --locked --lib knowledge -- --test-threads=2` | Initial manifest `36f8333735def4a1dc6315329a7027fea10a092f3f0cd9d8176756c1994e89b9`; default features include desktop | 8 executed: 7 passed, 1 failed during new rendered fixture validation (empty contributing identities); not a passing overall run | `target/knowledge-viewer-evidence/focused-tests.log`, `initial-focused-build-inputs.json` |
| `cargo test --locked --lib desktop::tests::rendered_knowledge_empty_filters_retry_revision_and_sql_preservation -- --exact --test-threads=1` | Retry manifest `5b8881deb00d9c6709c3c8f947e4ea8e80c344c7f9b42af17e439260f5876494`; default desktop | 1 executed, passed after adding retained contributing identities to fixture | `target/knowledge-viewer-evidence/rendered-retry.log`, `rendered-retry-build-inputs.json` |
| `cargo test --locked --lib rendered_knowledge_active_query -- --test-threads=1` | Final manifest `e1b08652e4e9a21be34d4d1aee150ebc99f51e7f7dddfa8d21c5d63e02acdb2f`; default desktop | 1 executed, passed; first read failure/retry, rapid changes, preserved active query/cancellation and prior result | `target/knowledge-viewer-evidence/active-query.log`, `final-build-inputs.json` |
| `cargo build --locked --features desktop` | Final manifest above | Passed; zero tests (build evidence only) | `target/knowledge-viewer-evidence/build.log` |
| `cargo fmt --all -- --check` | Final manifest above | Passed; zero tests (format evidence only) | `target/knowledge-viewer-evidence/fmt.log` |

The seven successful initial tests remain reusable: their source/fixtures and production
code did not change; only the failed rendered fixture was corrected and an independent
test appended. The exact failed check was rerun successfully. This is nine distinct
passing tests across the recorded runs, not a claim that the initial suite passed.

Final gate pending: `cargo test --locked --test cli knowledge -- --test-threads=2`, the
three exact SQL regression commands above (run strict combined cancellation alone),
and `cargo check --locked --tests --features desktop`. An earlier development check
passed before the final test additions and is not claimed as final check evidence.
Agent-operated native Windows inspection remains required; no keyboard, scaling,
reduced-size, rendered exact-evidence or native concurrent-refinement pass is claimed.
The existing person-performed 3.7/5.6 and other-platform release gates remain separate.

Fixture command: `python scripts/verify_knowledge_viewer.py --binary target/debug/hawk-scope.exe --output C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-viewer-20261115`.
Passed 21 real CLI calls with assertions for exact rows and five literal membership
sets. Harness SHA-256: `474f70b922eb892bf1c65b3d3a02cc9ed5b9a9092f64240c747b186a236f45f0`. Binary built from final manifest above;
output in `target/knowledge-viewer-evidence/fixture.log` and the fixture's
`commands.json` / `oracle.json`. This verifies CLI-created inputs, not native UI behavior.


### Review fix: fresh uninitialized library (2026-11-15)

Fixed the fresh-library read path in `knowledge_inspect`. Under the lifecycle lock,
fallible reset-marker and catalog existence probes now establish empty knowledge
without opening or initializing storage. Reset-in-progress and filesystem access
errors remain errors. Added a rendered fresh-library regression that checks both
`catalog.sqlite` and `data` stay absent before/after inspection and retry, and verifies
that a reset marker still produces a local error with retained Last loaded context.

Tested source: baseline `6cf9ea6b929ec7cf259aab58c5a0d7e0c3c033f0` plus working
changes, normalized-LF build-input manifest SHA-256
`506aae8c794dbeb3d975c57567f5de82e4cb1ddc293709d27f5682b307f7f97c` in
`target/knowledge-viewer-evidence/review-fresh-build-inputs.json` (includes untracked
inputs). Environment remains Windows x64/PowerShell, rustc/cargo 1.96.0 above;
default Cargo features include desktop.

| Exact command | Executed count/result | Supporting output |
|---|---|---|
| `cargo test --locked --lib rendered_knowledge -- --test-threads=2` | 3 passed, 0 failed; fresh empty, existing rendered retry/refinement, active query callers | `target/knowledge-viewer-evidence/review-fresh-rendered.log` |
| `cargo test --locked --lib core::knowledge::tests::knowledge_inspection_scope_bounds_revision_and_schema_are_read_only -- --exact --test-threads=1` | 1 passed, 0 failed; existing initialized scope/bounds/revision/unsupported-schema path | `target/knowledge-viewer-evidence/review-fresh-core.log` |
| `cargo fmt --all -- --check` | Passed; zero tests (format only) | `target/knowledge-viewer-evidence/review-fresh-fmt.log` |

Only affected service and rendered caller checks were rerun; unchanged CLI writes,
search predicate, worker scheduling, and SQL regressions retain their prior evidence.
No broader suite was run for this isolated missing-catalog branch. Existing final
verification gates remain with the parent coordinator; the native executable must
be rebuilt before treating native inspection as evidence of this fix. Cargo is idle.


### Final parent verification — 2026-11-15

All final build inputs were checked against `review-fresh-build-inputs.json` after
native inspection and matched. Tested source remains baseline
`6cf9ea6b929ec7cf259aab58c5a0d7e0c3c033f0` plus manifest fingerprint
`506aae8c794dbeb3d975c57567f5de82e4cb1ddc293709d27f5682b307f7f97c`.
Windows x64, default desktop features, Rust/Cargo 1.96.0. Parent coordinated all
Cargo commands serially, with strict cancellation alone; native app launched only
after the final build and was closed before finalization.

| Exact command | Executed/result | Log under `target/knowledge-viewer-evidence/` |
|---|---|---|
| `cargo test --locked --test cli knowledge -- --test-threads=2` | 1 passed, 14.18 s | `final-cli.log` |
| `cargo test --locked --lib desktop::tests::sql_replacement_protects_edits_but_not_generated_or_exported_sql -- --exact` | 1 passed | `final-sql-edits.log` |
| `cargo test --locked --lib desktop::tests::failed_and_cancelled_reruns_keep_previous_result_provenance -- --exact` | 1 passed | `final-sql-results.log` |
| `cargo test --locked --lib desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation -- --exact --test-threads=1` | 1 passed, 50.28 s; unchanged cancellation thresholds | `final-sql-cancel.log` |
| `cargo check --locked --tests --features desktop` | Passed | `final-check.log` |
| `cargo build --locked --features desktop` | Passed | `final-build.log` |

Reused the six unchanged core knowledge/obsolete-worker tests from the initial
seven passing checks, and the final four affected review-fix checks; together with
four parent regressions this is 14 distinct passing tests. The failed initial fixture
run is retained above, not promoted to a passing suite. Formatting evidence remains
valid; only plan text changed after the tested source manifest. No broader unrelated
suite was rerun because the isolated empty-library patch did not change writes,
query execution, dependencies or persistence schema.

Native inspection used `target/debug/hawk-scope.exe --library
C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-viewer-20261115/library`, operated
through the computer-use plugin. Actual captured window observations established:
- More > Knowledge works in Catalog and SQL, starts with All knowledge, remains
  nonmodal, and retains robot scope and search after close/reopen.
- Search displayed local Loading and Last loaded context; completion preserved
  search focus. Tab showed visible focus on Search, Refresh, applicability, error
  details and Retry. Enter opened the scope popup and activated focused Retry.
- The popup showed all three fixture robots plus seasons 2025, 2026 and the saved
  2042 season without a robot. Robot A scope plus robot_a search showed that note.
- Long revision-1 claim was selectable by drag and scrollable to END OF CLAIM.
  Source/excerpt, attribution/capture, missing report reference, outcome, limits and
  executed SQL were readable. Local exact-record scrolling displayed the literal
  `9007199254740993` string and JSON `null`; Ctrl+End navigated the read-only record.
- While the viewer remained open, the prepared real CLI `--refine` command committed
  revision 2. Before Refresh the viewer still showed revision 1. Refresh displayed
  revision 2 with its complete new claim/limits and retained scope/search/selection.
- An injected reset marker in this disposable fixture caused a real read failure.
  Error, Retry and Last loaded context were visible; retained revision 2 was not
  represented as a successful fresh read. After removing the marker, keyboard Retry
  restored the same note and filters. No fixture marker remains.
- Resized Knowledge from approximately 700x600 to 426x346 logical display pixels;
  search, scope and Refresh stayed accessible. Two native egui zoom-in steps enlarged
  text/controls; source/SQL content wrapped and local scrolling remained usable.
  This was Windows native scale/zoom inspection on the current display, not a claim
  that OS-wide DPI settings or other monitors were changed/tested.
- A nonmatching search cleared selected details with an explanation and No matching
  knowledge. Closing, switching to SQL, editing a disposable draft, and reopening
  Knowledge preserved the filters, unsaved SQL and Not run state.

Native screenshots/inputs are in the session's computer-use transcript. Fixture
`commands.json`, `oracle.json`, `refine-commands.json`, `refined.json` and
`native-read-only-audit.json` retain independent inputs and CLI outputs. Post-close
10-read audit passed: exactly one original fixture execution, eight notes, seven
byte-equivalent structured original records and the intended robot-A revision 2.
No viewer-created history or unintended knowledge mutation occurred. The first audit
attempt used a positional get ID and was rejected before reading; corrected --id
invocations passed. This audit mistake did not change product code or expectations.

Matrix audit: Scope/search is covered by the core inspection test and real CLI
membership oracle; Selection/evidence by the rendered revision equality plus native
exact-value/long-content inspection; Async changes by obsolete-worker and rapid
selection tests; Refresh by rendered revision checks and native concurrent CLI
refinement; Retry by three rendered tests and native keyboard recovery; Integration
by core schema immutability, rendered active-query test, three SQL regressions,
native SQL draft preservation and the post-inspection read-only audit. Every row has
executed passing evidence. Fresh-library empty success is covered without storage
initialization. Existing 3.7/5.6 person-performed and other-platform release gates
remain separate and are not claimed passed here.

## Auto Run Result

Status: built. More > Knowledge now offers scoped, read-only desktop inspection
with complete retained evidence, coherent refresh, filter-preserving recovery and
obsolete-response suppression. The fresh-library review defect is fixed.

Files changed:
- `src/core/knowledge.rs` — shared literal predicate and transactional inspection facts/selection; focused scope/bounds/schema tests.
- `src/desktop/knowledge_ui.rs` — standard nonmodal viewer, workers, state/recovery and complete evidence.
- `src/desktop.rs` — More entry and independent worker/window lifecycle integration.
- `src/desktop/catalog.rs` — invalidate viewer state on library reset.
- `src/desktop/tests.rs` — rendered empty/error/retry/refinement/active-query/fresh-library tests.
- `scripts/verify_knowledge_viewer.py` — real CLI fixture, literal membership oracle and concurrent refinement.
- `docs/knowledge-handoff.md` — desktop use, scope, bounds, evidence and verification instructions.
- This plan — implementation, review and executed evidence ledger.

Review: two medium findings resolved (one local product patch, one pending
verification completion); no deferred or rejected findings. No high/low patches.
Follow-up review recommended: false. Although two medium entries were resolved,
no specific unverified risk remains from these corrections after affected tests,
native inspection and final gates. No new public surface was required by review.

Residual limits: inspection returns the first 100 matching notes with an explicit
narrow-search message; it is not pagination or revision history. Native evidence
covers the exercised Windows display and UI zoom sizes, not a screen-reader,
multi-monitor or cross-platform certification. Human release acceptance stays in
5.6 alongside the pre-existing 3.7 gate. Local reviewed commit only; no push.

### Epic 5 acceptance reconciliation (2026-11-16)

Status: **done — passed**. The user accepted all remaining checks in story 5.6 and explicitly requested reconciliation of Epic 5 tracking. See [final acceptance](story-verify-the-first-release-handoff-acceptance.json) and [handoff evidence](story-verify-the-first-release-handoff-plan.md). This closes this story's carried acceptance obligations and supersedes earlier pending/built/blocked statements in this chronological record. Existing implementation, review and test evidence is retained; no new test run or environment details are claimed.
