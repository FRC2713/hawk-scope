---
title: 'Readable SQL refactor sweep'
type: chore
ticket: 11
created: '2026-11-17'
status: built
baseline_revision: 'f7267731386c1a5978557b045790e165693d92fd'
route: oneshot
route_source: auto
risk: medium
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

**Problem:** Story 3.11 must account for recorded readable SQL cleanup from 3.8, 3.9, 3.13-3.16 and 3.10 before delivery.

**Approach:** Audit predecessor reviews against current code and record each disposition. All ten recorded medium findings are already resolved; no production or test changes are needed. Preserve SQL, row oracles, current-format storage, interpretation and reader safety. Reuse verified unchanged test evidence; full regression and installed acceptance remain epic-end work. Do not restore removed compatibility or hide missing functionality in cleanup.

</intent-contract>

## Cleanup accounting

| Story | Finding and disposition |
|---|---|
| 3.8 | Resolved discovery cancellation/deadline handling: `src/core/names.rs::readable_names` retains InterruptGuard, intermediate and final control checks. Late registry-validation latency fix retains map/set validation and corruption coverage. Historical schema assertions are superseded by current-only format support. |
| 3.9 | Resolved unrelated-session examples: `names.rs` derives each analytical binding's session keys from its actual field/source associations. |
| 3.13 | Resolved unowned case-variant view overwrite: `src/core/publication.rs` folds catalog identifiers before replacement; collision rollback regression remains. |
| 3.14 | Both resolved: `src/core/mappings.rs` reconciles uncertain commits against complete intended state/publication; `publication.rs` fingerprints all seven discovery definitions, including empty libraries. |
| 3.15 | No review findings. Retention and reset refusal remain intentional. Competing-writer fixture accepts only documented busy outcomes and verifies complete publication/retry. |
| 3.16 | All three resolved: late restore failure fires at reconstruction callback 2 with residue/retry assertions; `src/core/recovery.rs` tests fresh-validation and actual failed-COMMIT refusal/retry; predecessor ran an actual old writer. Old-format support was subsequently deliberately removed, so historical compatibility acceptance is superseded. |
| 3.10 | Both resolved: `Discovery::comparison_for_field` preserves the selected third session through the shared comparison formatter; `skills/hawk-scope/scripts/read_native.py` recursively encodes nonfinite values and serializes strict JSON. Rendered and packaged regressions remain. |

All seven plans have empty deferred lists. Investigation carried forward their Code Map, Design Notes, Implementation Notes, Plan Change Log and Tasks & Acceptance. No matching ticket-11 run document exists. Clean main branch and writable index were verified; main is neutral rather than an epic mismatch.

Additional dispositions: 3.9's wide-query timeout was addressed by 3.14 materialized event/carry planning with unchanged deadlines and recorded 24-field/four-robot checks. Lifecycle deferrals from 3.13/3.14 were delivered by 3.15/3.16. The built `plan-remove-legacy-compatibility.md` deliberately supersedes old upgrades, archives, memory wrappers and discovery fields; current repair/restore protections remain. Native retained-file growth and schema-colliding attachment alias limits remain documented constraints. Installed human/both-model acceptance, release-platform checks and full regression remain delivery work, not new cleanup deferrals.

## Implementation Notes

Oneshot: zero production/test lines require modification. Medium risk follows the ticket floor. Independent read-only investigation confirmed every recorded repair. Acceptance: given predecessor findings, the sweep accounts for every item; given unchanged executable inputs and oracles, verified prior results remain applicable. If review requires code changes, rerun only affected behavior/callers and update evidence. No omitted functionality was discovered.

Implementation completed: this plan is the sole changed file. Cleanup dispositions and hash-verified evidence are recorded; no code, tests or SQL oracles changed.

## Plan Change Log

## Review Triage Log

### 2026-11-17 - Quick review pass
- verdicts: 0 findings - high 0, medium 0, low 0, false 0, maybe-false 0.
- Findings: none. Independent context-free reviewer inspected the plan and diff; no unmet acceptance criteria, rule violations or bugs reported.

## Verification

No new test run is necessary for this documentation-only sweep. Parent read supporting output for the four final story-3.10 review checks below: each executed one test and passed (four distinct tests, zero failures). Evidence directory: `_bmad-output/verification/story-3.10/`.

| Exact command | Count/result | Supporting output |
|---|---|---|
| `cargo test --locked --lib readable_consumer_rendered_comparison_keeps_third_selected_session -- --test-threads=1 --nocapture` | 1 passed | `review-comparison.log` |
| `cargo test --locked --lib readable_consumer_rendered_drafts_copy_and_oracle -- --test-threads=1 --nocapture` | 1 passed | `review-two-session.log` |
| `cargo test --locked --lib session_fields_keep_exact_source_bindings_and_sql_is_explicit -- --test-threads=1 --nocapture` | 1 passed | `review-exact-source.log` |
| `python -m unittest tests.test_readable_consumers.ReadableConsumers.test_readable_consumer_native_nonfinite_scalar_nested_and_packaged_execution -v` | 1 passed | `review-native-nonfinite.log` |

Tested state: original baseline `34f9933d9ecd983629affebc98b7b138ccaa6c73` plus `source-review-fixes.json`, aggregate SHA-256 `9a24a9c5bfbb3b181ae4c9136fcef336a9f5c8a51cbd4262d3c21600a0dec540`, now committed as sweep baseline `f7267731386c1a5978557b045790e165693d92fd`. Fresh audit recomputed every manifest SHA-256: 113 inputs and four runtime files match, as does the fixture CLI binary. Python/OS/rustc identities match exactly (Windows 10.0.26200, Python 3.14.2, rustc 1.96.0). Commands/counts also appear in `commands.json`. This sweep changes only this plan; no test SQL, expected row, feature, dependency or environment changed. Historical evidence from superseded formats is not counted as current passing coverage.

Final gate: inspect the complete plan diff, confirm production/test tree remains unchanged, and run `git diff HEAD --check`. No full regression, new runtime acceptance, or performance claim.

## Auto Run Result

Status: built. Accounted for all ten prior review findings and associated late fixes; all are resolved or explicitly superseded by approved current-format simplification. No outstanding cleanup or omitted feature required implementation.

Changed file: this plan only, recording cleanup dispositions, evidence reuse and review. No production code, tests, ticket entries or predecessor plans changed.

Review: Quick, zero findings. Patches high 0 / medium 0 / low 0; no rejected or deferred findings. Follow-up review recommended: false; no specific unresolved review risk.

Verification: inspected complete staged baseline diff and original output for four passing focused tests. Recomputed 113 source-input hashes, four runtime hashes and fixture CLI hash; all match. Environment identity matches. Reused those results with unchanged SQL/row oracles; no test rerun was necessary. Final whitespace and changed-file gates passed. No I/O matrix applies to this record-only change.

Residual limits: no new runtime, performance, human/both-model installed or release-platform acceptance is claimed. Full regression remains deferred to epic completion as requested. Commit locally without push.
