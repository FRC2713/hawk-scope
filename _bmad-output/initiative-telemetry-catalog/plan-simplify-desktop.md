---
title: Simplify the desktop import-to-query workflow
type: refactor
ticket: ''
created: 2026-11-11
status: in-review
baseline_revision: 644d7a986ebb3a845a9e6aed23ecae92c608c058
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="User authorized the reviewed proposal and end-to-end implementation on 2026-11-11">

## Intent

**Problem:** The implemented desktop duplicates catalog navigation and query actions across an IDE-style explorer, cards, document tabs and draft list. Metadata dominates the available space and field inspection loses session context.

**Approach:** Replace the shell with Catalog and SQL fixed views, a session list beside its inspector/fields, one SQL buffer, and a nonmodal single-file import window. Inherit egui controls and styling directly.

## Boundaries & Constraints

**Always:** Preserve existing library data, explicit season-specific robot identity, shared core/CLI behavior and historical GPUI evidence. SQL alone selects query inputs. Keep exact values, source bindings, editable generated predicates, cancellation, duplicate and indeterminate outcomes honest. Verify incremental development on Windows; Linux/macOS checks remain deferred to release preparation. User authorizes replacing the dirty desktop implementation; unrelated edits remain intact.

**Never:** Add charts, saved analyses, execution history, batch resolution, mappings, practice editing, hidden query filters, automatic queries or data migrations.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Discovery | Sessions from multiple robots/sources | Filtered session list; session-scoped fields; explicit robot-wide fields; binding identity retained | Load failure remains separate from empty/search-empty |
| Intake | New file or pending import reopened | Newest-created default only for fresh intake; pending file/robot/outcome preserved; creation explicitly persists/selects robot | Invalid form retains values; running work blocks replacing intake |
| Import outcome | Imported, duplicate, required-choice, failed, cancelled, timeout, indeterminate | Actual status/robot retained; Open session resolves committed source after refresh | No partial success, reassignment or blind indeterminate retry |
| SQL replacement | Untouched generated SQL, edited SQL, exported SQL | Only unexported user edits require confirmation; navigation never changes SQL | Reject replacement during a run; preserve current editor on cancel |
| Query outcome | Success, zero rows, limit, failed rerun/cancellation | Exact results; explicit limits; prior output retains executed SQL/time | Error is not empty success; no automatic rerun |
| Value inspection | Null, strings, exact integer, binary, arrays and long values | Distinct previews and full typed/encoded value with copy | No display truncation mistaken for query truncation |

</frozen-after-approval>

## Code Map

- `src/desktop.rs`: retain worker/cancellation coordination; replace tab/document state with fixed view, one query and import lifecycle; correct refresh races.
- `src/desktop/catalog.rs`: replace explorer/cards with resizable session list and in-place fields/metadata.
- `src/desktop/import_ui.rs`: move robot creation into destination selector and keep outcomes within one nonmodal window.
- `src/desktop/query_ui.rs`: standard editor, resizable result area, exact cell inspector, meaningful loss prompts and export status.
- `src/desktop/model.rs`: reuse snapshot discovery and SQL generators; strengthen field keys, filtering and robot label disambiguation. Remove obsolete scope helpers.
- `src/desktop/theme.rs`: remove custom design-system wrappers.
- `Cargo.toml`, `Cargo.lock`: optional desktop-only `egui_extras` matching 0.37.
- `src/core/`, CLI and integration suites: existing contracts; do not change behavior.

## Tasks & Acceptance

**Execution:**
- [x] Rewrite desktop state/layout and catalog/import/query surfaces.
- [x] Add focused regression checks for matrix states, filtering and exact value rendering.
- [x] Build and test on Windows; inspect the initial native import/browse/query journey on disposable data.
- [x] Reinspect clipboard/layout fixes, edit protection, import outcomes, cancellation, and the complete import-to-query journey at 800 x 560 on disposable data.
- [ ] Reinspect the final result-scroll correction natively. The final rebuild passed tests, but the user stopped Computer Use before its state was observed.
- [x] Update README and dedicated verification evidence; reconcile with UX agent.

