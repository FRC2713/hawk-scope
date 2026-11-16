---
id: 9
type: story
title: "Publish readable analytical signal views"
parent: epic-trusted-analysis
covers: [R1, R2, R3, R4, R5, R6, R7]
after: [8]
refined: true
hitl: false
risk: high
---

# Publish readable analytical signal views

## Description

Extend the published naming contract to signals views over existing mappings and interpretation; measure registration cost without changing carry semantics.

## Requirements

Verify: Compare readable and legacy analytical results across renames, conflicts, resets, unknown alignment and equal-time events; record preparation/planning/scan/memory evidence.


1. **Mapped analytical values** (R1, R3, R6, R7)
   **Given** old/new field paths explicitly mapped to a signal with aliases,
   **When** equivalent signals and legacy analytical projections execute,
   **Then** values, types, nulls, multiplicity and per-value origins agree; aliases name the same mapped signal, while unmapped same-path fields remain distinct.


2. **Conflicts and robot isolation** (R2, R3, R7)
   **Given** same-named fields with incompatible type/unit/meaning, different robots or metadata-name collisions,
   **When** views publish and mappings are requested,
   **Then** known incompatibility is rejected even with assert_equivalent; unknown evidence follows existing explicit-equivalence rules; qualified public alternatives are discoverable without renaming legacy columns; cross-robot comparisons require explicit compatible projections.


3. **Time and null boundaries** (R4, R6, R7)
   **Given** fixtures with resets, equal-time events, unknown alignment, ambiguous origins and unsupported decoder signals,
   **When** raw and analytical queries apply the same session/time filters,
   **Then** existing source order, predecessor carry, unknown values and continuity boundaries are preserved without resampling, guessed alignment, synthetic values or row multiplication.


4. **Measured registration strategy** (R1, R5, R7)
   **Given** equivalent legacy/readable queries for one session, several sessions, wide schemas and many robots,
   **When** preparation and query execution are measured separately,
   **Then** the plan records build/fixture identity, EXPLAIN ANALYZE, scan volume, memory and preparation time (or justified measurement alternatives), selects a bounded native registration strategy from evidence and demonstrates legacy lazy preparation remains available; no unsupported speed claim or custom SQL language is introduced.


5. **Query lifecycle** (R5, R7)
   **Given** running analytical queries and concurrent mapping/name/alignment edits,
   **When** commits occur or a query is cancelled,
   **Then** held schemas/results retain their starting snapshot, later runs observe changes and cancelled readers release resources with existing limits/error behavior.

## Boundaries

- Preserve the shared readable SQL contract and existing interpretation semantics, read-only SQL, explicit selection, exact-value encoding, limits and cancellation.
- No production change is authorized by this planning task. Native charts, saved workspace, cloud publication and custom SQL rewriting remain out of scope.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, full contract and task matrix.
- interpretation — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, existing semantic oracle and lifecycle.

## Notes

- Decision: 2026-11-16 - Refined and scheduled under the user request; implementation is a separate action.
- Risk: high because a readable name that resolves to the wrong data can silently change a conclusion. Beyond these criteria, independently review the name-to-identity and expected-row manifests before accepting the implementation.
- Verification: Follow the contract evidence policy: exact commands, tested source state, actual test counts and outputs; no zero-match pass or inferred human acceptance.
