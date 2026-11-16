---
id: 8
type: story
title: "Publish persistent names and raw query views"
parent: epic-trusted-analysis
covers: [R1, R2, R5, R7]
after: [6]
refined: true
hitl: false
risk: high
---

# Publish persistent names and raw query views

## Description

Publish stable readable robot/session/source keys and raw field aliases through shared discovery and native observations views; provide the headless raw-query tracer.

## Requirements

Verify: Run duplicate, rename, migration and raw parity fixtures through CLI discovery and query; compare exact types, values, nulls and multiplicity to legacy SQL.


1. **Stable publication** (R2, R5, R7)
   **Given** a new or existing library containing duplicate labels, case/keyword/quote collisions, identical paths and multiple sources,
   **When** names are allocated, discovered and the library is reopened,
   **Then** robot/session/source keys and raw aliases are unique in their documented scope, meaningful and stable; existing allocations never change because another identity is imported.


2. **Rename and ambiguity** (R1, R2, R7)
   **Given** two identically labelled sessions and previously discovered keys,
   **When** a label changes or a robot relation/field column gains a new preferred query name,
   **Then** label predicates match all current matching labels; exact keys still select their original identity; canonical robot/session/source keys remain immutable and deliberate relation/column query-name changes retain direct native aliases and deleted names are never reassigned; stale or conflicting writes fail without losing prior names.


3. **Raw equivalence and compatibility** (R1, R7)
   **Given** tiny fixtures with sparse nulls, repeated events, exact integers, arrays and distinct same-path fields,
   **When** equivalent observations and legacy raw SQL execute through the headless CLI,
   **Then** types, values, nulls, multiplicity and exact source/session selection agree; raw fields never coalesce; legacy SELECT * and existing discovery fields remain unchanged.


4. **Durable recovery** (R5, R7)
   **Given** an existing library, a backup and concurrent name allocations,
   **When** upgrade, allocation or rename is interrupted or fails, then normal recovery/restore/regeneration runs,
   **Then** publication is atomic, keys/aliases/reservations round-trip, originals and identities survive, conflicting writers cannot publish duplicate names and unsupported older readers fail safely; analysis queries do not migrate storage.


5. **Snapshot and executable discovery** (R5, R7)
   **Given** a held query snapshot and discovered raw names,
   **When** another process imports or renames and a later query starts,
   **Then** the held query retains its labels/bindings/data; later discovery sees committed names; centrally quoted names and literals execute without injection or accidental retargeting.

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
