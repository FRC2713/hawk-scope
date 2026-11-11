---
name: Hawk Scope
description: Simplified dark desktop IDE for robot telemetry and analysis.
status: final
updated: 2026-11-10
ui-system: egui/eframe with egui_plot
token-status: provisional-mock-derived
colors:
  surface: '#15171B'
  panel: '#1B1E23'
  sidebar: '#191C21'
  text: '#E6E8EC'
  text-secondary: '#A4ADB9'
  border: '#343940'
  accent: '#A8C5F4'
  on-accent: '#111C2B'
  selected: '#2B3A50'
  attention: '#EDC17C'
  error: '#E8A2A2'
typography:
  body:
    note: Inherit egui proportional text; mock uses system sans-serif.
  code:
    note: Inherit egui monospace text; mock uses system monospace.
  heading:
    note: Inherit egui heading role; modest hierarchy.
rounded:
  control: 4px
  group: 6px
spacing:
  compact: 8px
  row: 12px
  section: 24px
  workspace: 32px
components:
  explorer:
    background: '{colors.sidebar}'
  document-tab:
    active-indicator: '{colors.accent}'
  action:
    background: '{colors.accent}'
    foreground: '{colors.on-accent}'
  import-group:
    background: '{colors.panel}'
    radius: '{rounded.group}'
---

> Historical and superseded on 2026-11-11. See [archive notice](README.md). This file does not define the current UI or current verification status.

## Brand & Style

Hawk Scope feels like a modern IDE made simpler: consistent navigation, identifiable working documents, restrained density, and details revealed when needed. Dark mode is sufficient for the initial design. The accepted layout supports practice, home analysis, and event-pit work.

Inherit egui widgets and egui_plot charts. This spine defines the product-specific composition and proposed overrides. **[ASSUMPTION] All literal tokens above are provisional values from the mockups, not individually approved design decisions.** Unspecified states inherit egui defaults pending native review.

[EXPERIENCE.md](EXPERIENCE.md) owns behavior. These two spines take precedence over mocks where they conflict; an unresolved decision is not approved merely because a mock illustrates it.

## Colors

Use `{colors.surface}` for the working document, `{colors.sidebar}` for the explorer, and `{colors.panel}` for bounded details. `{colors.selected}` identifies the current item; `{colors.accent}` reinforces the active document and primary action. Text uses `{colors.text}` and `{colors.text-secondary}`. Attention and error colors always accompany status words.

**[ASSUMPTION] Contrast targets:** normal text at least 4.5:1; large text and meaningful controls/focus boundaries at least 3:1 against their rendered background. Decorative dividers must not be the only indication of an actionable boundary. Calculated opaque token pairs: body/surface 14.63:1, secondary/panel 7.37:1, primary-action text/background 9.76:1, text/selected 9.39:1, attention/panel 9.96:1. These checks do not verify rendered opacity, chart series, focus states, or native widget accessibility.

## Typography

Use `{typography.body}` for navigation, names, and metadata; `{typography.code}` for SQL, fields, filenames, and paths. `{typography.heading}` identifies the active document without dominating it. Final fonts, sizes, scaling, and minimum text size remain open. Tiny HTML review annotations are not application requirements.

## Layout & Spacing

Accepted shell: left sidebar split into independently collapsible **Catalog** and **Analysis**, main area with named document tabs, and compact storage summary. Catalog exposes robot → event → match and practice sessions. Analysis holds saved named queries. History is an independent sidebar entry outside Analysis and opens a named document tab. Advanced starts collapsed and contains the read-only Knowledge entry.

Use `{spacing.compact}` within related controls, `{spacing.row}` between rows, and `{spacing.section}` between tasks. Import review separates **Needs your decision**, **Ready to import**, and **Excluded**. Ready sessions show one summary each, with files and metadata collapsed.

