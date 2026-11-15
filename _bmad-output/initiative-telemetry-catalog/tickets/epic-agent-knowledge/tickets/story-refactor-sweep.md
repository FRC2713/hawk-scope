---
id: 5
type: story
title: "Refactor sweep"
parent: epic-agent-knowledge
after: [1, 7, 2, 8, 3, 4]
refined: true
hitl: false
risk: medium
---

# Refactor sweep

## Description

Cleanup only from implementation plans and deferred review findings across skills, reports, history and knowledge; missing scope becomes a separate story.

Account for the cleanup left by stories 5.1, 5.7, 5.2, 5.8, 5.3 and 5.4 while preserving their accepted behavior. Select the concrete work from their final plans at the start; no speculative redesign is required.

## Requirements

Verify: Run existing focused query/report/history/knowledge regressions and account for each recorded cleanup finding without changing scope.

1. **Bound the sweep before edits** (epic Boundaries and delivery-order decision)
   **Given** all six prerequisites are in review or done,
   **When** the sweep starts,
   **Then** its plan lists every outstanding cleanup finding from their implementation plans and deferred review findings, with its source section, current evidence, intended behavior-preserving change and verification.
   **And** resolved findings, acceptance obligations and missing feature or bug scope are distinguished. Missing scope is recorded for a separate ticket, not silently implemented here. If no eligible cleanup remains, record a no-change result with evidence rather than invent work.

2. **Preserve the affected contracts** (R1–R10, only where touched)
   **Given** an eligible cleanup item and the prerequisite story's observable contract,
   **When** the cleanup is applied,
   **Then** the affected small-fixture checks still produce the independently expected outcomes, including failure and recovery behavior.
   **And** the sweep introduces no new public command, schema, user workflow or feature. A finding that requires changed behavior leaves the cleanup scope and is recorded for separate work.

3. **Keep packaged guidance complete** (R1, R2, R3; bigdata guidance for 5.5)
   **Given** cleanup touches shared skill guidance, companion resources or packaging,
   **When** a fresh portable skill bundle is created,
   **Then** its contents agree with the maintained sources and its companion links and helper resources resolve outside the checkout for both supported agents.
   **And** use any existing freshness checks for generated content; do not introduce a generation framework solely for this sweep. Packaging checks do not stand in for fresh installed-agent acceptance.

4. **Record defensible regression evidence** (R7 and affected prerequisite criteria)
   **Given** the final cleanup changes and their callers,
   **When** verification completes,
   **Then** the plan maps each item to its disposition and affected query, report, history, knowledge, desktop or packaging checks, with exact commands, tested source state, executed counts and results.
   **And** reuse earlier evidence only when code, dependencies, features and environment are unchanged and supporting output is available; summaries or zero-match runs are not passing evidence. Rerun affected checks after fixes, and required broader checks after review fixes settle. Run timing-sensitive cancellation checks alone with one Cargo coordinator per shared target directory.

5. **Hand off unresolved obligations honestly** (epic Done when)
   **Given** cleanup verification is complete,
   **When** the sweep is handed to story 5.6,
   **Then** each selected item is fixed with evidence, already resolved with evidence, or explicitly routed to separate work with its reason and remaining acceptance impact.
   **And** pending human acceptance, follow-up reviews and platform verification retain their owners and status. A no-change sweep does not imply those obligations passed.

## Boundaries

- Preserve prerequisite contracts for exact typed values, source context, limits, continuity, offline report opening and no-overwrite publication; knowledge applicability/confirmation/retry; history identity, explicit rerun and persistence outcomes; desktop edits, cancellation, previous results and read-only inspection.
- No new persistence abstraction, generation system, report registry/browser, native chart workspace or replacement UI design is required. Any cleanup is justified by a recorded finding, not stylistic preference alone.
- Keep the existing dependency order. Story 5.6 owns installed release handoff; earlier human and agent acceptance obligations are not absorbed by this non-HITL sweep.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements, Boundaries and delivery-order decision
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, Story 5.5 and Patterns worth reusing
- review evidence — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-persist-and-retrieve-scoped-knowledge-plan.md, Review Triage Log and Auto Run Result
- review evidence — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-search-and-reuse-execution-history-safely-plan.md, Review Triage Log and Auto Run Result

## Notes

- Risk: medium, retained from the entry; a behavior-preserving refactor can regress attribution or durable recovery across shared callers. Preserve focused failure-path checks for every touched boundary.
- Decision: 2026-11-15 — User approved criteria 1–5, medium risk and committing this refinement. Implementation remains a separate step.
- Validation: 2026-11-15 — Independent Ticket check passed with no required fixes; status reported no dependency/order diagnostics. Documentation-only refinement; no implementation tests run. Re-read final prerequisite plans before selecting cleanup work.
- Evidence: 2026-11-15 — Status reports 5.1, 5.7, 5.2 and 5.8 in review; 5.3 is in progress with a recorded branch-mismatch blocker; 5.4 is backlog. Prerequisites are not yet settled for execution; approval does not authorize implementation.
- Evidence: 2026-11-15 — Knowledge and history plans have no deferred fixes. They recommend further independent review of knowledge validation/corruption combinations and combined history recovery races. These recommendations are not a preapproved refactor list. History also records a pre-existing untyped SQL NULL decoder panic; a behavior-changing bug fix belongs to separate work.
- Evidence: 2026-11-15 — Current packaging copies the shared authored skill and writes a file-hash manifest; existing package tests check resource completeness. This supplies the starting point for criterion 3, not a reason to add code generation.
- Waits on stories 5.1, 5.7, 5.2, 5.8, 5.3 and 5.4 because: their final plans and review findings define this sweep's concrete scope. Re-read them at the start, including findings added after this draft.
