---
name: Hawk Scope
description: A compact native telemetry catalog and SQL tool built directly from egui components.
status: final
updated: 2026-11-11
scope: Story 2.1 desktop simplification
ui-system: egui/eframe 0.37 with egui_extras tables
colors: {}
typography:
  body:
    note: Inherit egui TextStyle::Body and Button; names and ordinary labels use proportional text.
  code:
    note: Inherit egui TextStyle::Monospace for SQL, field paths, exact values and technical identifiers.
  heading:
    note: Inherit egui TextStyle::Heading sparingly for the selected session or dialog title.
rounded: {}
spacing:
  inherited:
    note: Inherit egui Spacing for controls, rows, margins and separators; no product spacing scale.
components:
  selection:
    note: Inherit egui selected and focused widget visuals; selection and keyboard focus remain distinct.
  status:
    note: Use normal status text and egui warning/error visuals; color never carries the state alone.
---

## Brand & Style

Hawk Scope is a small desktop tool for importing logs, finding sessions, inspecting fields and running SQL. Use egui/eframe widgets directly. Names and data lead; decoration and instructions do not compete with them. The native title bar carries the application name.

This 2026-11-11 revision supersedes the former IDE composition and provisional palette. [EXPERIENCE.md](EXPERIENCE.md) owns behavior. These two spines take precedence over visual references; [archived designs](archive/2026-11-10-ide/README.md) are historical evidence, not implementation contracts. Future capabilities remain in [deferred scope](deferred-scope.md).

## Colors

Inherit egui visuals, including normal, disabled, hovered, selected, focused, warning and error states. There are no custom color overrides. Dark mode remains acceptable; a new theme system is not required. Check rendered text and focus contrast on Windows; default widgets alone are not a conformance claim.

## Typography

Use {typography.body} for readable names and controls and {typography.code} where exact spelling matters. Use {typography.heading} once per meaningful context. Avoid all-caps eyebrows, repeated breadcrumbs, giant counters and a second application header. Essential metadata uses ordinary readable text, not tiny annotations.

## Layout & Spacing

Use {spacing.inherited}. A compact top row contains fixed **Catalog** and **SQL** selectors, **Import log...**, and a secondary menu. No closable document tabs, global explorer sections, Analysis section, decorative cards or permanent storage footer.

Compose the window with standard `Panel` and `CentralPanel`, resizable boundaries and local `ScrollArea`s. No custom docking or navigation framework is needed.

Catalog has a resizable robot/season -> session tree and an adjacent inspector. Search and Refresh sit above the tree; there is no separate robot filter or session table. Robot branches use ordinary disclosure arrows and readable names. Session leaves show compact event or practice context. The inspector shows the selected session and searchable fields; source metadata and field technical information expand in place.

SQL uses the available width: editor above results, separated by a resizable boundary. Column headers remain visible while rows scroll; wide results scroll horizontally. Import uses a compact nonmodal window. The robot form appears within it rather than opening another window.

At reduced window sizes, preserve access through resizable panes and local scrolling. Do not shrink text to make all content fit. Dimensions are implementation choices verified in the native app; there is no web breakpoint contract.

## Elevation & Depth

Use ordinary panels and separators. Inherit egui window frames and modal backdrops. Do not add shadows or boxed groups merely to decorate summaries.

## Shapes

Inherit widget rounding, strokes and padding. No custom tab underline, badge style or primary-button paint scheme.

## Components

| Component | Visual contract | Standard component |
|---|---|---|
| View controls | One row; {components.selection} identifies Catalog or SQL. | Selectable controls, Button, menu |
| Session browser | Robot/season branches with plain selectable session leaves and compact event context; search above. No framed button per entry. | CollapsingHeader, Label, ScrollArea, TextEdit |
| Session inspector | One session heading and compact context; secondary metadata disclosed. | Label, CollapsingHeader, ScrollArea |
| Field browser | Plain Name/Type cells; source disambiguation where needed and a selected-row highlight. No embedded action button per name. | TableBuilder, Label, ComboBox, TextEdit |
| Field inspector | Selected name, declared type and source first; Use in SQL beside technical disclosure. | Label, Button, CollapsingHeader |
| Import window | Nonmodal; filename, size, robot selector and actions; status replaces ready controls while running. | Window, ComboBox, Button |
| Robot form | Labeled name, season and optional team inputs, inline in import; validation beside retained values. | TextEdit, Button |
| SQL editor | Multiline code editor; ordinary Run/Cancel controls and compact status. | TextEdit (multiline/code_editor), Button |
| Result table | Plain selectable cells, resizable columns, stable headers, virtualized rows and both-axis scrolling. Clip long previews with an ellipsis; selection uses cell highlighting rather than button frames. | TableBuilder, Label, ScrollArea |
| Value inspector | Selected cell's column, type, encoding and full selectable value with Copy; distinguish display syntax from copied value. | Selectable text, ScrollArea, Button |
| Details disclosure | Useful closed label; selectable technical text and copy actions when expanded. | CollapsingHeader |
| Status | {components.status}; concise outcome and relevant recovery beside the affected operation. | Label, Spinner, Button |
| Loss confirmation | Only for genuine SQL loss or interruption of active work. | Modal |

## Do's and Don'ts

| Do | Don't |
|---|---|
| Put actions beside their object and preserve selection. | Repeat navigation or add buttons to every field row. |
| Show useful names and essentials first. | Lead with UUIDs, paths, hashes or explanatory paragraphs. |
| Use standard components and restrained spacing. | Recreate an IDE shell or elaborate design system. |
| Expose exact values and state in text. | Hide truncation or make essential inspection hover-only. |
