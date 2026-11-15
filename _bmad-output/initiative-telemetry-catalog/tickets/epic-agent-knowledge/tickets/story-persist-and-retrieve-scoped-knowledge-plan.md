---
title: 'Persist and retrieve scoped knowledge'
type: 'feature'
ticket: 2
created: '2026-11-15'
status: draft
baseline_revision: '9932a58d34679722f7face000642e8735407f5c1'
route: 'full'
route_source: 'auto'
risk: 'high'
review: ''
review_source: ''
lenses_ran: []
review_loop_iteration: 0
followup_review_recommended: false
context: []
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** Neither agent can persist and later recall reusable sourced knowledge through the shared CLI.

**Approach:** Implement the approved criteria in `story-persist-and-retrieve-scoped-knowledge.md`: shared catalog records and CLI operations plus both-agent workflows, explicit robot/season/global applicability, retained independent evidence, user-attested confirmation, revision/retry safety and upgrade/backup compatibility. Refresh this draft into an actionable implementation plan before coding.

## Boundaries & Constraints

**Always:** Use the existing DuckLake catalog and shared core. Preserve committed state and recoverable edits on conflict/failure. Retain source context independently of movable report paths. Verify later recall in both agents and restore into a separate library. Preserve pending 3.7 human acceptance.

**Never:** Substitute saved SQL templates for knowledge, introduce a report registry, infer universal applicability from an unspecified scope, or treat agent inference automatically as user confirmation.

</intent-contract>

## Code Map

- `src/core/storage.rs` — robot identities require a season; schema validation currently accepts schema 5. No knowledge table exists.
- `src/core/mappings.rs` — reuse lifecycle/writer locks, transaction, expected revision, modification counter and commit-before-success. Existing stale edits return `stale_revision`.
- `src/core/backup.rs` — explicit application-table backup and staged restore with version, schema, hash and identity verification; knowledge must enter these checks from first persistence.
- `src/core/import.rs` — durable identity and uncertain-commit reconciliation precedent.
- `src/cli.rs` — no knowledge command exists.
- `skills/hawk-scope/SKILL.md` and `scripts/run_query.py` — current discovery/query/report guidance and read-only helper do not define knowledge semantics.
- Prerequisite story 5.7 plan — reports preserve retained typed SQL/results/context as ordinary files; no catalog schema changes. Its tests and acceptance do not prove knowledge recall or restore.

## Tasks & Acceptance

The approved story's nine criteria are authoritative. The intent gaps below were resolved in refinement; implementation tasks still need to be developed by the builder. Initial acceptance summary:

- Given a sourced note, when a later conversation in either supported agent recalls knowledge, then applicable knowledge is returned and knowledge for a different robot/season is excluded.
- Given two edits from one revision, when the stale edit is submitted after the first commits, then it is rejected without losing the submitted input or the committed record.
- Given a saved record and a backup, when restored independently with the report moved or unavailable, then the same record and its source context remain available.

## Implementation Notes

No application changes. Initial working tree was clean; Git metadata refresh passed. Current branch is master, consistent with the prerequisite plan's recorded authorization.

## Plan Change Log

- 2026-11-15 — User approved story 5.2 refinement. The story now defines the previously missing semantics. Clear the blocked status to draft so the next build resumes planning, not implementation. Retain the earlier blocked-run evidence below as history; it does not represent the current ticket state.

## Review Triage Log

## Design Notes

Full route: shared persistence, schema/backup compatibility, CLI, skill workflows and verification exceed 100 changed lines and span more than five files. High risk inherited from the ticket. Revision mechanics have established precedents and are not themselves an intent blocker.

## Initial Intent Gaps — Resolved 2026-11-15

The following questions record the first build's blocker. All are now settled by the approved story criteria 1–8.

1. Applicability: are records restricted to a specific robot, or can they apply to a season or globally? What does absent scope mean? Robot-only, season-wide and universal matching produce different recall results; AD-7's “such as season and robot” does not select a policy.
2. Independent source evidence: what minimum evidence must be saved with a note—source identities and explanatory text, captured SQL/results/context, or both? Report independence is required, but the minimum observable recall/restore content is unspecified.
3. Confirmation: what permits a confirmed record, and does refining its claim or scope invalidate confirmation? Existing guidance only prohibits automatically equating agent inference with user confirmation.

Evidence: `tickets.py find 5.2` reports `refine: true`, `refined: false` and explicitly asks to settle representation, source/applicability matching and revision/conflict API before first persistence. The epic repeats this before-build open question. Architecture AD-7/AD-9 define invariants and placement but not these semantics. Read-only code investigation found no existing knowledge implementation supplying them. Bigdata guidance is an implementation reference, not authority to select Hawk Scope behavior.

## Verification

Planning only: resolved ticket and prerequisite, read epic and required reference, checked applicable research metadata, inspected current persistence/CLI/skill contracts, and confirmed clean version-control state. No implementation tests were run because application code was not changed.

## Auto Run Result

Historical first-run result; superseded by the approved refinement and draft status. No implementation has run.

Status: blocked.

Blocking condition: intent gap. Resolve the three questions in Unresolved Intent before redispatching implementation. No application code changed, no tests claimed, no commit or push performed. Only this plan was added; `tickets.py mark` recorded the blocked status and reason. The autonomous workflow requires an explicit halt rather than selecting between observably different unspecified behaviors.
