---
id: 10
type: story
title: "Use readable SQL across desktop CLI and agents"
parent: epic-trusted-analysis
covers: [R1, R5, R7, R8]
after: [16]
refined: true
hitl: false
risk: high
---

# Use readable SQL across desktop CLI and agents

## Description

Make desktop generators, CLI discovery and both packaged agent skills consume the same readable bindings, retaining exact history and explicit SQL selection; document and consume the verified durable direct-attachment interface.

## Requirements

Verify: Snapshot actual generated SQL for four tasks, run adapter parity fixtures and verify history export/rerun plus held-snapshot name and mapping edits; verify SQL discovery and an offline read-only external attachment guide without application registration.


1. **Four readable tasks** (R1, R7)
   **Given** the contract four-task fixtures and shared published discovery,
   **When** actual desktop generators and CLI copyable examples prepare SQL,
   **Then** snapshot assertions verify meaningful relations/columns, readable exact predicates and explicit projections without UUIDs, robot_<hex>, f_<id>, _hs_, catalog joins or SELECT *; the emitted SQL executes with legacy-equivalent oracle results.


2. **Explicit desktop actions** (R1, R7)
   **Given** selected catalog data and an edited SQL buffer,
   **When** a user selects data, chooses raw or analytical samples, prepares SQL or cancels replacement,
   **Then** selection alone never edits/runs SQL; the explicit action presents editable SQL with visible scope/order/limits, preserves exact raw source binding, protects edits and retains normal empty/error/cancel/Previous result behavior.


3. **Shared agents and packages** (R1, R7)
   **Given** repository and packaged skills for Claude Code and Codex,
   **When** installation/package checks and bounded headless workflow fixtures use discovery,
   **Then** both consumers use the same published bindings and four-task examples, list ambiguous candidates before exact selection, keep null/alignment/attribution guidance and report only executed results; no display-name-derived bindings or hidden context predicates appear.


4. **History and reports** (R1, R7)
   **Given** old ID SQL and new readable SQL executions plus existing report files,
   **When** history is read/exported and explicitly rerun, or a new report is created,
   **Then** history SQL remains byte-for-byte unchanged; rerun adds a linked execution using current inputs; existing records/files are untouched, report SQL/results retain precision/context and new files do not overwrite old ones.


5. **Concurrent consumers** (R5, R7)
   **Given** desktop/CLI discovery and held queries while another process edits names, mappings or imports,
   **When** queries continue and subsequent explicit runs execute,
   **Then** held results retain their original bindings/labels; fresh queries see committed changes; stale discovery errors offer refresh without silent substitution or widening.

6. **Direct-client discovery and instructions** (R8)
   **Given** the verified 3.13–3.16 publication, runtime and lifecycle contracts,
   **When** an analyst follows the packaged offline setup in a fresh native DuckDB process with Hawk Scope closed,
   **Then** read-only ATTACH exposes SQL discovery and both readable surfaces without application registration; exact catalog qualification, compatible extensions, no automatic migration, transaction freshness and offline maintenance limitations are documented and executable. Existing application discovery agrees with the durable SQL interface; external query limits/history are not falsely attributed to Hawk Scope.

## Boundaries

- Preserve the shared readable SQL contract and existing interpretation semantics, read-only SQL, explicit selection, exact-value encoding, limits and cancellation.
- No production change is authorized by this planning task. Native charts, saved workspace, cloud publication and custom SQL rewriting remain out of scope.

## References

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md, direct attachment and lifecycle guarantees.

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, full contract and task matrix.
- interpretation — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, existing semantic oracle and lifecycle.
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md and _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, current Catalog/SQL controls and edit protection.

## Notes

- Decision: 2026-11-16 - Refined and scheduled under the user request; implementation is a separate action.
- Risk: high because a readable name that resolves to the wrong data can silently change a conclusion. Beyond these criteria, independently review the name-to-identity and expected-row manifests before accepting the implementation.
- Verification: Follow the contract evidence policy: exact commands, tested source state, actual test counts and outputs; no zero-match pass or inferred human acceptance.

- Decision: 2026-11-16 - Unstarted consumer work now waits on 3.16 and includes direct-client documentation/discovery. Completed and active providers retain their original scope.
