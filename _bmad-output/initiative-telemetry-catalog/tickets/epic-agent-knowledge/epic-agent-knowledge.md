---
type: epic
title: "Answer questions with reusable sourced knowledge"
parent: initiative-telemetry-catalog
covers: ["R5", "R6", "R12", "R19", "R27"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
after: []
refined: false
risk: high
---

# Answer questions with reusable sourced knowledge

## Description

Consumes epic-analysis-workspace saved-analysis/execution APIs and all earlier CLI contracts; completes R5 for agent consumers and owns skills, scoped knowledge and read-only viewer. Delivers the integrated offline release.

## Outcome

An analyst can obtain evidenced agent answers and reuse sourced robot/season knowledge across conversations.

## Done when

- Both Claude Code and Codex answer general, match and robot questions using discovered data and executed queries without desktop handoff.
- A later conversation recalls scoped sourced knowledge, excludes inapplicable robot/season notes and preserves inferred/confirmed distinctions.
- On-demand desktop knowledge inspection is read-only and handles empty/filter/read-failure states; no permanent Advanced sidebar is required.
- Deliver installed packages/skills and demonstrate the current offline journeys plus the retained later-capability journeys in UX deferred scope on Windows, reusing verified earlier checks. Refine their presentation before implementation; the archived eight-flow shell is not binding. Verify Linux/macOS during release preparation; they do not block incremental development or epic handoffs.

## Boundaries

- Included: the parent requirements listed in covers, limited to the ownership portions stated in Description and the approved delivery plan.
- Shared contracts: use architecture AD-1 through AD-12 and the adopted UX; this epic does not independently choose incompatible storage/query/mutation semantics.
- Excluded: cloud publication, browser analysis sharing, in-app agent chat and production reuse of the GPUI prototype as the selected UI.
- Touch point: epic-analysis-workspace provides Saved-analysis/execution APIs plus stable offline CLI and query contracts; owned by that predecessor.

## References

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

## Notes

- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. This envelope is unrefined; no implementation has started.
- Decision: 2026-11-10 - Use the prior increment's shared contracts; retain a single ordered lane where stories touch common code.
- Open question: Set knowledge representation/applicability and agent-specific extensions to the existing CLI contract; define repeatable real-data questions for both agents.
- Planning: 6 story candidates are retained in the approved delivery plan; refine this epic before materializing executable entries. Cleanup-only sweep and integrated delivery checks remain in the sequence.
