---
title: UX requirements outside the current desktop slice
status: deferred
updated: 2026-11-11
---

# Deferred UX scope

The current [DESIGN.md](DESIGN.md) and [EXPERIENCE.md](EXPERIENCE.md) cover Story 2.1 and its desktop correction. The following product requirements remain in the [initiative](../initiative-telemetry-catalog.md) and [delivery plan](../delivery-plan/implementation-plan.md). Deferral here means later implementation, not cancellation. Their earlier sidebar/tab placement is superseded; refine presentation against the small egui tool when each capability is implemented.

| Capability / owner | Retained behavior |
|---|---|
| Hoot and mixed batches: stories 2.3, 2.5; R1, R15, R28 | Preserve native run/folder/multi-bus identity and separate replays; no WPILog prerequisite. Review complete grouping before commitment, expose ambiguous create/attach choices, distinguish ready/excluded files. Per-file outcomes, retry, cancellation and storage failure retain committed successes. Cross-robot duplicates require explicit resolution without silent reassignment. Robot creation returns to preserved intake. |
| Practice metadata and managed storage: story 2.6; R25, R30 | Rename/tag practice sessions after import, search names/tags, retain stable identity/provenance; no competition edits. Show actual managed size and folder/path actions, including copy/retry if the browser cannot open. Current retained-original size must not be presented as total disk usage. |
| Regeneration, backup and maintenance: stories 2.7-2.9; R20 | Regenerate from retained originals; restore consistent library records/bytes; preserve live readers and originals during cleanup. Existing operational architecture remains authoritative. |
| Robot-scoped field mappings: epic 3; R7, R8 | Desktop and CLI share rename mappings, with source/type/unit/session evidence. Meaning/unit/type changes stay distinct. Reject incompatible mappings, ambiguous targets and cycles; retain edits on stale conflict. Confirm removal of the identified mapping and affected scope; source bytes remain. |
| Alignment and analytical views: epic 3; R17, R22 | Preserve raw time, recording/reset identity, method and measured uncertainty or unknown. Desktop shows actual status/warnings; correction stays through CLI/agents with an offline before/after report and explicit stale-checked apply. Correlation/manual candidates do not become measured confidence. Preview mutates nothing; no carry-forward across unestablished continuity. |
| Charts: epic 4; R13 | Line/scatter/bar, hover values, zoom/pan and series toggles, with robot/session labels and table fallback. Retain incompatible chart configuration for explicit repair; never substitute columns or previous results. Use egui_plot when this story arrives. |
| Saved analyses: epic 4; R26 | Explicitly save named SQL plus chart type/axes/series. Running does not overwrite saved configuration. Preserve dirty state and Save/Discard/Cancel behavior for actual saved-analysis edits, including failed/conflicting saves and Save a copy. No auto-execution/filter expansion on import. This does not require multiple temporary tabs now. |
| Execution history: epic 4; R14 | Search SQL/query name and robot/session context. Show execution time, outcome, duration and context. Open as draft copies without running; Rerun uses current inputs and creates a new record without mutating the original or saved analysis. Chart setup comes from that execution only if recorded. History promises neither stored rows nor identical reruns. It stays distinct from saved analyses; sidebar placement is not prescribed. |
| Knowledge and agent skills: epic 5; R5, R6, R19, R27 | Claude Code/Codex discover/import/query headlessly and reuse scoped sourced knowledge across conversations. Keep inference distinct from confirmed fact and reject inapplicable scope. Desktop inspection is read-only and on demand, with loading/empty/filter/error states. A permanent Advanced navigation section is not required. |
| Shared cloud data and browser analysis: epics 6, 7; R23, R24 | Required follow-on: shared sessions with analyst-local query execution and offline local inputs; browser recipient can read/interact/copy/extend with context and explicit rerun/provenance guarantees. Dedicated access, sync and recipient UX remains to be designed. |

The former eight offline journeys are retained as [historical intent](archive/2026-11-10-ide/EXPERIENCE.md), not current screen contracts. Their domain behavior is retained above and in owning requirements. Earlier REVLOG examples are historical only: all REV support is deferred indefinitely. AdvantageScope handoff, notebooks, embedded terminals and arbitrary agent-authored UI remain candidates, not new commitments.

All later work inherits SQL-only data selection, exact values, explicit outcomes, query-start consistency, offline core/CLI parity and preservation of committed data. Development verification remains Windows-first; Linux/macOS checks are release preparation.
