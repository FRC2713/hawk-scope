> Historical and superseded on 2026-11-11. See [archive notice](README.md). This file does not define the current UI or current verification status.

# Spine Pair Review — Hawk Scope

## Overall verdict

The draft pair faithfully captures the accepted simplified IDE composition, unrestricted catalog querying, saved SQL plus chart configuration, and offline local workflow. It is useful for planning but not yet a complete implementation contract: first-release alignment correction/preview has no delivery journey, and several core recovery and discovery interactions remain explicitly open. Required follow-on R23–R24 are correctly separated from first-release scope; provisional styling and unverified native behavior are not presented as approved.

Review: 2026-11-10. Selected lens: coverage and consistency only. Counts: **0 critical, 2 high, 5 medium, 2 low**. Findings are grouped by downstream decision rather than individual missing states.

## 1. Flow coverage — thin

Checked all R1–R24 against the five named Will narratives in EXPERIENCE.md: each existing flow has numbered steps, a climax, and a failure paragraph. Flow 1 covers R1–R3/R15–R16/R20; Flow 2 covers R4/R13–R14/R21–R22; Flow 3 covers R5–R6/R12/R19; Flow 4 covers R7–R8; Flow 5 covers knowledge inspection under R19. R9–R11/R18 are cross-cutting identity, framework, desktop and platform constraints, not artificial standalone journeys. Some listed requirements receive only partial journey coverage.

### Findings

- **high** R17 has no actionable correction/overlay journey. Desktop warning-only is accepted, but the alternative delivery surface and user steps for correlation/manual adjustment and preview remain unresolved (EXPERIENCE.md:37, 152, 164; initiative Requirements R17). *Fix:* choose and describe the non-editor correction/preview workflow, including entry from an unknown-alignment result, preview, application and subsequent query behavior. Preserve the warning-only desktop decision; do not quietly defer this first-release requirement.
- **medium** Existing flows skip required setup/reuse steps: Flow 1 starts by choosing an existing robot without the R2 creation path; Flow 2 mentions searchable history without opening/rerunning a historical execution; Flow 3 omits headless ingestion and later-conversation history/knowledge reuse (EXPERIENCE.md:105–132; initiative R2/R5/R14/R19). *Fix:* add compact branches or additional named flows that close these paths and explain their failure handoffs. Practice-name/tag edit timing can be resolved alongside import/setup.
- **medium** R23–R24 have no named publisher/second-analyst/recipient journeys (EXPERIENCE.md:18, 152, 176; initiative R23–R24). This is an acknowledged **follow-on design gap, not an offline first-release blocker**. *Fix:* create a separately scoped follow-on UX contract before that implementation, retaining offline local inputs, analyst-local execution, explanatory context, interaction, copy/extend and explicit rerun/provenance guarantees.

## 2. Token completeness — strong

Checked all frontmatter token groups and brace references in both spines. All references resolve; all eleven color values are hex strings. Typography uses permitted semantic inheritance notes, spacing/radii are dimensions, and component references resolve through DESIGN.md. Load-bearing contrast targets and five calculated opaque pairs are stated (DESIGN.md:8–45, 56–64). Rendered focus/chart/opacity checks remain explicitly unverified; literal values remain assumptions. No missing-token finding.

## 3. Component coverage — adequate

The eighteen named rows match between DESIGN.md.Components and EXPERIENCE.md.Component Patterns, including Fields & mappings, Chart setup and Knowledge viewer. Ordinary buttons, inputs and disclosures inherit egui with product-specific rules; no need to duplicate the entire library.

### Findings

