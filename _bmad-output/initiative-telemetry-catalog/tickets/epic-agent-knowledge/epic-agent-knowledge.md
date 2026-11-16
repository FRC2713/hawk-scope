---
type: epic
status: done
title: "Answer questions with agent queries and local reports"
parent: initiative-telemetry-catalog
covers: ["R4", "R5", "R6", "R10", "R12", "R14", "R19", "R27", "R29", "R31"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md", "docs/interpretation-handoff.md", "_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md", "_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
after: []
refined: true
risk: high
---

# Answer questions with agent queries and local reports

## Description

Consumes verified Epic 3 discovery/query/interpretation/snapshot contracts directly. Owns both external skills, standalone HTML reports, durable execution history and its desktop/CLI reuse, sourced knowledge and read-only inspection. Preserves current desktop SQL and recovery. No saved-analysis or native chart API is required. This replan authorizes documentation only.

## Outcome

With the desktop closed, either supported agent discovers local telemetry, answers a question with executed SQL and source context, and creates an offline HTML file the user can reopen without querying. The user can search and explicitly reuse execution history and recall applicable sourced knowledge later.

## Requirements

- R1 (parent R5): Complete headless discovery, schema inspection, import and query access for agents through the existing shared CLI; verify no desktop selection or launch is needed.
- R2 (parent R6): Both Claude Code and Codex answer general, match and robot questions using discovered schemas and executed queries with robot/session/source evidence; verify against small independent expected results.
- R3 (parent R12): Analysis runs externally through CLI and skills, without in-app chat or OpenRouter. Local query/report use needs no cloud data service; agent model access is not an offline-model guarantee.
- R4 (parent R14): Own durable execution history for desktop and CLI/agents: identity, SQL, creation/start/end time and duration where known, actual outcome and robot/session/source context, with snapshot identity when available. Search SQL/name when present and context. Open as draft does not execute; explicit rerun uses current inputs, creates a new record and preserves the old one. Failures/cancellations/interrupted runs and persistence failures remain distinguishable; no historical row store or identical rerun is promised.
- R5 (parent R19): After the working query/report path, both agents discover, save and refine reusable sourced knowledge with robot/season applicability and inferred/confirmed distinction, without mandatory remember prompts. Verify later recall, exclusion of inapplicable knowledge and conflict-safe refinement.
- R6 (parent R27): Provide on-demand read-only desktop knowledge inspection with source, applicability and inference status; retain filters on errors and distinguish loading, empty and no matching results. Maintenance remains through CLI/agents.
- R7 (parent R29): Preserve desktop SQL, edits, cancellation, previous-result identity and changed-input labels; no automatic rerun or silent overwrite. Every new durable write retains prior committed state and recoverable input on failure/conflict. Report write failure leaves no completed-looking partial file and never overwrites a prior report. Verify concurrent desktop/CLI and fault paths from each feature's first write.
- R8 (parent R31): Both agents generate ordinary self-contained HTML files in a consistent output folder with embedded data/assets, explanatory findings, charts, executed SQL, creation time and robot/session/source context. New runs create new files; browser opening is offline and never reruns queries. Verify moved-file opening, exact embedded values, disclosed chart conversion/limits, and preserved continuity/unknowns.
- R9 (parent R4): Consume shared read-only raw/analytical queries and their starting view; reports/answers preserve contributing robot/session context, exact typed results and explicit limits. Aggregates must identify source context explicitly rather than assume implicit attribution.
- R10 (parent R10): Keep the compact standard-egui Catalog/SQL desktop and one temporary SQL buffer; history reuse protects existing edits and uses explicit actions without adding a chart workspace or report browser.

## Constraints

- Shared headless core and existing CLI JSON/error contract remain authoritative. Use Epic 3 read-only SQL, discovered identifiers, typed results, run/snapshot IDs, bounds, cancellation and interpretation semantics; never infer a synchronized timeline from session membership.
- History and knowledge are application records in the existing DuckLake catalog under AD-9. Their first persistence stories own schema/version compatibility, atomic revision/retry rules and backup/restore checks. Reports are ordinary files, not durable catalog entities; no report table, report index or library backup obligation is introduced.
- Windows is the development acceptance target. Preserve portable packaging; Linux/macOS verification remains release preparation. Retain the pending 3.7 human acceptance gate.
- The parent 2026-11-14 decision supersedes AD-8 native-chart release timing, AD-9 old feature ownership, AD-11 saved-workspace prerequisites and UX deferred-scope history ownership. Other architecture/query/mutation invariants remain binding. Adopted companions are not rewritten here.

## Done when

- In fresh Claude Code and Codex conversations, discover a local library/schema, execute a bounded query and give the independently expected answer with executed SQL and robot/session/source context; desktop stays closed. Exercise general, match and robot questions, empty results and rejected queries.
- Each agent creates an HTML report whose explanations/chart values agree with embedded results and SQL, with creation time and context. Disconnect the data source and open a moved copy offline; no query or network asset load occurs. A second run leaves the first file unchanged; write failure/collision cannot destroy it.
- Search success/failure/cancellation/interruption history from desktop and both agents; open as draft without running, protect existing edits and explicitly rerun into a new record against current inputs. Preserve original SQL, context and outcome across restart and backup/restore.
- A later conversation recalls applicable sourced knowledge and excludes other robot/season notes; concurrent stale refinement fails without lost input. Desktop inspection remains read-only and handles empty/filter/error states.
- Deliver installed Windows packages and both skills with bounded offline query/report/history/knowledge journeys and desktop cancellation/previous-result/failure/conflict checks. Retain the required 3.7 person-performed acceptance and release-preparation platform evidence; do not claim unrun checks passed.

## Boundaries

- Included: R5/R6/R12 agent access; R31 reports; R14 history; R19/R27 knowledge; active R29 safety and R4/R10 adapter portions. Epic 3 owns interpretation; Epic 2 owns base storage/import.
- Excluded: native chart editor and saved SQL/chart workspace (deferred Epic 4); report database, report browser UI, embedded webview, notebook runtime, cloud sync and in-app agent chat.
- Report files are created, opened in the system browser and managed by the user through normal file operations. Opening is read-only with respect to the catalog and never issues queries. No report registration, listing, retention service or hosted link is required.
- Alignment correction previews remain Epic 3.4's specialized workflow, with reviewed explicit apply. General reports do not acquire mutation authority. Cloud data access and browser-link sharing/copy/extend remain Epics 6 and 7.

## References

- implementation reference - _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, bigdata patterns, per-story applicability, incompatible contracts and evaluation limits. Read for every Epic 5 story; Hawk Scope contracts remain authoritative.

- handoff - docs/interpretation-handoff.md, current CLI/result/compatibility contract and pending native acceptance.
- contract - _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, exact values, provenance and continuity.

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

## Notes

- Decision: 2026-11-15 — User deferred story 5.3 person-performed acceptance until the end of Epic 5 under story 5.6. Story 5.3 can be built/in review on its verified implementation and automated/agent-operated evidence. All human journeys and independent review remain required before the release handoff is complete; no acceptance pass is implied.

- Decision: 2026-11-15 - User approved carrying the bigdata review guidance across Epic 5. bigdata-reference.md maps reuse advice to all eight stories; it does not add requirements, change dependencies, replace installed-skill acceptance or authorize implementation.

- Decision: 2026-11-10 - Original six-epic serial plan and six Epic 5 story candidates are retained as historical intent; the 2026-11-14 decision supersedes their prerequisite and order.
- Decision: 2026-11-14 - User approved agent-first replan and documentation commit only. Epic 4 native charts/saved workspace are deferred; history and active recovery transfer here. The parent requirements alone define this epic's scope.
- Decision: 2026-11-14 - Story 5.1 is a deliberately small end-to-end discovery/query/answer tracer for both agents. It consumes existing core persistence rather than introducing knowledge or history storage just to touch every future layer. Story 5.7 proves the first general report; reusable knowledge follows. This scoped tracer supersedes the earlier minimal-saved-analysis/knowledge-first proposal.
- Decision: 2026-11-14 - Preserve six historical candidate IDs: 5.1 query tracer; 5.2 knowledge; 5.3 broader both-agent/history use; 5.4 viewer; 5.5 sweep; 5.6 installed delivery. Add 5.7 reports and 5.8 history. Build order is 5.1, 5.7, 5.2, 5.8, 5.3, 5.4, 5.5, 5.6. Shared core/schema/CLI changes form one lane; no parallel implementation is proposed.
- Decision: 2026-11-14 - Pin 5.1 to 3.1 discovery/query and 3.5 concurrent-query contracts (which transitively include 3.2 mappings and 3.3 alignment). Pin installed 5.6 delivery to 3.7 as well. No dependency on Epic 4 or its unmaterialized candidates. Ordinary report creation does not require correction APIs from 3.4, though 3.5 already follows it in the existing lane.
- Evidence: 2026-11-14 - tickets.py reports 3.1-3.7 built/in review, not done. Code and docs/interpretation-handoff.md confirm implemented discovery/JSON, exact typed query output with run/snapshot identity, snapshots/cancellation and existing desktop safety. The 3.7 plan reports automated installed checks passed; person-performed native acceptance remains pending. No statuses or plans are changed by this replan.
- Evidence: Existing alignment HTML preview is a reusable serialization/file-safety reference, not a general report feature. Current run IDs are transient; no searchable history or knowledge CLI is implemented.
- Decision: 2026-11-15 - User approved story 5.7 refinement. Its criteria 3–7 settle the output location/filename, offline assets, exact-data/chart conversion and bounded report-size policies; see tickets/story-create-self-contained-html-analysis-reports.md. The small comparison fixtures remain the verification basis. This closes the two report refinement questions without authorizing implementation or changing prior acceptance status.
- Decision: 2026-11-15 - User approved story 5.2 refinement and its documentation commit. Its criteria settle knowledge representation, explicit applicability, independent source evidence, confirmation/refinement, revision/retry safety and upgrade/backup compatibility; see tickets/story-persist-and-retrieve-scoped-knowledge.md. The first-persistence open question is resolved. Implementation and prior acceptance statuses remain separate.
- Decision: 2026-11-15 - User approved story 5.8 refinement. Criteria 1–9 in tickets/story-search-and-reuse-execution-history-safely.md settle history/search, pre-snapshot identity, interrupted-run recovery, persistence failure/retry and backup compatibility. Initial history-save failure blocks execution while retaining SQL; desktop History opens within SQL and Open in SQL precedes explicit Run. The history refinement question is resolved; implementation and prior acceptance statuses remain separate.
- Decision: 2026-11-14 - Story 5.1 refinement selects the existing Comparison / Session A three-observation raw-versus-interpreted question and independent oracle. Both skills must be usable outside the checkout; a person enables each skill and runs a fresh conversation. Exact installation commands/version evidence belong to implementation verification; CLI-only checks do not prove either agent skill works.
- Risk: high because lost attribution, precision or continuity can produce plausible wrong answers. Require an independent expected-result comparison in the first query/report stories and fault-injection checks at every new persistence boundary.

### Former Epic 4 contracts now owned here

| Contract | Owner | Acceptance boundary |
|---|---|---|
| Exact result/context transfer, execution vs snapshot identity | 5.1 and 5.7 | No float coercion of exact integer strings, no hidden scope, explicit SQL/context and honest limits; reuse Epic 3 query results. |
| Report file lifecycle and write recovery | 5.7 | New file per run; no overwrite or completed-looking partial artifact; offline moved-file viewing without query execution. |
| Durable execution lifecycle, search and safe reuse | 5.8 | Desktop and CLI share records; success/failure/cancel/interruption are distinguishable; new rerun identity, unchanged original, draft-open without execution. |
| Mutation/revision/retry and backup compatibility | 5.2 knowledge; 5.8 history | Safety from first write, conflict/failure input retention, atomic committed state, round-trip new durable records. No saved-analysis schema dependency. |
| Desktop SQL/previous-result/cancellation and edit protection | Every touching story; 5.8 integration; 5.6 delivery | Existing behavior remains functional; history draft replacement protects unexported edits; changed inputs require explicit rerun. |
| Saved SQL/chart configuration, native rendering and repair | Deferred Epic 4 | Preserved R13/R26, not moved into reports or required by 5.1. |

## Completion — 2026-11-16

Epic 5 is **done — passed**. All eight story plans (5.1–5.8) are done. The final installed delivery is app-08 plus skills-11. Story 5.6 consolidates implementation, independent review, automated and agent-operated verification, fixes, and the user's final acceptance of the remaining checks.

- [Final acceptance record](tickets/story-verify-the-first-release-handoff-acceptance.json) records the user's confirmation and evidence limits.
- [Release handoff plan](tickets/story-verify-the-first-release-handoff-plan.md) retains the complete evidence ledger, including earlier failures and their resolutions.

The user explicitly requested this status reconciliation. Earlier pending-acceptance and implementation-state notes above are historical and superseded by this completion record. Deferred Epic 4 features remain outside Epic 5's scope. No statuses outside Epic 5 are changed.