**Acceptance Criteria:**
- Given an empty library, when a file is selected and a robot created from its selector, then successful import can open the resulting session without standalone setup navigation.
- Given a selected session, when fields are searched or expanded to robot scope, then actual bindings remain inspectable and only Use in SQL changes the editable query.
- Given a query, when Catalog/SQL views switch or imports finish, then SQL and prior results are retained without hidden predicates or focus theft.
- Given large results and a smaller window, when tables and splitters are used, then headers, rows and full values remain accessible without a custom shell.

## Implementation Notes

- Existing user authorization covers plan approval, replacement of existing UI and the dirty working tree. The user requested exactly two workers; this implementation agent performs the coding handoff directly, while the parent provides independent code/native review. No extra agents or version-control staging are required.
- Implementation removes the custom theme and document/explorer system. It retains background jobs until terminal polling, uses a single SQL safety baseline for edit protection, keys fields by source plus column, resolves imported sessions from the committed source, and uses typed/encoded value inspection. Shared core/CLI files are untouched.
- Added desktop-only egui_extras and enabled eframe's clipboard feature after native inspection demonstrated disabled system paste. No system theme or clipboard wrapper was introduced.
- Automated/native evidence is recorded in [desktop-redesign-verification.md](../../docs/desktop-redesign-verification.md). The full public core suite passed; private-fixture oracle and broader human/packaging acceptance were not rerun or claimed.
- Implementation is complete. Resumed native checks passed for clipboard, layout, edit protection, import/query outcomes, and the full journey. They revealed inherited scroll position on new results, now corrected and covered by automated regression. This plan remains in review because the targeted native recheck of that last correction was interrupted by the user. No further UI automation was attempted after that interruption.

## Plan Change Log

## Review Triage Log

Parent review is an independent inspection/native review within the requested two-worker arrangement; no context-free lens was dispatched (`lenses_ran: []`). Findings below were confirmed and patched, with focused regression coverage where behavior warrants it. The remaining native verification limit is stated explicitly.

| Verdict | Finding and evidence | Resolution |
|---|---|---|
| medium | Generated session SQL initially contained literal backslash-n separators. | Actual newlines; parser regression passes. |
| medium | Global Ctrl+Enter could execute beneath forms/confirmation. | Require editor focus and no blocking dialog/closing state; focused regression passes. |
| low | Dialog Escape/focus return was missing. | Modal dismissal and trigger focus restoration; import hiding preserves work. |
| medium | Filtering could silently substitute another session. | Clear hidden/missing selection with a reason; initial selection respects current filters. |
| medium | Zero-row results lacked column headers/types. | Render the table header with an empty body; regression passes. |
| medium | First catalog load could leave a false stale-result notice. | Compare actual result/catalog snapshots; regression passes. |
| low | Single-source field list repeated redundant source filenames. | Hide source column when only one source exists; inspector retains source identity. |
| low | Default font lacked the overflow glyph. | Use the plain label More. |
| medium | ComboBox sizing caused catalog panel to grow on repaints, including long selected labels. | Bound selector region and truncate its label; repeated-frame regression passes. |
| high | Disabled eframe clipboard feature prevented ordinary system paste/copy. | Enabled standard clipboard integration; native paste and exact-value copy/paste round trip passed. |
| low | A new query result inherited the previous table's scroll position. | Reset top/left once on successful-result rendering; retain navigation, failed-result scroll, and column widths. Regression passes; final native recheck interrupted. |

## Verification

- `cargo fmt --all -- --check`: formatting passes.
- `cargo test --locked --features desktop --lib`: all 16 desktop state/value/filter/layout/scroll regressions pass.
- `cargo test --locked --no-default-features`: shared core/CLI safety regression suite passes; private-fixture tests remain separately identified.
- `cargo build --locked --features desktop`: native executable builds.
- `cargo tree --locked --no-default-features -e normal`: no GUI dependencies in CLI tree.
- Native Windows inspection on a disposable library: import/create/select, field query, exact values, clipboard, layout, search-empty, dirty replacement prompts, error/cancellation/duplicate outcomes, and resizing passed. Only the final result-scroll correction awaits native recheck after the user stopped Computer Use. Agent inspection is separate from human story acceptance.
