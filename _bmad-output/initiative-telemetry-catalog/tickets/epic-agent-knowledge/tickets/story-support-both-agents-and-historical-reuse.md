---
id: 3
type: story
title: "Support both agents and historical reuse"
parent: epic-agent-knowledge
covers: [R1, R2, R3, R4, R5, R7, R8, R9]
after: [8]
refined: true
hitl: true
risk: high
---

# Support both agents and historical reuse

## Description

Extend the shared installed skill so Claude Code and Codex can import requested logs, answer general, match and robot questions, and reuse history and sourced knowledge through the existing CLI. Consume the query, report, knowledge and history contracts already delivered by the preceding stories. A person enables each skill and runs the bounded journeys in fresh conversations, then independently reviews the retained answers and evidence.

## Requirements

Verify: In fresh conversations in both agents, run the bounded question set, find prior SQL, explicitly rerun after an input change, generate a new report and recall/refine applicable knowledge without altering prior executions or files.

1. **Both installed agents use the complete workflow** (R1, R2, R3)
   **Given** the packaged application, complete skill bundle and an explicitly selected existing library,
   **When** a person enables the skill outside the checkout and requests the journeys below in each agent,
   **Then** each agent loads the installed skill and its companions, resolves the actual CLI and interpreter, and completes the work with the desktop closed.
   **And** missing setup or inaccessible inputs produce an actionable error, not an accidental library, substituted data or a claim of completion. Shared guidance remains consistent across both agents.

2. **Import only the requested logs and placement** (R1, R7)
   **Given** a request to import identified local files into an identified library and robot/session placement,
   **When** either agent performs the import through the shared CLI,
   **Then** it uses discovered identities or explicitly requested new placement, reports actual per-file outcomes and discovers the resulting sources before analysis.
   **And** ambiguous placement is clarified before writing; an analysis question alone does not authorize importing missing data. Mixed success retains committed files, reports failures and supports a targeted retry without blindly repeating the whole batch. Source files and unrelated library data remain intact.

3. **Answer questions beyond saved examples** (R2, R9)
   **Given** a general inventory question, a match-scoped question or a robot comparison question,
   **When** either agent investigates,
   **Then** it discovers actual identities and schema, constructs bounded read-only SQL for the question and bases its answer on executed results with explicit contributing context.
   **And** a match label must resolve to discovered session/source evidence; it is not a new identity or shared clock. Ambiguous labels, incompatible signals and unsupported timing comparisons produce a clarification or an explained limitation rather than guessed equivalence. Renamed labels and changed fixture values work without a fixed query-template catalog.

4. **Find prior work without executing it** (R4, R7, R9)
   **Given** prior successful and unsuccessful executions,
   **When** the user asks either agent to find or inspect prior SQL,
   **Then** bounded history search and inspection return the selected SQL, recorded outcome, available context and execution identity without executing stored SQL.
   **And** empty history, no matches, missing records and read failures remain distinct. Requested context is not claimed as proven contribution or an implicit SQL predicate; history is not presented as an archive of result rows. New queries retain known requested context while SQL itself supplies the intended predicates.

5. **Rerun explicitly against current inputs** (R4, R7, R8, R9)
   **Given** an inspected historical execution and a subsequent committed input change,
   **When** the user explicitly requests its rerun and a new report,
   **Then** the existing history rerun path creates a new linked execution against current inputs, and the report accepts that execution's actual SQL, typed results and identity as evidence in a new file. Rendering or retrying report publication uses captured evidence without another query.
   **And** the original history record and prior report remain unchanged. Missing inputs fail normally without substitution; opening the old report or inspecting history never reruns SQL. Old and new results retain separate identities and are not described as one snapshot or guaranteed reproducible history.

6. **Recall and refine applicable knowledge** (R5, R7, R9)
   **Given** a later fresh conversation with relevant sourced knowledge and unrelated robot/season notes,
   **When** either agent answers a related question,
   **Then** it searches applicable knowledge without requiring a special remember prompt, inspects its evidence and distinguishes a recalled claim from a newly executed result. It saves or refines useful reusable findings through the existing knowledge workflow with source, applicability and inferred/confirmed status.
   **And** unrelated notes are excluded, new telemetry claims require current query evidence, and confirmation is attributed rather than invented. A stale refinement preserves the proposed input and committed revision and reports the conflict without a blind overwrite or false saved claim.

7. **Preserve honest outcomes across the journey** (R1, R4, R7, R8, R9)
   **Given** empty or limited results, a rejected query, cancellation, failed history persistence, a knowledge conflict or report-write failure,
   **When** the skill handles the outcome,
   **Then** it reports the actual outcome and useful next action, retains recoverable input and separates query success from history-save status. Initial history-save failure means the query did not run; save retry is not a query rerun.
   **And** no earlier rows masquerade as the failed execution, cancellation triggers no automatic retry, and limits are disclosed rather than bypassed. Exact values, nulls, source order, value origins, continuity and unknown alignment survive answers and reports under the inherited contracts. Failed report publication neither overwrites an earlier report nor leaves a completed-looking partial file.

8. **Independent, bounded acceptance evidence** (R1, R2, R3, R4, R5, R7, R8, R9)
   **Given** small disposable fixtures and independent expected results withheld from agent workspaces,
   **When** the journeys below are exercised in both installed agents,
   **Then** retained evidence identifies tester/date, agent version, skill and application manifests, fixture identity, prompts, skill-loading evidence, all attempted commands/responses, final answers and report paths/hashes. Independent review compares claims and executed SQL with the expected values and scope.
   **And** recovery attempts remain visible and are distinguished from first-attempt success. Automated CLI/helper checks, agent-operated conversations and person-performed acceptance are reported separately; missing runs remain unmet acceptance. Exit zero alone is not proof of a correct answer.

