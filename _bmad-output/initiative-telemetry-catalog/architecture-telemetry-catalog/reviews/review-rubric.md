# Architecture rubric review

Reviewed: 2026-11-09
Verdict: PASS with one low-severity organization improvement; no critical or high findings.
Scope: Initiative-level consistency contract, not a production persistence design or an approval of either storage candidate.

## Findings

### Low - Normative query/storage rules appear inside evidence prose

The final paragraph of Evidence and Remaining Validation contains enforceable requirements: optimization preserves forward-fill dependencies, robot schema and exact timestamp/identifier precision; a selected DuckLake backend reads committed catalog state; separate metadata needs explicit snapshot coordination. Those are useful safeguards, but their placement beside benchmark observations makes their contractual status less obvious to a downstream builder.

Suggested autofix: keep the benchmark observations here and move the normative sentences into AD-5/AD-6/AD-9 or explicitly label them as validation obligations governed by those ADs. No new decision or scope is needed. This is not a finalization blocker because the current language is already explicit.

## Rubric assessment

| Check | Assessment |
| --- | --- |
| Altitude and divergence points | Pass. Nine rules address the shared semantics likely to diverge across independently built features: interface/core boundary, robot identity, source preservation, alignment, sampling, snapshot consistency, knowledge, delivery sequencing and storage adoption. |
| Enforceability | Pass. Each AD has a testable rule and a specific divergence it prevents. AD-9 is an enforceable decision gate, not a selected backend. |
| Deferred choices | Pass for this altitude. Deferrals identify a revisit point before the owning implementation or dependent features proceed. They do not permit independently chosen query semantics or persistence mechanisms. Storage and query contracts remain prerequisites for production feature implementation. |
| Requirement coverage | Pass. R1-R22 are in frontmatter and the capability map. R15/R16 detailed format grouping is incorporated by explicit reference instead of duplicated incompletely. R9 naming and R11 framework choice remain visible outside new ADs. |
| Existing reality | Pass. bigdata is treated as reference, not inherited specification. GPUI remains experimental; the accepted egui direction is preserved. Raw plus sample-driven views are preserved while known alignment/continuity defects are not adopted. |
| Parent invariants | Not applicable. No parent architecture spine is inherited. Initiative requirements and accepted framework ADR govern this run. |
| Technology currency | The memlog records current official-doc checks for eframe/egui_plot and prior storage evidence. No unsupported version pin is asserted. Exact dependency pins and native build verification are explicitly gated to platform setup. The independent technology lens owns further source validation. |
| Operational/environmental breadth | Pass. Local deployment, Windows/Linux/macOS delivery, process coordination, backup/restore, upgrades, diagnostics, cleanup and later service/auth/provider work are either covered or explicitly deferred. Retained originals are correctly distinguished from backup. |
| Scope restraint | Pass. No backend is silently selected, no sync service is required for first release, no revision-management UI is introduced, and no notebook/terminal/Rerun integration is assumed. |
| Evidence status | Pass. Completed screening experiments are acknowledged, with unvalidated production/cross-platform work separated. The document does not require repeating completed work by default. |

## Handoff boundary

The spine can be finalized for initiative planning with storage still open. It must not be represented as authorization to begin production persistence implementation before the storage/shared-contract gate is resolved. This boundary is already explicit in AD-9 and Deferred.

No spine or initiative edits made by this review.
