---
title: 'Persist and retrieve scoped knowledge'
type: 'feature'
ticket: 2
created: '2026-11-15'
status: done
baseline_revision: '9932a58d34679722f7face000642e8735407f5c1'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: true
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-persist-and-retrieve-scoped-knowledge.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md', 'C:/Users/wtoth/Src/hawk-scope/docs/interpretation-handoff.md']
warnings: [oversized]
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

- `src/core/storage.rs` — schema 5 initialization/validation; add atomic 5-to-6 upgrade while preserving read-only opening and newer-version rejection.
- `src/core/knowledge.rs` (new), `src/core/mod.rs` — typed knowledge operations with current records and stable operation ledger in existing DuckLake catalog.
- `src/core/mappings.rs` — reuse lifecycle then writer locks, transaction, expected revision, bound parameters and modification sequence.
- `src/core/import.rs` — commit-acknowledgement reconciliation via independent identity lookup; distinguish failure and uncertainty.
- `src/core/backup.rs` — dynamic export; schema gates, required columns and telemetry validation hard-code 5. Validate legacy archive before upgrading private staging and publishing.
- `src/cli.rs` — API-v1 nested commands; explicit library, bounded JSON requests, explicit applicability, inspection and operation reconciliation.
- `skills/hawk-scope/scripts/run_knowledge.py` (new) — persist complete input before dispatch and retain response/uncertainty. Query helper persists afterward and cannot be reused unchanged.
- `skills/hawk-scope/SKILL.md`, `skills/hawk-scope/knowledge-contract.md` (new) — proactive scoped recall/save/refinement and narrow mutation authority.
- `scripts/verify_agent_skills.py`, `tests/test_agent_skills.py` — tiny fixture/evidence patterns; packaging copies entire skill but tests enumerate resources.
- Real agent launch evidence: `C:/Users/wtoth/AppData/Local/Temp/hawk-reports-evidence-v2/reviewer/{codex,claude}-launch.json`. Both CLIs available under `C:/Program Files/nodejs`; use fresh installed skills outside checkout without injected text.
- Prerequisite 5.7 is built: ordinary reports retain typed evidence without schema changes. Existing 5.1/3.7 human acceptance remains pending. No applicable ticket-2 research runs found.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/knowledge.rs`, `src/core/mod.rs`, `src/core/storage.rs` — validated sourced notes, scope, confirmation, bounded search/inspection, revision/retry ledger, atomic schema preparation and commit reconciliation; focused fault/concurrency tests.
- [x] `src/core/backup.rs` — knowledge/operation round-trip, verified legacy archive migration and corrupt/newer rejection tests.
- [x] `src/cli.rs`, `tests/cli.rs` — knowledge create/update/search/get/operation commands, explicit library/scope, conflict revision and retained full input, distinguish empty/missing/error.
- [x] `skills/hawk-scope/SKILL.md`, `skills/hawk-scope/knowledge-contract.md`, `skills/hawk-scope/scripts/run_knowledge.py`, `tests/test_agent_skills.py` — durable prewrite retention and conservative inferred/confirmed workflows; preserve other mutation prohibitions.
- [x] `scripts/verify_knowledge.py` (new), `docs/knowledge-handoff.md` (new) — small independent oracle and actual installed fresh save/recall/refine/stale-edit conversations for both agents; retain loading evidence, prompts, commands, responses and package versions.

**Acceptance Criteria:**
All nine detailed criteria in the context story are binding.
- Given selected library and sourced input, when CLI saves, then one durable revision holds title/claim/limits/scope/status/evidence/times; missing claim/scope/source leaves no partial record.
- Given two robots in one season and another season plus globals, when CLI recalls by robot or season, then independently expected membership matches; omission/conflict fails and all-record maintenance is explicit.
- Given unavailable original sources/reports, when inspecting, then attributed captured evidence, ordered exact typed telemetry results, SQL, contributing identities and original outcome/limits survive without executing SQL.
- Given confirmed notes, when claim/scope/evidence/limits change, then confirmation expires unless renewed explicitly for resulting claim/scope; title-only edits may preserve it and unsupported confirmed requests fail.
- Given bounded search and contradictory claims, when searching/inspecting, then scope/status/revision and more-results disclosure are returned, contradictions stay separate and empty/missing/failure differ.
- Given concurrent edits and stable operation IDs, when stale edits or retries occur, then committed state survives, complete submitted input/current revision is inspectable, identical retries return original results and changed-input reuse fails.
- Given overlapping desktop/CLI access and injected interruption/acknowledgement faults, when writing, then readers see complete states and operation reconciliation resolves uncertainty; retained requests precede dispatch and saved is reported only after confirmation.
- Given supported old libraries/backups, when upgrading/restoring separately, then prior identities and knowledge/confirmation/evidence/retry identities survive; interrupted upgrade rolls back and corrupt/newer input causes no publication/mutation.
- Given installed skills outside checkout, when each agent performs normal analysis followed by fresh related conversation, then it proactively saves/recalls applicable sourced knowledge and refines/recovers stale edits against the independent oracle, with actual loading evidence.

## Implementation Notes

At initial planning, no application changes existed. Initial working tree was clean; Git metadata refresh passed. Current branch is master, consistent with the prerequisite plan's recorded authorization.

- 2026-11-15 — Implemented schema 6 knowledge records and operation ledger, explicit scoped CLI, durable mutation helper, backup-4 compatibility, installed-agent verifier and handoff. Regeneration also required accepting schema 6. Sources and operation responses remain catalog data; external report paths are references only. Request limits are documented in `docs/knowledge-handoff.md`.
- Both real installed agents completed four fresh phases against isolated libraries. Evidence and manifests are retained at `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-evidence-v2`. Claude's recall prose overstates the absence of additional telemetry; retain this caveat for acceptance review. Existing 3.7 human/platform gates are unchanged.

## Plan Change Log

- 2026-11-15 — User approved story 5.2 refinement. The story now defines the previously missing semantics. Clear the blocked status to draft so the next build resumes planning, not implementation. Retain the earlier blocked-run evidence below as history; it does not represent the current ticket state.

## Review Triage Log

### 2026-11-15 — Review pass
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Decimal-list evidence was incorrectly validated as a scalar — verified `query::logical_name` emits DECIMAL lists and rows retain arrays, whereas the prior prefix check required a string. Recursive element validation now preserves supported nested lists/nulls and rejects numeric exact scalars; actual-query regression passed.
  - `[medium]` `[patch]` Successful operation outcomes could reference nonexistent or inconsistent knowledge — verified backup validation checked only the operation envelope and replay returned its record unchecked. Shared record validation now compares identity/revision/submitted content/current record, rejects corruption during validation and replay, and preserves original older outcomes; regression passed.

Both are local corrections to existing validation with no new public surface. No findings rejected or deferred. Parent also corrected three invalid-encoding range dashes in documentation.

## Design Notes

Full route: shared persistence, schema/backup compatibility, CLI, skill workflows and verification exceed 100 changed lines and span more than five files. High risk inherited from the ticket. Revision mechanics have established precedents and are not themselves an intent blocker.

## Initial Intent Gaps — Resolved 2026-11-15

The following questions record the first build's blocker. All are now settled by the approved story criteria 1–8.

1. Applicability: are records restricted to a specific robot, or can they apply to a season or globally? What does absent scope mean? Robot-only, season-wide and universal matching produce different recall results; AD-7's “such as season and robot” does not select a policy.
2. Independent source evidence: what minimum evidence must be saved with a note—source identities and explanatory text, captured SQL/results/context, or both? Report independence is required, but the minimum observable recall/restore content is unspecified.
3. Confirmation: what permits a confirmed record, and does refining its claim or scope invalidate confirmation? Existing guidance only prohibits automatically equating agent inference with user confirmation.

Evidence: `tickets.py find 5.2` reports `refine: true`, `refined: false` and explicitly asks to settle representation, source/applicability matching and revision/conflict API before first persistence. The epic repeats this before-build open question. Architecture AD-7/AD-9 define invariants and placement but not these semantics. Read-only code investigation found no existing knowledge implementation supplying them. Bigdata guidance is an implementation reference, not authority to select Hawk Scope behavior.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --locked knowledge` — focused validation, scope, confirmation, retry, concurrency and fault tests.
- `cargo test --locked backup` — new round-trip/legacy/corrupt compatibility tests and regressions.
- `cargo test --locked --test cli` — new CLI and existing query/cancellation contracts.
- `python -m unittest discover -s tests -p test_agent_skills.py` — skill/helper/package contracts.
- `python scripts/verify_knowledge.py --help`, then its documented bounded fixture/package and actual installed-agent commands; retain real fresh conversations for both agents, no mocks or injected skill text.
- Identify and run targeted existing desktop query/previous-result regression tests; record exact commands/results here.