## Bounded verification journeys

Use the existing nine-observation Comparison fixture and knowledge applicability fixtures, adding only tiny inputs needed for import and changed-input reuse. Each agent gets a separate disposable library and fresh workspace. A later recall conversation receives the installed skill, runtime/library paths and question, without earlier conversation context or loose query-result files. Keep oracle values and reference SQL outside every agent workspace.

| Journey | User action | Independent check |
|---|---|---|
| General discovery and import | Ask what telemetry is available, then request import of named tiny logs into explicit placement. | Exact robot/session/source membership and per-file outcomes; include one valid and one rejected file and verify the successful sibling survives. |
| Match question | Give a tiny copy of the Session A observations explicit event/match metadata during fixture setup; ask for raw and interpreted speed by that match, explaining carry. | Resolve the stored match metadata, then compare the existing three-row literal oracle, exact large integer/nulls, source order and actual carry origin; another session must not leak into the answer. |
| Robot question | Compare available sessions/signals for one robot and explain what comparisons the evidence supports. | Exact discovered membership and scoped query values, with no inferred cross-session synchronization; include a second robot as a scope distractor. |
| History and new report | Find the prior query without running it; import one additional tiny source into its intended scope, then explicitly rerun and create a new report. | Inspection creates no execution; new linked run agrees with a separately specified post-import oracle; original history and report hashes remain unchanged. Open a moved old report with library unavailable. |
| Later knowledge reuse | Ask a related question in a fresh conversation, then refine a sourced finding; present a stale revision in a focused conflict check. | Applicable recall only, independent source evidence, honest inference/confirmation and retained conflicting input; no dependence on loose files from the earlier conversation. |
| Variation and inability to answer | Repeat a small case with changed labels/values; ask a question whose required signal or alignment is absent. | New values and identifiers come from discovery/query, not memorized answers; unsupported claims are withheld and the missing evidence is named. |

Use real CLI responses for normal and rejected/empty/limited cases. Exercise cancellation, history-save failures, stale knowledge and report publication failures with small deterministic checks; distinguish harness evidence from live-agent behavior. Reuse the existing providers' fault tests where unchanged, and rerun focused tests for affected adapters. Keep fixture CLI deadlines at 30 seconds without changing product defaults or limiting the whole conversation. No full paid benchmark or large private-log scan is required.

## Boundaries

- Own skill guidance, command access, packaging completeness and end-to-end agent evidence. Existing import/query, report, knowledge and history services remain authoritative; no new persistence model, query engine or template language.
- Preserve current desktop SQL, edit protection, cancellation, previous-result identity and changed-input labels. No desktop layout change or knowledge viewer is included.
- Import authority is scoped to the user's request. Do not silently change mappings, alignment, existing placement or global agent configuration to make an answer fit. Existing explicit requests need no redundant permission prompt.
- Reports remain ordinary files; no report database/browser, native chart workspace, cloud telemetry service or in-app chat. Agent model access is not an offline-model guarantee.
- Story 5.6 retains release consolidation and the pending 3.7 person-performed native acceptance. This story does not mark any earlier acceptance complete by implication.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements R1–R5 and R7–R9; Constraints and Boundaries.
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, Story 5.3; independent evaluation and installed-skill evidence limits.
- contract — docs/interpretation-handoff.md, Discover before querying; Query results and snapshots.
- contract — docs/history-handoff.md, CLI; Recovery and backups.
- contract — docs/knowledge-handoff.md, scoped recall, revision/retry behavior and recorded agent-run caveats.
- delivery — docs/agent-skills.md, Offline analysis reports; Query setup and acceptance.

## Notes

- Decision: 2026-11-15 — User deferred this story's person-performed testing until the end of Epic 5, owned by story 5.6. The six bounded journeys, both installed agents, independent review, and retained failed/recovered attempts remain required. Implementation may proceed as built/in review; this scheduling decision does not claim human acceptance passed. Automated and agent-operated evidence remains available in the implementation plan.

- Decision: 2026-11-15 — User approved criteria 1–8, the six bounded verification journeys, person-performed acceptance in both installed agents, high risk and committing this refinement. Preserve the dependency on 5.8; implementation remains a separate step.
- Validation: 2026-11-15 — Independent Ticket check passed against the epic, all cited references and applicable architecture with no required fixes. Epic status returned all eight entries without drift, cycle or dependency/order diagnostics; next lists 5.3 as ready to start with 5.8 in review. Earlier human acceptance remains pending. Documentation-only refinement; no implementation tests run.
- Risk: high, retaining the existing classification because plausible answers can conceal wrong scope, stale evidence or duplicate execution.
- Verification beyond criteria: independently audit both agents' transcripts and the pre/post execution ledger against withheld literal expectations, including failed attempts and report hashes; do not derive the oracle from the tested SQL.
- Waits on story 5.8 because: it supplies durable history and follows the query/report/knowledge providers in the shared lane. Stories 5.1, 5.7, 5.2 and 5.8 are built/in review as of 2026-11-15, not marked done by this refinement.
- Evidence: The current query skill intentionally excludes imports and lacks history access. These are the planned 5.3 expansion from the tracer, not a change to the providers' persistence contracts. Story 5.8 recommends a follow-up review of combined recovery races; that remains separate from this skill integration.