- **medium** Execution history is a required IA surface but lacks a defined history entry/list composition and behavior beyond a search input and “search/rerun” (EXPERIENCE.md:30, 45–68; DESIGN.md:82–103; all six mocks' Execution history disclosure). A consumer cannot tell what identifies an execution, how its robot/session context appears, or whether opening creates a draft versus selecting saved work. *Fix:* define the history result/entry using existing components or add a paired row, including identity and open/rerun semantics. This is the component manifestation of the reuse-flow gap above, not a request for another analytics library.

## 4. State coverage — thin

Walked Catalog, Session details, Import review/results, Analysis, Query, Execution history, Fields & mappings, Knowledge and external CLI. Offline operation, import duplicates/partial success/retry/cancel, dirty query close, unsupported formats and unknown alignment have useful contracts. No cloud sign-in or team-permission flow is required for this local release.

### Findings

- **high** The state table names several load-bearing failures without deciding recovery: unreadable catalog/loading, save failure/concurrent edits, query cancellation/stale results, incompatible chart columns, and mapping conflict/edit/remove recovery (EXPERIENCE.md:77, 80, 83–88, 170–172). No shared cold-load/focus rule closes the remaining local surfaces; session/Analysis/history/CLI states rely on implication. *Fix:* settle one concise shared loading/focus/error baseline and specific retention/retry/cancel/conflict outcomes where data or edits are at stake. Keep accepted import and Save / Discard / Cancel behavior; do not mistake an “open” row for implementation guidance.

## 5. Visual reference coverage — adequate

Inventory: `.working/key-catalog.html` (catalog/session), `key-import.html` (grouping preview), `key-query.html` (saved query/chart setup), `key-query-new.html` (new draft), `key-fields.html` (rename mapping), and `key-knowledge.html` (read-only advanced view). All six are linked inline with a purpose from the spines; local HTML links and the practice-robot fragment resolve. `imports/` is empty; no `mockups/` or `wireframes/` directory exists. No orphan visual reference. DESIGN.md:54 states spine precedence. Read all six bodies and their identical shared CSS; browser/native rendering was not part of this review.

### Findings

- **medium** The catalog's optional-query shortcut opens the already saved “Shooter velocity by session” document, while its footer says “Checkboxes set query scope.” This can revive the ambiguity the user rejected and imply editing an existing analysis instead of starting a prefilled draft (`.working/key-catalog.html:13`, action and mock-note; EXPERIENCE.md:35, 50, 58). *Fix:* describe the shortcut as creating an editable draft with SQL filters and point its illustration to that state; retain unrestricted catalog access.
- **low** Catalog reference contains literal mojibake in its title, separators and window glyphs despite declaring UTF-8 (`.working/key-catalog.html:1,13`; e.g. `Â·`, `â€”`). Other mocks use readable Unicode/entities. *Fix:* normalize the affected strings without changing the accepted composition.

## 6. Bloat & overspecification — strong

The pair is compact for its scope. Tables carry parallel rules; Will's constructed narratives are identified as drafts and tied to decisions. Repeated alignment/rename safeguards earn their place at the interaction and handoff boundaries. Provisional pixel tokens are isolated in DESIGN.md; mock window widths/breakpoints are not silently promoted. No substantive bloat finding.

## 7. Inheritance discipline — adequate

EXPERIENCE.md sources resolve to the initiative and memlog. Both spines consistently inherit egui/eframe and egui_plot, preserve robot-scoped rename semantics, distinguish saved analyses from execution history, and retain full-catalog agent access. No unresolved token or component-name mismatch. Accepted Advanced/knowledge and on-demand chart composition is supported by the latest memlog decision; literals and recovery proposals remain separate.

### Findings

- **medium** Accepted practice naming/tags, explicitly saved named SQL/chart configuration and initial chart interactions remain absent or less specific in the initiative, while the UX requires them (EXPERIENCE.md:175; initiative R2/R13/R14). Flow titles are descriptive rather than a traceable requirement map. *Fix:* reconcile the accepted additions into the initiative and add compact requirement IDs to the relevant flows; retain the original requirement identifiers and avoid copying the full ticket into the spine.
- **low** Accepted on-demand chart setup still calls its controls “Proposed” in Component Patterns; accepted knowledge entry is described as “hidden from the default workspace,” which could mean absent rather than present in collapsed Advanced (EXPERIENCE.md:61–62; IA:32; latest memlog decision). *Fix:* distinguish accepted placement from still-provisional control details, and use “inside collapsed Advanced” consistently.

## 8. Shape fit — strong

DESIGN.md has all eight canonical sections in order. EXPERIENCE.md includes all required defaults plus justified Inspiration & Anti-patterns and Responsive & Platform sections. Telemetry Interpretation is a useful cross-surface invariant section; Open Decisions and Handoff makes incompleteness explicit. Draft status is appropriate. No shape finding.

## Mechanical notes

- Spines and source paths resolve; no Mermaid diagrams to validate.
- All eighteen paired component names match exactly. Semantic typography inheritance is allowed by the local spec/examples.
- Every existing flow has a named protagonist, steps, climax and failure text; completeness issues are grouped above rather than counting each requirement as a separate defect.
- Six mock CSS blocks are identical. Mutating controls are disabled illustrative controls, not missing production implementations. The mocks do not verify hover/zoom/pan behavior or native cross-platform rendering.
- Review evidence: full current initiative, memlog, both spines, six HTML references, local design spec, all three design examples and both experience examples. No additional accessibility or failure-case reviewer lens was run.
