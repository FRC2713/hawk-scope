---
type: epic
title: "Save and reuse local analyses"
parent: initiative-telemetry-catalog
covers: ["R4", "R10", "R13", "R26", "R29"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
after: []
refined: false
risk: high
---

# Save and reuse local analyses

## Description

Deferred native chart editor and saved SQL/chart workspace. R4/R10 cover only future workspace composition and R29 only its future save controls. Existing SQL and active recovery remain required; execution history and shared execution contracts move to Epic 5. No Epic 4 completion gates the active release.

## Outcome

An analyst can save, inspect and rerun local analyses without losing edits or confusing historical results.

## Requirements

- R1 (parent R4): Deferred workspace extension only; existing direct desktop SQL and contributing context remain active in Epics 3 and 5.
- R2 (parent R10): Deferred workspace composition uses standard egui and explicit editable SQL with no hidden selection scope; current Catalog/SQL stays supported.
- R3 (parent R13): Deferred: native line/scatter/bar, hover, zoom/pan, series toggles, labels/context, saved restoration and fresh table fallback with explicit configuration repair.
- R4 (parent R14): Transferred to Epic 5 R4 on 2026-11-14; ID reserved here for traceability, not an Epic 4 deliverable or prerequisite. All search, identity, time/outcome/context and explicit reuse semantics remain active there.
- R5 (parent R26): Deferred: explicitly save named SQL/chart configuration, dirty indicators, Save/Discard/Cancel, restart restoration and fresh rerun; no automatic execution/filter widening or save on run.
- R6 (parent R29): Deferred only for future saved-workspace controls: retain edits on failed/conflicting saves and reject silent overwrite, with retry or Save a copy. Existing SQL, cancellation, previous-result labels, shared mutation safety and new history/report/knowledge recovery are active in Epic 5 R7.

## Constraints

Deferred implementation inherits shared core/query/mutation contracts and egui/egui_plot. Native chart and saved-analysis schemas are not prerequisites for Epic 5. History and knowledge stay in the local DuckLake catalog; general HTML reports are user-managed files outside that catalog. Windows-first verification remains binding.

## Done when

These are reactivation checks, not this increment's release gates.

- Deliver native line/scatter/bar charts with exact-value comparisons, labels, interactions and incompatible-column table fallback.
- Save SQL/chart configuration, restart, reopen without execution and explicitly rerun without mutating the saved definition.
- Reject stale or failed saves while retaining edits and offering explicit recovery including Save a copy; exercise Windows focus/keyboard and installed delivery.
- Consume Epic 5 execution history without creating a second history implementation; verify compatibility on reactivation.

## Boundaries

- Included: the parent requirements listed in covers, limited to the ownership portions stated in Description and the approved delivery plan.
- Shared contracts: use architecture AD-1 through AD-12 and the adopted UX; this epic does not independently choose incompatible storage/query/mutation semantics.
- Excluded: cloud publication, browser analysis sharing, in-app agent chat and production reuse of the GPUI prototype as the selected UI.
- Touch point: Epic 3 provides shared interpretation/query APIs; Epic 5 provides execution history and active recovery. On reactivation consume both without duplicating history; no active consumer waits on this epic.

## References

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

## Notes

- Decision: 2026-11-14 - Approved agent-first replan: defer native charts and saved SQL/chart workspace in Epic 4, preserve their IDs and requirements, and remove Epic 4 from the active release dependency chain. Epic 5 consumes verified Epic 3 query contracts and owns both agent skills, ordinary self-contained HTML reports, searchable execution history and active recovery obligations; sourced knowledge follows the first working query/report path. Epics 6 and 7 remain cloud and browser-sharing follow-ons. No implementation is authorized.
- Decision: 2026-11-14 - This deferral supersedes the workspace presentation assumption and seven-candidate refinement proposal below. No executable stories or plans exist, and the attempted 4.1 lookup performed no implementation. Preserve candidate IDs 4.1-4.7 in the delivery plan; no ticket is dropped or marked complete.

- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. This envelope is unrefined; no implementation has started.
- Decision: 2026-11-10 - Use the prior increment's shared contracts; retain a single ordered lane where stories touch common code.
- Planning: Candidate IDs 4.1-4.7 are historical and retained; native workspace candidates are deferred and history/active recovery moved to Epic 5. No executable entries are planned now.

- Historical assumption (superseded 2026-11-14): Proposed presentation: one SQL working draft with Open analysis and History controls opening standard egui windows; protect edits before replacement. Awaiting the user's workspace preference.
- Open question: On reactivation, settle saved-analysis schema/configuration APIs and presentation against Epic 5 history; execution lifecycle and search now belong to Epic 5.
- Open question: Before chart implementation, define compatible axis/series types, null/nonfinite and continuity handling, and measured render limits against bounded query results; preserve exact table values and disclose limits.

- Historical proposal (superseded by agent-first replan): 2026-11-14 - Retain the seven delivery-plan candidates in order: workspace with minimal saved SQL/execution persistence; charts; full explicit saving; history; recovery; cleanup-only sweep; installed offline verification. First-write safety is part of the opening story, not postponed to the recovery story. Executable entries await separate planning.
- Code evidence: src/desktop.rs and src/desktop/query_ui.rs already provide one query buffer, exact-value inspection, cancellation and previous-result/change labels; extend these behaviors. src/core/query.rs bounds returned rows/bytes and preserves typed values; chart conversion must respect those representations. src/core/mappings.rs demonstrates revision-checked mutation; saved analyses need the same no-overwrite behavior.
- Historical review (superseded by agent-first replan): 2026-11-14 - Refinement draft awaiting workspace choice and approval; refined remains false. No implementation or story entries created.
