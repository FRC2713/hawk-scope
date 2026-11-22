---
id: 12
type: story
title: "Verify and deliver readable SQL"
parent: epic-trusted-analysis
covers: [R1, R2, R3, R4, R5, R6, R7, R8]
after: [11, 7, 17]
refined: true
hitl: true
risk: high
---

# Verify and deliver readable SQL

## Description

Package the additive readable interface and verify the installed Windows desktop, CLI and both agents. Verify fresh external DuckDB attachment and the lifecycle evidence. A person performs readability and installed acceptance; preserve the separate 3.7 gate.

## Requirements

Verify: On an installed Windows build a person completes all four tasks in desktop/CLI and fresh conversations in both agents, checks readability and oracle results, and records build identity and evidence; a separate native DuckDB process discovers and queries both durable surfaces without application registration, with current-format relocated restore and reader-safety evidence complete.


1. **Installed four-task journey** (R1, R2, R3, R4, R6, R7)
   **Given** a packaged Windows build and small known-result fixtures,
   **When** a person prepares, copies, edits and runs all four contract tasks in desktop and CLI,
   **Then** rendered/copied SQL meets the text rubric and results match exact independent oracles; record tester, date, package/source identity, SQL, outputs and pass/fail per task.


2. **Independent readability** (R7)
   **Given** a reviewer unfamiliar with fixture IDs and the SQL/discovery visible to a user,
   **When** the reviewer identifies the selected robot, sessions, signal and raw-versus-carried meaning,
   **Then** their recorded answers are correct without opaque-ID translation; any failures are fixed and the affected journey is repeated.


3. **Both installed agents** (R1, R7)
   **Given** fresh Claude Code and Codex conversations with packaged skills and desktop closed,
   **When** each agent discovers and completes the four bounded tasks including ambiguous labels and history reuse,
   **Then** executed SQL and answers match published bindings and oracle results; record transcripts and exact package/source identity, with no invented execution or desktop selection requirement.


4. **Compatibility and release evidence** (R5, R7)
   **Given** current-format query history plus the feature verification records and separately pending 3.7 acceptance,
   **When** the increment is reviewed for delivery,
   **Then** readable SQL discovery and exact history preservation, snapshots, recovery and performance records pass; 3.7 person-performed acceptance is explicitly reconciled by its owner rather than inferred from research or 5.6 closure; Windows evidence is recorded and Linux/macOS release checks remain honestly deferred.

5. **Installed independent DuckDB access** (R8)
   **Given** a packaged Windows library with verified compatible external engine/extensions and no Hawk Scope process running,
   **When** a person follows the read-only attach instructions in a fresh native client, enumerates views/columns and runs raw and analytical task SQL,
   **Then** results match the independent oracle without Hawk Scope libraries, registration or bootstrap DDL. Record versions, SQL, output and tester; repeat fresh attachment after restoring the current-format archive to a new location. Publication-failure, external-reader maintenance and repair evidence from 3.13–3.16 must pass before delivery; do not infer it from earlier cooperative-reader tests.

## Boundaries

- Preserve the shared readable SQL contract and existing interpretation semantics, read-only SQL, explicit selection, exact-value encoding, limits and cancellation.
- No production change is authorized by this planning task. Native charts, saved workspace, cloud publication and custom SQL rewriting remain out of scope.

## References

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md, runtime and full lifecycle acceptance.

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, full contract and task matrix.
- interpretation — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, existing semantic oracle and lifecycle.
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md and _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, current Catalog/SQL controls and edit protection.

## Notes

- Decision: 2026-11-16 - Refined and scheduled under the user request; implementation is a separate action.
- Risk: high because a readable name that resolves to the wrong data can silently change a conclusion. Beyond these criteria, independently review the name-to-identity and expected-row manifests before accepting the implementation.
- Verification: Follow the contract evidence policy: exact commands, tested source state, actual test counts and outputs; no zero-match pass or inferred human acceptance.

- Decision: 2026-11-16 - Extend unstarted installed acceptance to direct read-only external clients; preserve 3.7 and all Epic 5 completion records.
- Decision: 2026-11-22 - Human acceptance waits for 3.17, which replaces the filled `signals` views. Test the epoch views and `signals` macro under the contracts that 3.17 amends.
