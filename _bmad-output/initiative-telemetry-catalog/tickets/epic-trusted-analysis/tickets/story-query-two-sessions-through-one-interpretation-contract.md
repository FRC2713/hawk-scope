---
id: 1
type: story
title: "Query two sessions through one interpretation contract"
parent: epic-trusted-analysis
covers: [R1, R2, R4, R5, R6]
after: ["2.11"]
refined: true
hitl: false
risk: high
---

# Query two sessions through one interpretation contract

## Description

Extend the accepted 2.11 raw-query handoff with discoverable, robot-scoped sample-driven analytical queries through desktop and CLI, using known source/reference continuity and preserving raw observations. Supplies the query contract consumed by mappings and alignment.

## Requirements

Verify: Import the named small two-session fixtures; run the same explicitly ordered raw and analytical SQL in CLI and desktop and compare exact expected rows, attribution, value origins, reset boundaries and unknown alignment.

1. **One discoverable interpretation** (R1, R2, R6)
   **Given** the named two-session fixtures and a second robot with an incompatible same-named field,
   **When** an analyst discovers fields and executes the same explicit comparison SQL through desktop and CLI,
   **Then** both expose the same typed raw/analytical relations and return the same ordered values and selected robot/session attribution.
   **And** field bindings remain distinct until explicitly mapped; selection in Catalog neither changes SQL nor adds hidden filters, and missing bindings fail without substitution.

2. **Raw observations remain exact** (R1, R2, R6)
   **Given** equal-time, repeated, sparse and exact-integer observations,
   **When** raw SQL orders them by source and source sequence,
   **Then** all original observations, timestamps, multiplicity, types and provenance remain unchanged, including the integer beyond 2^53.
   **And** analytical view creation does not mutate or replace raw data, and arbitrary user projections/aggregates receive no silently appended columns.

3. **Sample-driven values and origins** (R1, R6)
   **Given** an established source-clock segment in the contract fixtures,
   **When** analytical SQL reads its events,
   **Then** every observation produces an event, equal-time updates follow source sequence, and last-known values come only from preceding observations in that segment.
   **And** values expose their contributing observation identity/time; missing predecessors remain absent, no default expiration is invented, and no mandatory regular sampling or timestamp deduplication occurs.

4. **Boundaries and unknown clocks** (R4, R6)
   **Given** another session, an unknown-alignment source, or a reset/regression in decoder sequence,
   **When** analytical SQL reaches that boundary,
   **Then** it cannot carry values across it; the reset starts an empty segment and unknown shared-session placement remains explicit.
   **And** raw source time is preserved, reference-local zero offset does not zero file starts or imply synchronization, and method/offset/measured uncertainty are exposed only as established by the contract.

5. **Filtering preserves predecessor values** (R1, R6)
   **Given** x=42 at time 10 and a later y update at time 20 in the same established segment,
   **When** SQL filters analytical output to time 20,
   **Then** x remains 42 with origin time 10 and computable age 10 microseconds.
   **And** pruning never borrows a predecessor from another session/source/segment; an explicit age predicate may exclude the value without changing raw observations.

6. **Existing snapshot and failure guarantees extend to views** (R1, R5, R6)
   **Given** a query started before another import commits,
   **When** its analytical relations are created and read, including lazy creation after that commit,
   **Then** schema, membership and interpretation all belong to its starting snapshot; a subsequent explicit run observes the new committed state.
   **And** results keep their run/snapshot identity; failures and cancellation preserve SQL and label previous results, release resources, and never masquerade as successful empty output. Read-only violations leave committed state unchanged; truncation stays explicit.

7. **Desktop and headless use the same contract** (R1, R4, R5, R6)
   **Given** the current Catalog/SQL desktop and an offline CLI,
   **When** the analyst discovers analytical identifiers, runs the fixture comparison and inspects values,
   **Then** both use shared interpretation rules; desktop exposes identifiers/provenance in details and actual alignment status beside its session/recording without adding a correction editor.
   **And** edits or catalog changes never automatically rerun SQL, widen filters or relabel earlier results as current; exact-value inspection and standard egui navigation remain usable on Windows.

8. **Interpretation survives library lifecycle operations** (R2, R4, R5, R6)
   **Given** any durable records introduced for continuity or interpretation,
   **When** the library reopens, regenerates from retained originals, and restores into a separate library,
   **Then** identities, associations and analytical/raw fixture results remain consistent, with unsupported versions rejected explicitly.
   **And** query-local derived views may be reconstructed; no separate durable cache or unverified archive object is required.

## Boundaries

- Preserve the Epic 2 raw SQL, snapshot/publication, exact result encoding, read-only enforcement, limits and retained-original contracts.
- This story owns known source/reference continuity, analytical discovery and exact two-session comparison; mapping operations belong to 3.2, evidence-based automatic alignment to 3.3, candidate preview/apply to 3.4 and interpretation-edit concurrency acceptance to 3.5.
- Do not introduce charts, saved analyses/history, agent skills, cloud access, drift correction or semantic/unit/type conversion. Do not restore the superseded explorer/tab shell.
- Windows is the development acceptance target. Linux/macOS runtime and installed evidence remains release preparation.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, query shape, continuity, provenance and bounded fixtures.
- plan — _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, Epic 3 sequence and prerequisite ownership.
- handoff — docs/catalog-handoff.md, Contracts for epic 3 and operation budgets.
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md, standard components and Catalog/SQL layout.
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, SQL, result details and failure states.
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/deferred-scope.md, alignment and analytical views.

## Notes

- Decision: 2026-11-13 - User requested materialization from the approved plan and approved the recommended sample-driven continuity/provenance contract. Keep 3.1 as the first interpretation increment; no build started.
- Prerequisite: 2.11 is done in the ticket store and its accepted handoff records user confirmation on 2026-11-12. Earlier Epic 2 plan states are not changed by this refinement.
- Risk: high because a plausible but misattributed or incorrectly carried value can silently change an analysis conclusion.
- Additional check: independently review the expected-row manifest against fixture observation order, especially equal-time updates, time-filter predecessors and resets; do not generate the oracle from the analytical implementation being tested.
- Planning: record exact discoverable SQL names/types and the continuity evidence representation before implementing views. Construct the named executable fixtures and expected manifest, reuse existing focused Windows harnesses, and record commands/durations under the contract's 30-second tiny-operation budget. These are implementation tasks, not permission to revise the observable contract.
- Size: reuse existing import, snapshot, query-result and desktop machinery. Implement only the bounded source-local analytical path; retain later feature ownership rather than bringing mapping/alignment algorithms into this story.
