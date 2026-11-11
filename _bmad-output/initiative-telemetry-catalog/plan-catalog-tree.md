---
title: Replace button-like catalog lists with a session tree
type: refactor
ticket: ''
created: 2026-11-11
status: built
baseline_revision: 4d96f6a2034b4ff28e26c18610b3480b9ff52dec
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="User requested a tree in place of the leftmost control and objected to button-like lists; existing session authorization covers implementation">

## Intent

**Problem:** Catalog, field and result entries look like individual action buttons. The left catalog repeats robot identity through a filter and a table, where a tree would express the relationship directly.

**Approach:** Replace the left catalog with a compact robot/season -> session tree. Use plain selectable data rows/cells in the tree, fields and results, reserving button frames for actual actions. Keep session/field inspection adjacent and SQL in its existing fixed view.

## Boundaries & Constraints

**Always:** Use ordinary egui collapse, layout, text, focus and selection behavior. Keep readable robot labels with existing identity disambiguation. Preserve search across robot, session and event names, loading/error/empty distinctions, exact field bindings, explicit Use in SQL and existing query/result semantics. Expanding a branch or selecting data never changes SQL. Windows development checks only. Existing data and shared core/CLI remain unchanged.

**Never:** Add a generic IDE explorer, extra navigation controls, new dependencies, custom theme/design system, charts, history, saved analyses, hidden SQL predicates, or data migrations. Do not push. Do not resume Computer Use in this change after the user's prior interruptions; distinguish automated/render evidence from a native pass.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Browse | Multiple robots with sessions, including duplicate robot names | Separate stable identity branches, readable session leaves, compact event context; selecting a leaf updates inspector without SQL changes | A vanished session clears selection honestly |
| Search | Matching robot/event/session text or no match | Filter leaves and reveal their parent branches; no redundant robot filter; a hidden selection is cleared without substitute | No matches is distinct from empty catalog |
| Reveal | Initial selected session or Open session after import | Correct parent expanded and selected leaf discoverable; explicit reveal may clear search; other robots remain available | Preserve committed-source resolution and refresh timing |
| Collapse/navigation | User collapses a branch then switches views/refreshes | Expansion persists; selected inspector and SQL remain intact; do not reopen on every frame | New search or explicit reveal may open matching branch |
| Empty robot/catalog | Robot exists without sessions, or no data | Robot remains discoverable with a compact empty state; import remains the entry to creating robots/logs | Load failure must not manufacture empty success |

</frozen-after-approval>

## Code Map

- `src/desktop/catalog.rs`: `session_list` currently renders Robot ComboBox + search + TableBuilder. Replace with search/Refresh and standard CollapsingHeader branches in ScrollArea. Use identity-based IDs, not display names. Field table already sets row selection; remove embedded button chrome and make the row clickable/focusable.
- `src/desktop.rs`: remove obsolete `robot_filter` state and update first-load/search reconciliation. Track explicit tree reveal separately from routine selection so users can collapse selected branches.
- `src/desktop/import_ui.rs`: Open session currently changes robot_filter; reveal its resolved session in the tree instead, preserving exact-source resolution.
- `src/desktop/model.rs`: reuse `robot_label`, `Session::title/group`, matching sessions and stable IDs. Keep core queries unchanged; simplify obsolete helper arguments if warranted.
- `src/desktop/query_ui.rs`: result cells use `Button::selectable`; replace visible button treatment with plain selectable cells while preserving keyboard access, exact-value inspector and one-shot scroll reset. Native egui 0.37 selectable labels also wrap Button, so changing only the constructor is insufficient. Use built-in table row/cell responses and ordinary theme selection/focus where practical, without a new widget framework.
- `src/desktop/tests.rs`: reuse existing render/state harness and fixture catalog. Adapt obsolete filter tests; exercise tree reveal, search, collapse preservation, identity and selection without SQL mutation. Existing exact-value, cancellation and scroll-reset tests remain authoritative.
- Active `ux-telemetry-catalog/DESIGN.md` and `EXPERIENCE.md`: replace table/filter presentation with this tree and flat row treatment. Archive remains historical. Parent owns documentation reconciliation and final verification record; implementer owns code/tests only.

## Tasks & Acceptance

**Execution:**
- [x] Replace catalog table/filter and wire tree selection, search, expansion and import reveal.
- [x] Remove button frames from field/result entries while preserving selection and focus.
- [x] Adapt and run meaningful interaction/state regressions, formatting and Windows build.
- [x] Reconcile current UX docs and report tested versus untested native behavior.

**Acceptance Criteria:**
- Given a loaded catalog, when the user browses the left pane, then robot branches contain their sessions with no separate Robot ComboBox or session table.
- Given a session or field, when selected, then its inspector updates and the SQL buffer remains unchanged until Use in SQL.
- Given exact query results, when a cell is selected, then full-value inspection and Copy remain available without a framed button per value.
- Given a long robot/session label and a narrow pane, when rendered repeatedly, then layout stays bounded and readable through truncation/hover or scrolling.

## Implementation Notes

Low risk: desktop presentation/state only; shared storage and query authority remain untouched. The user's direct change request and earlier end-to-end authorization settle implementation permission. A coding subagent is used because replacing navigation/state plus tests exceeds 100 changed lines.

- Replaced the robot filter/table with stable-ID CollapsingHeader branches and plain session leaves. A one-time reveal opens/scrolls to initial/imported selections; search opens matching branches only when changed. Search and Refresh share one bounded row without another heading/count.
- Field/result cells use TableBuilder click responses, built-in selection fill and plain labels. Pointer selection requests keyboard focus; focused table text is underlined and exact-value Copy remains unchanged.
- Interaction tests exposed and corrected click-to-focus and an unbounded header-row layout. Long robot/session labels are truncated using egui text layout. Normal parallel execution of all 20 desktop tests, formatting, Windows build and diff checks passed. No Computer Use or core/dependency change occurred.
- Matrix audit: Browse is covered by `tree_branches_have_independent_identity_and_selection_is_explicit`; Search/Empty by `search_matches_robot_event_and_session_and_distinguishes_empty_states`; Reveal/Collapse by `reveal_opens_once_and_collapse_survives_view_changes_and_refresh`, initial refresh, and existing import-source resolution tests. Pointer/keyboard/exact Copy and 800x560 bounds have separate passing interaction/render checks.
- README and current UX spines/memlog reflect the tree and flat selections. Native evidence remains explicitly pending. Local completion follows the user's preceding instruction to commit changes; the initial no-auto-commit sentence was an agent-added restriction, not a user constraint, and was corrected to no push.

## Plan Change Log

## Review Triage Log

Quick context-free inspection returned no findings. Verdict counts: high 0, medium 0, low 0, false 0, maybe-false 0. Parent reviewed the diff and mapped every matrix row to passing tests; no follow-up implementation or deferred code defect was identified. Native visual verification is a stated evidence limit.

## Verification

- `cargo fmt --all -- --check`: pass.
- `cargo test --locked --features desktop --lib`: all desktop tests pass, including tree/search/reveal/collapse and existing exact result/scroll behavior.
- `cargo build --locked --features desktop`: Windows executable builds.
- `git diff --check`: pass. No new core/CLI behavior or dependency changes expected; do not repeat the full core suite without a relevant change.
- Native tree, keyboard and minimum-window visual inspection is not claimed without a resumed Computer Use session; retain the earlier scroll-fix native verification limit.