Parent verification: formatting passed; `cargo test --locked knowledge` passed 3 core + 1 CLI tests; `cargo test --locked backup` passed 6 unit and mapping backup regression; full CLI suite 20 passed; Python suite 8 passed; verifier help and structural audit passed. Both `desktop::tests::failed_and_cancelled_reruns_keep_previous_result_provenance` and `desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation` passed with exact lib filters. Repeated packaged oracle passed at `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-parent-oracle`. Implementer separately ran all 5 backup integration tests successfully. No intent matrix was present.

## Auto Run Result

Implemented scoped sourced knowledge through shared catalog/CLI and installed agent workflows. Schema 6 supports atomic upgrade from 5 and archive-4 compatibility. Writes retain stable operation results and stale input; exact retained evidence and explicit user confirmation survive restore.

Files changed:
- `src/core/knowledge.rs` — typed records, applicability, evidence/confirmation, revision/retry validation, migration and focused tests.
- `src/core/storage.rs` — schema 6 initialization and 5/6 compatibility.
- `src/core/mod.rs` — knowledge module and deserializable retained errors.
- `src/core/backup.rs` — knowledge validation and staged legacy restore upgrade.
- `src/core/import/regenerate.rs` — schema 6 regeneration compatibility.
- `src/cli.rs` — explicit-library knowledge commands.
- `skills/hawk-scope/SKILL.md` — proactive recall/save and restricted mutation authority.
- `skills/hawk-scope/knowledge-contract.md` — evidence, applicability, confirmation and recovery guidance.
- `skills/hawk-scope/scripts/run_knowledge.py` — durable request retention and response reconciliation support.
- `scripts/verify_knowledge.py` — independent small oracle and real installed-agent conversations/audit.
- `scripts/package_application.py` — package knowledge handoff.
- `tests/cli.rs`, `tests/backup.rs`, `tests/test_agent_skills.py` — CLI, recovery and helper/package regressions.
- `README.md`, `docs/interpretation-handoff.md`, `docs/knowledge-handoff.md` — compatibility, commands and acceptance evidence.
- This plan — execution and review record. Earlier ticket refinement commits after the preserved baseline remain unchanged.

