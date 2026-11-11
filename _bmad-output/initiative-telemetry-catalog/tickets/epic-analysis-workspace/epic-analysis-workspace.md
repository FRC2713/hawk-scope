---
type: epic
title: "Save and reuse local analyses"
parent: initiative-telemetry-catalog
covers: ["R4", "R10", "R13", "R14", "R26", "R29"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
after: []
refined: false
risk: high
---

# Save and reuse local analyses

## Description

Consumes epic-trusted-analysis interpretation/query APIs; owns R4/R10 workspace portion, saved-analysis/execution APIs, charts/history and full R29 workspace recovery for epic-agent-knowledge.

## Outcome

An analyst can save, inspect and rerun local analyses without losing edits or confusing historical results.

## Done when

- Identifiable editable SQL queries all catalog data; selection only prefills editable filters. Extend the current compact Catalog/SQL design when this epic is refined; named temporary tabs and the former explorer shell are not required.
- Explicitly saved SQL/chart configuration persists; line/scatter/bar and required interactions match current rows with repair on incompatible results.
- History remains distinct from saved analyses and supports search, Open as new draft and explicit rerun without altering original executions or saved analyses. Its navigation placement is refined with this epic.
- Deliver the installed offline workspace and verify save conflicts, cancellation, stale-result labels and native keyboard/scaling behavior.

## Boundaries

- Included: the parent requirements listed in covers, limited to the ownership portions stated in Description and the approved delivery plan.
- Shared contracts: use architecture AD-1 through AD-12 and the adopted UX; this epic does not independently choose incompatible storage/query/mutation semantics.
- Excluded: cloud publication, browser analysis sharing, in-app agent chat and production reuse of the GPUI prototype as the selected UI.
- Touch point: epic-trusted-analysis provides Shared robot interpretation, mapping/alignment and analytical query APIs; owned by that predecessor.

## References

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

## Notes

- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. This envelope is unrefined; no implementation has started.
- Decision: 2026-11-10 - Use the prior increment's shared contracts; retain a single ordered lane where stories touch common code.
- Open question: Refine query/saved-analysis/execution schema and result transfer limits against the shared contracts; validate native scaling, keyboard/focus and chart interactions.
- Planning: 7 story candidates are retained in the approved delivery plan; refine this epic before materializing executable entries. Cleanup-only sweep and integrated delivery checks remain in the sequence.
