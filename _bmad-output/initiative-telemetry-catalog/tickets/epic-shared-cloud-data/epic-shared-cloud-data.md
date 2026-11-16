---
type: epic
title: "Publish shared data for analyst-local queries"
parent: initiative-telemetry-catalog
covers: ["R23"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
after: []
refined: false
risk: high
---

# Publish shared data for analyst-local queries

## Description

Consumes verified offline core and stable identities; provides required shared sessions and analyst-local query access while preserving locally available offline work.

## Outcome

An analyst can query shared sessions locally from more than one analyst machine while retaining offline access to local inputs.

## Done when

- Two analyst machines discover and query the same published sessions with consistent interpretation.
- Locally available data remains queryable offline under the shared contract.
- Deliver and operate the agreed shared-data deployment with verified permissions, publication/recovery and merge-or-flag behavior.

## Boundaries

- Included: the parent requirements listed in covers, limited to the ownership portions stated in Description and the approved delivery plan.
- Shared contracts: use architecture AD-1 through AD-12 and the adopted UX; this epic does not independently choose incompatible storage/query/mutation semantics.
- Excluded: moving follow-on requirements into the offline first release or treating a candidate provider/notebook as adopted.
- Touch point: epic-agent-knowledge provides Verified offline core, stable identities and interpretation for later publication; owned by that predecessor.

- Touch point: epic-trusted-analysis supplies the readable SQL contract and 3.12 installed compatibility acceptance before cloud adaptation. Preserve stable published names when defining synchronization.

## References

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, inherited published names and compatibility.

## Notes

- Decision: 2026-11-16 - Readable SQL is the next offline increment; this follow-on waits on 3.12 as well as the Epic 5 handoff. Pin its consuming entries to 3.12 when this epic is sliced. No cloud implementation or provider choice is authorized.


- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. This envelope is unrefined; no implementation has started.
- Decision: 2026-11-10 - Use the prior increment's shared contracts; retain a single ordered lane where stories touch common code.
- Open question: Set analyst workload, shared publication authority, catalog/provider, access controls, local availability and offline reconciliation contract before implementation.
