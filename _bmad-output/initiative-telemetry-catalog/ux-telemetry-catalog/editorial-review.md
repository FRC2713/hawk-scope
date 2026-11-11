# UX documentation review - 2026-11-11

These documents help implementers build the approved compact desktop behavior while preserving shared core rules and later product requirements. DESIGN.md is a visual reference; EXPERIENCE.md is a behavior reference with short linear journeys. The structure/prose standards were applied by the document author, with parent cross-review of both spines; this is not an independent native validation report.

## Structure and prose

Word-metrics baseline: DESIGN.md 818 words; EXPERIENCE.md 1,958 words before the explicit initial-selection clarification. No reduction target was requested. The compact replacement already removes the old palette, shell and future-workflow detail from current implementation scope.

| Pass | Original text or section | Disposition / revision | Effect |
|---|---|---|---|
| structure | DESIGN.md Layout & Spacing (150 words) and Components (237 words) | PRESERVE the layout overview and paired component table. | They serve composition and widget-level lookup; removing either would reduce implementation clarity. Zero words removed. |
| structure | EXPERIENCE.md Component Patterns (497 words), State Patterns (395 words) and four flows (380 words) | PRESERVE separate normal behavior, recovery states and end-to-end walkthroughs. | Failure states and query authority are load-bearing requirements. Zero words removed. |
| prose | “hidden/removed selection is explicit rather than silently reassigned” | “If later filtering/removal hides the selected session, clear the inspector and request selection rather than silently selecting another.” Initial load may select the first session. | Parent cross-review exposed the missing initialization distinction; the smallest explicit correction resolves it. |

No other structure/prose finding required a change. Technical names, concise action labels and requirement names remain intentional. Mechanical and semantic coverage are checked separately below.

## Coverage and link checks

Checks executed on 2026-11-11:

- Parsed frontmatter and confirmed canonical section order. All six referenced inherited tokens resolve; no custom color token lacks a value.
- Matched all 13 component names between visual and behavioral tables. Standard egui widget mappings were added after the baseline word count and checked against the implementation owner's composition.
- All nine Story 2.1 requirement names appear in four named Will journeys with numbered steps, climax and failure paths. Core enforcement/publication obligations are references, not UI substitutes for integration tests.
- Walked all seven IA surfaces against applicable cold-load, empty, focus, invalid, error, offline and recovery states. Import/robot/query cancellation, duplicate/publication outcomes, stale results and exact values have explicit rules.
- Checked 55 Markdown/HTML files and 466 local link/source targets across the UX workspace, affected active requirements/architecture/delivery documents and four historical architecture UX reviews: no missing paths or HTML anchors. Repository-root source references were resolved from the project root; ordinary links from their file.
- Verified all 11 promoted mocks, 11 working HTML drafts and the historical HTML validation report carry visible superseded notices. No active visual reference was orphaned; all current surfaces are deliberately spine-only.
- Scoped `git diff --check` passed. Git reports normal repository LF-to-CRLF conversion notices; no whitespace defect was reported.

No unresolved document finding remains. Native behavior and final implementation verification are outside these checks.

## Scope of cross-review

The parent reviewed DESIGN.md, EXPERIENCE.md and deferred-scope.md and confirmed the small inherited-widget contract. Parent findings on subsequent session selection and zero-row column headers are retained in EXPERIENCE.md. The implementation owner reports corresponding changes and hides redundant single-source columns while retaining source identity in field inspection; native verification is separate.

This review does not establish runtime behavior, visual contrast or accessibility conformance. Native evidence remains in the implementation plan.