Sidebar dimensions, splitters, persistence, minimum window size, and overflow remain open. Mock widths are illustrative. References: [catalog](mockups/key-catalog.html), [import hierarchy](mockups/key-import.html), [named query](mockups/key-query.html), [new query](mockups/key-query-new.html).

## Elevation & Depth

**[ASSUMPTION]** Prefer tone, spacing, and separators over shadows. The simulated HTML window shadow is presentation scaffolding. The focused Create robot form retains the pending import visibly behind it; dialog widget styling inherits egui. Its mock shadow and dimensions remain illustrative.

## Shapes

**[ASSUMPTION]** `{rounded.control}` for controls and `{rounded.group}` for import groups and details. Rectangular tabs and aligned rows maintain the IDE character; final styling inherits egui unless draft overrides are accepted.

## Components

| Component | Visual contract |
|---|---|
| Explorer section | Distinct Catalog/Analysis headers, disclosure indicators, consistent indentation. |
| Catalog item | Robot/season and session name primary; source types and practice tags secondary. |
| Analysis item | Saved query name and SQL type; current item uses `{colors.selected}`. |
| Document tab | Readable identity and `{components.document-tab.active-indicator}`; avoid anonymous “Query” labels. |
| Action | egui button baseline, explicit verb, primary colors from `{components.action.background}` and `{components.action.foreground}`. |
| Search/input | egui baseline with associated label; placeholder supplements meaning. Robot creation groups name, season and optional team number in a focused form over the preserved import. |
| Disclosure | Consistent indicator; meaningful summary when collapsed. |
| Session details | Labeled metadata, source formats, practice name/tags, and compact alignment status. |
| Import group | `{components.import-group.background}` and `{components.import-group.radius}`; destination, log count, formats, and status in summary. |
| Status message | Plain status text; attention/error styling subordinate to the explanation. Import results pair summary counts with per-file outcomes; recovery messages sit beside retained work. |
| SQL editor | Monospace content, named document, associated run/save controls; syntax colors provisional. |
| Field/help panel | Robot identity, field name/type/units when known; secondary to editor. |
| Fields & mappings | Named robot-specific tab; aligned old/new field rows, types, units, and affected sessions. [Visual reference](mockups/key-fields.html). |
| Chart setup | Compact, on-demand controls for chart type, axes, and series beside the query's results. Reuse input styling. [Visual reference](mockups/key-query.html). |
| Knowledge viewer | Secondary named tab; readable note with source, applicability, and inferred/confirmed labels. [Visual reference](mockups/key-knowledge.html). |
| Result table | Clear headers and contributing robot/session context. |
| Chart | egui_plot baseline; readable axes/units and distinguishable series. Line, scatter, and bar types share labeling conventions; series palette remains provisional. |
| Storage summary | Compact total size and explicit folder action. |
| History entry | Compact rows with query identity/SQL excerpt primary, timestamp/outcome/context secondary; selected execution details use existing panels. [History reference](mockups/key-history.html). |
| Alignment preview | Offline HTML using the same color and typography roles, paired before/after overlays, visible units, recording identity, gaps/reset boundaries, offset and uncertainty. Clearly label Candidate / Not applied; evidence follows the plots. Browser report rather than a new desktop editor; illustrative [report layout](mockups/key-alignment.html). |

Additional references: [focused robot creation](mockups/key-robot-create.html), [per-file import outcomes](mockups/key-import-results.html), and [separate recovery states](mockups/key-recovery.html) reuse the action, input, status and document components above.

## Do's and Don'ts

| Do | Don't |
|---|---|
| Distinguish navigation, actions, and disclosures consistently. | Reuse bare labels for unrelated menu/popup/navigation behavior. |
| Keep query identity visible. | Show an anonymous editor with unclear origin. |
| Show grouping summaries before file details. | Expand all files, warnings, and edit controls at once. |
| Keep saved analyses separate from exploratory history. | Add every execution to Analysis. |
| Keep source and uncertainty labels explicit. | Imply synchronization through shared grouping or color. |
