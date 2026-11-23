---
type: epic
title: "Compare recordings with trustworthy interpretation"
parent: initiative-telemetry-catalog
covers: ["R4", "R7", "R8", "R17", "R21", "R22", "R32", "R33"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md", "_bmad-output/initiative-telemetry-catalog/research-readable-sql/research-readable-sql.md", "_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md", "_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md", "_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md", "docs/catalog-handoff.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/deferred-scope.md", "_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md"]
after: []
refined: true
risk: high
---

# Compare recordings with trustworthy interpretation

## Description

Consumes epic-local-catalog catalog/publication/raw-query contracts; owns R4 engine interpretation and full R7/R21 semantics, shared mappings/alignment and analytical query APIs for epic-agent-knowledge and the deferred epic-analysis-workspace.

## Outcome

An analyst can compare recordings with explicit signal identity, alignment and continuity.

## Requirements

- R1 (parent R4): Execute direct SQL against selected sessions, individual robots, and collections of sessions; results retain enough context to identify the contributing robot and session.

- R2 (parent R7): Scope schema groups, field identities, descriptions, and query resolution to their robot; identical names on different robots must not silently identify the same signal.

- R3 (parent R8): Support robot-scoped column renames through desktop and CLI/agents so queries address the same signal across sessions before and after a rename. A change in meaning, unit, or type is a distinct column, not a mapping. Verify shared mappings, incompatible-field rejection and conflict handling without overwriting concurrent edits; semantic conversion and generalized schema versioning are out of scope.

- R4 (parent R17): Align recordings onto a shared session timeline while preserving raw timestamps. Prefer recorded clock anchors, then multiple shared state transitions; support shared-signal correlation and manual event/offset candidates through CLI/agents with offline before/after HTML overlay preview and explicit application of the reviewed candidate. Desktop shows alignment status/warnings only. Expose offset, method and measured uncertainty or unknown to users, SQL and agents. Verify stale-candidate rejection, staggered starts, repeated enable cycles and reset boundaries; do not present ambiguous clocks as synchronized or forward-fill across unestablished continuity.

- R5 (parent R21): Local import and analysis work offline with the desktop and external agent CLI usable concurrently. Every running query retains its starting view of telemetry membership, schema/field identities, field mappings and alignment; completed imports and edits become visible to subsequent queries. Verify concurrent desktop/CLI work while those inputs change.

- R6 (parent R22): Offer raw observations/source timestamps and robot-scoped, aligned views with one row per source timestamp and last-known-value carry-forward within established continuity, each value with its origin time. Default views have no uniform resampling; explicit sampling and cross-source values are documented query logic. Verify both raw access and filled results at recording/reset boundaries under R17.

- R7 (parent R32): Desktop, CLI and both agents expose readable, editable SQL for signal inspection, exact session selection, session comparison and equivalent field renames. Verify meaningful relations, columns and stable readable predicates; preserve result correctness, robot isolation and exact history text. Averages over filled rows are per epoch, and generated SQL names only chosen signals.

- R8 (parent R33): External DuckDB clients can attach read-only directly to the local DuckLake library and discover and query readable raw, epoch and filled views without Hawk Scope registration code. Verify fresh-process parity and atomic publication/updates, concurrent readers, explicit upgrades, backup/restore, regeneration and recovery without weakening existing interpretation or reader safety.

## Constraints

- Inherit parent AD-1 through AD-6, AD-9 and AD-12 and local LC-1, LC-2 and LC-4: shared offline core, SQL-only selection, read-only analysis and one telemetry/interpretation snapshot. Preserve the implemented handoff in docs/catalog-handoff.md.
- Inherit the parent constant-offset rule; drift correction remains deferred.
- Inherit the 2026-11-11 platform policy: Windows development verification; Linux/macOS execution at release preparation.

## Done when

- Robot-isolated raw and analytical queries preserve attribution and resolve equivalent renames without semantic/unit/type conversion.
- Paired fixtures verify offsets, uncertainty, late values and safe continuity; candidate previews do not mutate metadata and stale apply is rejected.
- Concurrent desktop/CLI runs retain starting inputs while later queries observe committed changes.
- Deliver an installed comparison increment demonstrating two sessions across a rename and alignment correction.

- The installed readable SQL increment meets the four-task readability rubric and raw/analytical parity through desktop, CLI and both agents, with unchanged legacy SQL/history.

- Fresh read-only external DuckDB processes discover and query durable readable views with exact semantic parity, atomic updates, retained reader inputs and verified upgrade/restore/repair behavior.

## Boundaries

- Included: the parent requirements listed in covers, limited to the ownership portions stated in Description and the approved delivery plan.
- Shared contracts: use architecture AD-1 through AD-12 and the adopted UX; this epic does not independently choose incompatible storage/query/mutation semantics.
- Excluded: cloud publication, browser analysis sharing, in-app agent chat and production reuse of the GPUI prototype as the selected UI.
- Touch point: epic-local-catalog provides Verified robot/catalog/import publication and minimal raw-query/CLI contracts; owned by that predecessor.

## References

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, shared analytical contract and bounded verification fixtures.
- handoff — docs/catalog-handoff.md, Contracts for epic 3 and recovery obligations.
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/deferred-scope.md, mappings and alignment.
- architecture — _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md, LC-1, LC-2 and LC-4.

- research — _bmad-output/initiative-telemetry-catalog/research-readable-sql/research-readable-sql.md, naming, consumers and bounded acceptance.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, shared readable interface and reconciliation.

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md, direct-access lifecycle, evidence and ownership.

## Notes

- Source conflict: 2026-11-22 - R6, R4, R7 and R8 as built require a row per recorded value, cross-source carry and origins in the analytical view, and unchanged legacy SQL. The filled view is too slow (about 80 s over ten matches). Proposed 3.17 uses epoch rows, selected-column filling and documented provenance and cross-source queries, with no legacy wrappers. 3.17 stays unrefined until the user confirms its assumptions; Requirements are unchanged until then.

- Decision: 2026-11-22 - The user settled that conflict for 3.17: per-epoch rows and averages, filling only requested signals with their origin time, documented queries for cross-source carry and the other provenance, segment sequence bounds with re-import, and no legacy wrappers. 3.12's human acceptance waits for 3.17. 3.17 amends R6, R7, R8 and the three contracts after its runtime test passes.

- Decision: 2026-11-22 - The user added test-speed work to 3.17 rather than a separate story: optimized DuckDB in dev builds, combined integration test programs and shared fixtures, after its runtime test.

- Decision: 2026-11-22 - 3.17's first runtime test failed: table macros bind to the caller's current library. DuckDB 2.0 skips unused windows, so the user replaced the macro with an ordinary filled `signals` view and asked for DuckDB's own parser to be tested as the query checker. The other 3.17 decisions stand.

- Decision: 2026-11-22 - 3.17's second runtime test passed for both views and the parser-based checker once the user settled three limits: 2 seconds applies to the query, the whole-session analytical action is removed, and the 1 MiB SQL limit stays.

- Decision: 2026-11-16 - Strengthen planned 3.14 to route desktop, CLI and external queries through the same durable raw/analytical definitions, remove redundant per-query semantic generation/registration and retain only thin legacy aliases/projections. Require shared-binding evidence, exact parity and starting-snapshot behavior across all three paths. This belongs to 3.14 rather than cleanup or later consumer templates; preserve publisher-side generation, existing semantics, lifecycle gates and all other story scopes/statuses. See external-ducklake-contract.md, Story 3.14: one durable view implementation.

- Source conflict: 2026-11-16 - Existing readable SQL delivery registers views in memory per query; existing lifecycle locks cover cooperative application readers only. Neither meets new R8.
- Decision: 2026-11-16 - Resolve R8 additively through external-ducklake-contract.md. Preserve 3.8 built/review and 3.9 in-progress scopes and plans. Schedule 3.13 raw fresh-client tracer/runtime gate, 3.14 analytical publication/update parity, 3.15 unregistered-reader safety and 3.16 upgrade/archive/repair, then 3.10 consumers, 3.11 cleanup and 3.12 installed acceptance. One shared-code lane; no new epic because this is one query/publication outcome. Architecture AD-6 and LC-9 still require safe retention; adopted companions remain intact for later architecture reconciliation. No external rollout precedes 3.15/3.16.


- Decision: 2026-11-16 - Canonical robot/session/source predicate keys are immutable. Relation/column query-name changes retain direct native aliases; never duplicate rows or rewrite user predicates for compatibility.

- Decision: 2026-11-16 - Add 3.8–3.12 in one ordered lane: raw names/views (CLI tracer), analytical views, all consumers, cleanup, installed acceptance. The three feature slices close the diagnostics naming gap; the last two preserve cleanup and human delivery checks without rewriting built 3.6/3.7. 3.8 consumes built 3.6, including 3.1–3.5 transitively. 3.12 also requires 3.7. No parallel feature lane or production work is authorized.
- Decision: 2026-11-16 - Epic 3 owns R32 consumer adaptation as part of this additive outcome; Epic 5 retains ownership of agent/history/report services. Already built and done stories and their plans remain intact.


- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. At approval this envelope was unrefined and no implementation had started.
- Decision: 2026-11-10 - Use the prior increment's shared contracts; retain a single ordered lane where stories touch common code.
- Decision: 2026-11-13 - User approved sample-driven analytical rows, source-order ties, boundary-limited carry-forward and observation-time provenance without a default expiry. Sessions remain separate; automatic alignment stays in 3.3. interpretation-contract.md records the shared contract.
- Open question: Validate alignment confidence thresholds and cross-recording continuity using paired recordings in 3.3; its entry carries this gate.
- Decision: 2026-11-13 - Materialize the approved seven-story sequence. Story 3.1 is the tracer through discovery, shared query core, CLI and current desktop SQL; 3.2-3.5 extend that same contract in one ordered lane. No parallel feature lane; 3.6 is cleanup only and 3.7 is installed delivery.
- Decision: 2026-11-13 - Pin 3.1 to accepted handoff 2.11. Preserve prior ticket statuses; only 3.1 gets a leaf file. Cross-recording alignment, mappings, candidate editing and their concurrency verification stay with their approved stories.
- Risk: high because incorrect identity, time or carry-forward can silently change telemetry conclusions. Independent exact-row oracle review supplements story criteria.
- Decision: 2026-11-13 - Follow-up guidance favors existing SQL/DuckLake mechanisms: multiple queryable names through views in 3.2, metadata offsets and computed session time in 3.3, and integration verification of existing snapshot transactions in 3.5. See interpretation-contract.md, Implementation guidance for subsequent stories. Story 3.1 scope and readiness are unchanged.
- Review: 2026-11-13 - Claude's independent read-only review found no blocker. Carry its compatibility concern into 3.2: validate available type/unit evidence and require explicit equivalence where meaning is unknown, without inventing a taxonomy or inference engine.
- Refinement (historical, 2026-11-13): The original epic scope and six owned requirements were complete; the 2026-11-16 increment adds R7. Concrete relation/column names and fixture implementation belong to 3.1 planning under the settled observable contract; no unresolved product choice blocks 3.1. Later UX/architecture/research may deepen later stories without changing the approved split.

- Decision: 2026-11-14 - Agent-first replan changes consumers only: Epic 5 directly consumes 3.1/3.5 contracts (including 3.2/3.3 transitively), with 3.7 native acceptance retained for integrated delivery. Epic 4 is deferred. Existing built/review states, requirements, plans and evidence are unchanged.
