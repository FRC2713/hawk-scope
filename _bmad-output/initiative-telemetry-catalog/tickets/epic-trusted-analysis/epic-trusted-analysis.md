---
type: epic
title: "Compare recordings with trustworthy interpretation"
parent: initiative-telemetry-catalog
covers: ["R4", "R7", "R8", "R17", "R21", "R22"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
after: []
refined: false
risk: high
---

# Compare recordings with trustworthy interpretation

## Description

Consumes epic-local-catalog catalog/publication/raw-query contracts; owns R4 engine interpretation and full R7/R21 semantics, shared mappings/alignment and analytical query APIs for epic-analysis-workspace.

## Outcome

An analyst can compare recordings with explicit signal identity, alignment and continuity.

## Done when

- Robot-isolated raw and analytical queries preserve attribution and resolve equivalent renames without semantic/unit/type conversion.
- Paired fixtures verify offsets, uncertainty, resets and safe continuity; candidate previews do not mutate metadata and stale apply is rejected.
- Concurrent desktop/CLI runs retain starting inputs while later queries observe committed changes.
- Deliver an installed comparison increment demonstrating two sessions across a rename and alignment correction.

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

## Notes

- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. This envelope is unrefined; no implementation has started.
- Decision: 2026-11-10 - Use the prior increment's shared contracts; retain a single ordered lane where stories touch common code.
- Open question: Set analytical ordering, source selection, provenance/staleness and continuity details before dependent views; validate alignment confidence thresholds using paired recordings.
- Planning: 7 story candidates are retained in the approved delivery plan; refine this epic before materializing executable entries. Cleanup-only sweep and integrated delivery checks remain in the sequence.
