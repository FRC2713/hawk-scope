> Historical and superseded on 2026-11-11. See [archive notice](README.md). This file does not define the current UI or current verification status.

# Validation Report - Hawk Scope

- **DESIGN.md:** [DESIGN.md](DESIGN.md)
- **EXPERIENCE.md:** [EXPERIENCE.md](EXPERIENCE.md)
- **Run at:** 2026-11-10T08:29:14-05:00

## Overall verdict

The draft pair faithfully captures the accepted simplified IDE composition, unrestricted catalog querying, saved SQL plus chart configuration, and offline local workflow. It is useful for planning but not yet a complete implementation contract: first-release alignment correction/preview has no delivery journey, and several core recovery and discovery interactions remain explicitly open. Required follow-on R23–R24 are correctly separated from first-release scope; provisional styling and unverified native behavior are not presented as approved.

Review: 2026-11-10. Selected lens: coverage and consistency only. Counts: **0 critical, 2 high, 5 medium, 2 low**. Findings are grouped by downstream decision rather than individual missing states.

## Category verdicts

- Flow: thin
- Token: strong
- Component: adequate
- State: thin
- Visual: adequate
- Bloat: strong
- Inheritance: adequate
- Shape: strong

## Findings by severity

### Critical (0)

None.

### High (2)

**Flow** - R17 has no actionable correction/overlay journey. Desktop warning-only is accepted, but the alternative delivery surface and user steps for correlation/manual adjustment and preview remain unresolved (EXPERIENCE.md:37, 152, 164; initiative Requirements R17). *Fix:* choose and describe the non-editor correction/preview workflow, including entry from an unknown-alignment result, preview, application and subsequent query behavior. Preserve the warning-only desktop decision; do not quietly defer this first-release requirement.

**State** - The state table names several load-bearing failures without deciding recovery: unreadable catalog/loading, save failure/concurrent edits, query cancellation/stale results, incompatible chart columns, and mapping conflict/edit/remove recovery (EXPERIENCE.md:77, 80, 83–88, 170–172). No shared cold-load/focus rule closes the remaining local surfaces; session/Analysis/history/CLI states rely on implication. *Fix:* settle one concise shared loading/focus/error baseline and specific retention/retry/cancel/conflict outcomes where data or edits are at stake. Keep accepted import and Save / Discard / Cancel behavior; do not mistake an “open” row for implementation guidance.

### Medium (5)

**Flow** - Existing flows skip required setup/reuse steps: Flow 1 starts by choosing an existing robot without the R2 creation path; Flow 2 mentions searchable history without opening/rerunning a historical execution; Flow 3 omits headless ingestion and later-conversation history/knowledge reuse (EXPERIENCE.md:105–132; initiative R2/R5/R14/R19). *Fix:* add compact branches or additional named flows that close these paths and explain their failure handoffs. Practice-name/tag edit timing can be resolved alongside import/setup.

**Flow** - R23–R24 have no named publisher/second-analyst/recipient journeys (EXPERIENCE.md:18, 152, 176; initiative R23–R24). This is an acknowledged **follow-on design gap, not an offline first-release blocker**. *Fix:* create a separately scoped follow-on UX contract before that implementation, retaining offline local inputs, analyst-local execution, explanatory context, interaction, copy/extend and explicit rerun/provenance guarantees.

**Component** - Execution history is a required IA surface but lacks a defined history entry/list composition and behavior beyond a search input and “search/rerun” (EXPERIENCE.md:30, 45–68; DESIGN.md:82–103; all six mocks' Execution history disclosure). A consumer cannot tell what identifies an execution, how its robot/session context appears, or whether opening creates a draft versus selecting saved work. *Fix:* define the history result/entry using existing components or add a paired row, including identity and open/rerun semantics. This is the component manifestation of the reuse-flow gap above, not a request for another analytics library.

**Visual** - The catalog's optional-query shortcut opens the already saved “Shooter velocity by session” document, while its footer says “Checkboxes set query scope.” This can revive the ambiguity the user rejected and imply editing an existing analysis instead of starting a prefilled draft (`.working/key-catalog.html:13`, action and mock-note; EXPERIENCE.md:35, 50, 58). *Fix:* describe the shortcut as creating an editable draft with SQL filters and point its illustration to that state; retain unrestricted catalog access.

**Inheritance** - Accepted practice naming/tags, explicitly saved named SQL/chart configuration and initial chart interactions remain absent or less specific in the initiative, while the UX requires them (EXPERIENCE.md:175; initiative R2/R13/R14). Flow titles are descriptive rather than a traceable requirement map. *Fix:* reconcile the accepted additions into the initiative and add compact requirement IDs to the relevant flows; retain the original requirement identifiers and avoid copying the full ticket into the spine.

### Low (2)

**Visual** - Catalog reference contains literal mojibake in its title, separators and window glyphs despite declaring UTF-8 (`.working/key-catalog.html:1,13`; e.g. `Â·`, `â€”`). Other mocks use readable Unicode/entities. *Fix:* normalize the affected strings without changing the accepted composition.

**Inheritance** - Accepted on-demand chart setup still calls its controls “Proposed” in Component Patterns; accepted knowledge entry is described as “hidden from the default workspace,” which could mean absent rather than present in collapsed Advanced (EXPERIENCE.md:61–62; IA:32; latest memlog decision). *Fix:* distinguish accepted placement from still-provisional control details, and use “inside collapsed Advanced” consistently.

## Post-review corrections

Corrected the catalog shortcut to open the new-query draft reference and clarified that selected sessions prefill editable SQL without restricting access. Normalized catalog encoding. Made chart setup and collapsed Advanced placement wording consistent with accepted decisions. These resolve the reference/wording findings; the linked mock does not simulate filter transfer. Remaining product decisions are unchanged. No rendered/native verification was performed.

## Reviewer files

- [review-rubric.md](review-rubric.md)
