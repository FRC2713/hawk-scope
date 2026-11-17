---
id: 11
type: story
title: "Refactor sweep"
parent: epic-trusted-analysis
after: [8, 9, 13, 14, 15, 16, 10]
refined: true
hitl: false
risk: medium
---

# Refactor sweep

## Description

Resolve cleanup recorded by the readable SQL feature reviews without adding omitted behavior or changing the published contract.

## Requirements

Verify: Account for each cleanup finding and run affected regressions with identical SQL and expected results.


1. **Accounted cleanup** (R7)
   **Given** the review findings and deferred cleanup from 3.8–3.10 and 3.13–3.16,
   **When** each finding is triaged and relevant cleanup is completed,
   **Then** the record accounts for fixed or explicitly deferred items; omitted functionality receives separate work rather than being hidden in this sweep.


2. **Unchanged contract** (R7)
   **Given** the last successful affected regression evidence,
   **When** cleanup changes shared behavior or callers,
   **Then** affected checks rerun with recorded commands/source/counts/results and unchanged SQL/row oracles; broader checks rerun only when evidence is stale or coverage uncertain.

## Boundaries

- Preserve the shared readable SQL contract and existing interpretation semantics, read-only SQL, explicit selection, exact-value encoding, limits and cancellation.
- No production change is authorized by this planning task. Native charts, saved workspace, cloud publication and custom SQL rewriting remain out of scope.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, full contract and task matrix.
- interpretation — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, existing semantic oracle and lifecycle.

## Notes

- Decision: 2026-11-16 - Refined and scheduled under the user request; implementation is a separate action.
- Risk: medium because cleanup touches shared query/discovery code; preserve existing behavior and review the diff against the contract.
- Verification: Follow the contract evidence policy: exact commands, tested source state, actual test counts and outputs; no zero-match pass or inferred human acceptance.

- Decision: 2026-11-16 - Cleanup also consumes direct-access feature reviews; lifecycle functionality remains in 3.13–3.16, never hidden in this sweep.
