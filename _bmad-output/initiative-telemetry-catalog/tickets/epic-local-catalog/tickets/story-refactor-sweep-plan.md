---
title: 'Catalog refactor sweep'
type: 'chore'
ticket: 10
created: '2026-11-12'
status: 'built'
baseline_revision: '1a64e4c4b082566cd3e6489d1f2f5a718b219148'
route: 'oneshot'
route_source: 'auto'
risk: 'medium'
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

**Problem:** Story 2.10 requires accounting for cleanup identified in prior catalog implementation plans and deferred reviews, then verifying the catalog lane.

**Approach:** Fix the cleanup list at the start from prerequisite plans and current-code evidence. The list is empty: all accepted corrections are already implemented and all eight prerequisite plans have empty deferred lists. Record the audit and execute existing catalog, import, query, lifecycle and desktop regression checks. Do not invent refactors, absorb missing features, or reopen expressly rejected changes.

</intent-contract>

## Implementation Notes

Oneshot route: zero expected source/test lines changed; this is a bounded audit and verification result. Risk retains the ticket's medium classification. Master contains preceding epic work; working tree and metadata refresh were clean before this plan.

Cleanup list fixed at start: **empty**. Deep investigation read all eight prerequisite plans (tickets 1, 2, 3, 5, 6, 7, 8, 9). Each has `deferred: []`, and accepted review repairs are recorded complete. No deferred-work ledger or matching ticket-10 run/research document was found in the inspected initiative, epic and loop artifacts.

Current-code audit confirms candidate cleanup already completed: ownership SQL is prepared outside iteration and native-path objects reject unknown fields in `src/core/import/review.rs`; only successful traversal freezes membership and review reuses `recover_run_assignment`. Hoot schema inference is shared with prepared field/writer paths in `src/core/import.rs` and `src/core/import/regenerate.rs`. Regeneration retains interruption coverage. `src/core/backup.rs` supports the optional legacy practice table with regression coverage. Desktop worker polling already uses the adjusted 15-second test deadline.

Continuity: preserve GUI-independent core/CLI, exact typed observations and retained originals (2.1); robot-scoped duplicate decisions and uncertain-commit reconciliation (2.2); Hoot provenance/run boundaries and retry anchors (2.3); frozen batch membership, explicit choices, nonblocking jobs and uncertainty acknowledgment (2.5); practice metadata, optional legacy reads and managed storage visibility (2.6); shared regeneration decoding, stable identities and stale-state checks (2.7); staged generic backup/restore and validated relocation (2.8); exclusive lifecycle-before-writer maintenance and conservative reclamation (2.9). All corresponding accepted review repairs are complete.

Excluded from cleanup: rejected manifest expansion/content caching/run-anchor caching; streaming decoder redesign; larger native/replay fixture and release-platform acceptance; simultaneous partial-run retry verification follow-up; the unrelated external temporary backup probe; new scheduling, migration or deletion features. These are recorded scope boundaries or verification limits, not accepted refactor commitments.

## Plan Change Log

Verification before review: formatting and whitespace checks passed; core/CLI suite passed 85 tests with two existing private-fixture ignores; desktop-enabled library suite passed 52 tests. Tests ran sequentially with RUST_TEST_THREADS=1. The sole changed file is this audit/result plan; no source or test implementation was changed. No I/O matrix applies to this documentation-only audit.

## Review Triage Log

### 2026-11-12 — Review pass 1
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- findings: none. Independent quick review inspected the documentation diff, prerequisite deferred lists and implementation evidence and found the audit consistent with scope.

## Verification

Run sequentially, setting `RUST_TEST_THREADS=1` for tests:
- `cargo fmt --all -- --check` -- clean formatting.
- `cargo test --locked --no-default-features` -- existing catalog/import/query/concurrency/regeneration/backup/maintenance and CLI checks pass; two existing private-fixture ignores remain.
- `cargo test --locked --features desktop --lib` -- existing desktop regressions pass.
- `git diff --check` -- clean whitespace.

Completion requires all commands passing and every item on the fixed empty cleanup list accounted for by the audit above. No new tests or expensive historical fixture sweeps are needed for this documentation-only change.

## Auto Run Result

Status: built. Audited all eight prerequisite plans and verified identified cleanup candidates against current code. The fixed cleanup list is empty: accepted prior corrections are already implemented, with no recorded deferred cleanup remaining. No production or test code changes were necessary.

Files changed: `story-refactor-sweep-plan.md` records scope, prerequisite continuity, candidate disposition, review and executed verification evidence. Ticket entries and prior plans were not edited.

Review: independent quick lens, zero findings. Patches by verdict: high 0, medium 0, low 0. Deferred 0; rejected 0. Follow-up review recommended: false; no unverified repair risk.

Verification:
- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --no-default-features`, RUST_TEST_THREADS=1: 85 passed, two existing private-fixture tests ignored.
- `cargo test --locked --features desktop --lib`, RUST_TEST_THREADS=1: 52 passed.
- `git diff --check` and staged whitespace check: passed.
- Full staged implementation diff inspected; all items on the empty cleanup list accounted for by the audit. No matrix applies.

Residual limits: existing private fixture and Linux/macOS release evidence were not rerun. Recorded architectural limitations and rejected enhancements remain outside this cleanup-only ticket. This run does not claim new feature or release acceptance. Local commit only; no push.