Quick review: 2 medium findings, both patched; 0 high, 0 low, 0 deferred, 0 rejected. Decimal-list handling and successful operation-ledger integrity now have focused regressions. Follow-up review recommended because two medium validation defects were patched: broader historical-operation corruption combinations and nested typed-value shapes beyond the bounded fixtures have not had a second independent inspection.

Verification: five patched knowledge unit tests and knowledge CLI contract passed; six backup unit tests and mapping restore/regeneration regression passed; formatting and eight Python tests passed; both exact-filter desktop previous-result/snapshot/cancellation regressions passed. The eight actual installed Codex/Claude phases and structural audit passed on v2. The unchanged skill/helper evidence remains at `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-evidence-v2`; the subsequent core patches passed the v3 package oracle at `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-patched-oracle`. Full post-patch CLI suite: all 20 passed. All five backup integration tests also passed during implementation.

Residual limits: Claude correctly recalled the scoped confirmed definition but overstated the absence of other retained telemetry and read an external prior-query file for its detailed table. This is retained as an answer-quality caveat, not an exhaustive knowledge claim. Existing person-performed 3.7 acceptance and Linux/macOS release checks remain pending. v3 installed-agent conversations were not repeated; targeted core regressions and the packaged oracle cover the subsequent validator fixes. No push is performed.

Final status: built. Local reviewed commit; no push.

### Epic 5 acceptance reconciliation (2026-11-16)

Status: **done — passed**. The user accepted all remaining checks in story 5.6 and explicitly requested reconciliation of Epic 5 tracking. See [final acceptance](story-verify-the-first-release-handoff-acceptance.json) and [handoff evidence](story-verify-the-first-release-handoff-plan.md). This closes this story's carried acceptance obligations and supersedes earlier pending/built/blocked statements in this chronological record. Existing implementation, review and test evidence is retained; no new test run or environment details are claimed.
