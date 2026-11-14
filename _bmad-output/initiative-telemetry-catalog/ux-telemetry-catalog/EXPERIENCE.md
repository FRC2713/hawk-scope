---
name: Hawk Scope
status: final
updated: 2026-11-11
scope: Story 2.1 desktop simplification
sources:
  - ../tickets/epic-local-catalog/tickets/story-import-one-wpilog-through-desktop-and-cli.md
  - .memlog.md
---

## Foundation

The 2026-11-12 import usability update supersedes the earlier one-file import and spinner-only descriptions below: mixed intake stays in selection order, each item owns its robot/session choices and local robot form, and a trash action removes pending intake only. Show summary progress above the scrolling list and file-local phases/counts. Session edits reuse inspected file evidence; import validates again before publishing. File drops anywhere in Catalog or SQL open the same intake as the picker. Keep raw paths and decoder/header details in disclosures. See [the implementation plan](../plan-import-usability.md).

Local desktop using egui/eframe 0.37 and ordinary egui_extras tables. [DESIGN.md](DESIGN.md) owns appearance. Will imports and investigates robot logs during practice, at home and in event pits; local use works offline. Desktop and CLI share core rules and identities. Current scope: one WPILog at a time, catalog/session/field discovery, raw read-only SQL and exact results.

The 2026-11-11 approval replaces the explorer/document shell with two fixed views and one temporary SQL buffer. Storage, decoder behavior, publication, identity and query authority are unchanged. [Deferred scope](deferred-scope.md) retains later obligations without making their old navigation binding now.

## Information Architecture

| Surface | Entry and purpose | Flow |
|---|---|---|
| Catalog | Initial view; searchable robot/season -> session tree; select a session leaf to inspect. | 1, 2 |
| Session inspector | Adjacent to list; robot/season/event or practice context, fields, disclosed source metadata. | 1, 2 |
| Field browser/inspector | Within Catalog; search exact source-bound fields, inspect and prepare SQL. | 2 |
| SQL | Fixed selector or Use in SQL; one buffer and its latest completed result. | 2, 3 |
| Import window | Import log or one dropped WPILog; choose/create robot, import and inspect outcome. | 1 |
| Library details | Secondary menu; library/path information and copying. | 2 |
| External CLI | Independent headless discovery/import/query against the same library. | 4 |

Switching views preserves SQL, results, catalog search, tree expansion, selection and scroll positions within this app session. There is no global SQL scope selector. Selecting sessions or fields never runs or changes SQL.

## Voice and Tone

Use short action labels: Import log, Create robot, Use in SQL, Run, Cancel, Open session, Copy. Name actual errors and relevant recovery. Avoid onboarding speeches and repeated explanations of visible controls.

For mixed import, use Import logs, New session, Existing session, Use log metadata, Session name, and Import. A trash button has the accessible name and tooltip Remove from import. Prefer the user's nouns (logs, robot, session) over internal terms (batch, group, destination, ownership). Explain those internal distinctions only when needed to resolve a conflict. Show actual byte/observation counts when available and animated phase progress otherwise; never imply a fabricated completion percentage. Apply the same plain language to catalog, SQL, and library controls.

Imported, Already imported, Needs a choice, Failed, Cancelled, Timed out and Indeterminate are distinct. Cancellation or failed loading must not appear as empty success. Names lead; IDs and provenance remain discoverable.

## Component Patterns

Visuals inherit {typography.body}, {typography.code}, {spacing.inherited} and {components.selection} from DESIGN.md.

| Component | Behavioral contract |
|---|---|
| View controls | Catalog and SQL are fixed destinations. Import is an action. Navigation neither runs work nor discards state. |
| Session browser | Robot/season branches contain recent sessions; no separate robot filter. Initial selection and Open session reveal the correct branch/leaf. Search readable robot, season, event, match and practice names and reveal matching branches. Preserve branch expansion across navigation/refresh; collapsing a branch preserves the inspector and SQL. Empty robots remain discoverable. Use recorded metadata or existing filename fallback; no practice editing yet. Preserve stable selection across refresh; if search/removal hides it, clear the inspector without substituting another session. |
| Session inspector | Show robot/season and event/practice context once. Disclose session/recording/source IDs, filenames, original/managed paths, size, decoder and hash. Unknown metadata remains unknown. Copy exposes complete values. |
| Field browser | Default This session; explicit All sessions for this robot broadens discovery only. Search names/types. Keep different source bindings distinct even when names match. Clear a field selection that no longer belongs to the current scope. |
| Field inspector | Name, declared type and source first; units only if recorded. Technical details expose exact SQL relation/column, binding and metadata. Use in SQL prepares editable SQL and focuses the editor without running. |
| Import window | Nonmodal; one pending/running import. File/size and explicit robot precede Import/Cancel. Hiding running work does not cancel; the existing Import control reopens progress/outcome. Browse/query stay usable. New intake cannot silently replace active work. |
| Robot form | Create robot is inside import's ComboBox. Name/season required, team optional. New intake defaults newest-created robot; reopening preserves pending selection. Create persists and selects an identity. Cancelling creation preserves intake; cancelling import later does not delete that robot. Retain invalid inputs, never merge same-name identities; add team/short ID only when labels need disambiguation. Full ID remains accessible. |
| SQL editor | One buffer; all catalog data remains queryable under the shared read-only boundary. Generated predicates/order/limits are visible and editable. Run/Ctrl+Enter executes current SQL; one running query. Export SQL writes a file, not a saved analysis/history record. |
| Result table | Preserve returned columns, values and order. Each successful run starts at the first row and column; navigation and unsuccessful reruns preserve the current result's scroll position. Show type, row/column count, elapsed time and completion state compactly. No hidden filtering, aggregation, rounding or resampling. Executed SQL, timestamp, snapshot and encoding are disclosed. |
| Value inspector | Selected cell exposes complete value, column type/encoding and Copy. Decimal-string integers remain exact; BLOB base64 is labeled; arrays/custom values preserve core representation. Distinguish SQL NULL, text NULL, empty text and empty arrays. Preview clipping never changes copied values. |
| Details disclosure | IDs, paths and provenance are secondary but keyboard-accessible. Library path needs no permanent footer. Folder-opening and full managed-size workflows remain later scope. |
| Status | Local to the affected surface. Use spinner/elapsed time when true progress is unavailable. Report actual final outcome after cancellation races; completion does not steal focus. |
| Loss confirmation | Only before replacing/exiting with unexported user-authored SQL, or interrupting active work on app exit. Untouched generated SQL needs no prompt. Export failure retains dirty state; running SQL is not saving/exporting. |

## State Patterns

| Surface/state | Required response |
|---|---|
| Catalog load/refresh | Show loading locally; retain prior content as Last loaded. Error and Retry preserve filters/selection; a failed first load is not an empty library. |
| Empty/search | Distinguish No sessions, No matching sessions, No fields and No matching fields. Import works with no robots; create during intake. |
| Missing selection/binding | Explain and allow refresh/reselection; do not substitute another source or robot. |
| Import ready/invalid | Valid file and explicit robot required. Form cancellation/validation preserves intake. Multiple-file/folder intake reports one-file scope instead of silently taking one file. |
| Import running/cancelling | Freeze submitted file/robot, show elapsed time and Cancel, then Cancelling until settled. Hiding/reopening preserves work; prior committed data stays usable. |
| Imported/duplicate | Identify actual submitted file and committed robot. Already imported explicitly adds no data. Open session resolves returned source after catalog refresh; wait while resolving rather than open the wrong entry. |
| Cross-robot duplicate | Required choice, no publication/reassignment. Show owning robot names when known; allow choosing existing owner and retrying or cancelling. Full resolution is deferred. |
| Import failed/cancelled/timed out | Separate terminal states, actual reason, preserved file/robot for deliberate retry. Never claim rollback merely because Cancel was clicked. |
| Indeterminate publication | State that publication could not be established; follow core reconciliation rather than guessing success or retrying blindly. |
| SQL not run/empty | Not run until execution; successful 0 rows preserves columns and executed-SQL identity. |
| SQL running/cancelling | Run becomes Cancel, then Cancelling. Preserve editor and previous completed result. Prevent competing run/replacement from misidentifying active work. |
| SQL failed/cancelled/timed out | Retain SQL; label retained rows Previous result with their own execution identity. |
| SQL edited/catalog changed | Mark rows as belonging to executed SQL/earlier view. No automatic rerun, predicate expansion or relabeling. Active query retains its starting snapshot. |
| Service limit/cell clipping | Visible truncation and actual row/byte reason; unknown total remains unknown. SQL LIMIT is intentional query logic. Ellipsis marks a clipped preview; full value remains available. |
| Export/close | Failed export preserves unexported text. Cancelling a loss prompt preserves SQL. App exit cancels/settles workers safely after required interruption confirmation. |
| Offline/local access error | No sign-in/network dependency. Report permission, missing-file and busy errors locally; do not manufacture empty data. |

## Interaction Primitives

Expand robot branches and click session leaves or field rows to inspect. Plain result cells select the exact-value inspector. Use ordinary selection/focus visuals and logical Tab traversal; data entries have no action-button frames. Enter activates focused controls. Ctrl+Enter runs only in SQL context, not through a covering form/confirmation. Escape dismisses the active form/popup without silently cancelling running work or losing entered work.

Focus robot-name entry when creation starts, SQL after Use in SQL, and the invoking control when a dialog closes. Background completion retains focus. Search/forms have labels; essential inspection/recovery does not depend on hover.

Generated SQL can replace an untouched starter. Replacing unexported user edits requires a loss confirmation with the proposed replacement retained; Cancel keeps original SQL. Executing SQL does not clear edit protection. No cross-launch draft persistence is introduced.

## Accessibility Floor

Visible keyboard focus differs from selected state. Use text status, named controls, readable fonts and scrollable exact-value inspection. Core tasks remain keyboard-operable. Verify Windows focus, scaling, overflow and keyboard behavior; using default egui widgets does not establish screen-reader or accessibility conformance.

## Key Flows

These constructed Will journeys describe approved behavior, not completed acceptance tests.

### Flow 1 - Import one WPILog through desktop and CLI: desktop path

Story requirements: Robot and session identity; Retained originals and atomic publication; Duplicate protection from the first write; Usable desktop and exact CLI results.

1. Will chooses Import log and one WPILog, or drops it.
2. He checks robot/season. Create robot reveals inline name/season/team inputs; creation selects the identity and retains the file.
3. He imports, optionally hiding progress to browse/query and reopening it from Import.
4. **Climax:** Imported names the actual destination; Open session reveals its fields in Catalog.

Failure: invalid inputs persist; same-robot duplicates add nothing; cross-robot duplicates need a choice. Cancellation, timeout, failure and indeterminate publication differ. No partial source appears successful. Cancelling import does not delete an already-created robot.

### Flow 2 - Shared discovery and raw SQL

Story requirements: Shared discovery and raw SQL; Faithful decoder integration; Enforced read-only query boundary; Usable desktop and exact CLI results.

1. Will searches/selects a session and checks robot/season/event.
2. He selects a field binding, inspects name/type/source and opens technical details when needed. Library details exposes the library path.
3. Use in SQL prepares editable predicates; Will may change/remove them to query any catalog data.
4. He runs and inspects exact typed values.
5. **Climax:** The displayed executed SQL accounts for the values without an invisible selection filter.

Failure: no matches differs from read failure; bindings never silently substitute. Invalid/mutating SQL shows the core error. Zero rows is success; truncation and clipping stay explicit.

### Flow 3 - Consistent running queries

Story requirements: Consistent running queries; Usable desktop and exact CLI results.

1. Will starts a query and continues browsing in Catalog.
2. Another import may commit; his query retains its starting snapshot.
3. He returns to edit/rerun or cancel deliberately.
4. **Climax:** Current run status and previous rows remain distinct; a subsequent run sees new committed inputs.

Failure: failed/cancelled/timed-out runs preserve SQL and label previous results. Cancelling a genuine loss prompt keeps work; untouched starter SQL has no discard ceremony.

### Flow 4 - Import one WPILog through desktop and CLI: headless parity

Story requirements: Shared discovery and raw SQL; SQLite-WAL and native baseline.

1. With desktop closed, Will uses CLI to discover/create a robot and import a file.
2. Structured discovery/query exposes the same sessions, recordings, sources, fields and exact values.
3. He opens or refreshes Catalog and locates the same committed source.
4. **Climax:** Desktop selection was never required for authority or offline access.

Failure: shared identity/duplicate/read-only/cancellation rules apply; structured errors never become successful empty output.

## Inspiration & Anti-patterns

Use ordinary egui lists, tables, panels and disclosures. Retire duplicated navigation, counts-before-data, explanatory copy and per-row action clutter from the previous shell, including standalone robot setup, Analysis draft lists and named temporary tabs.

## Responsive & Platform

Windows x64 is the incremental development/native verification target. Linux x64 and Apple Silicon macOS remain supported delivery targets; build/runtime/native/packaging checks are deferred to release preparation. Agent-operated Windows inspection is evidence for exercised cases, not a substitute for outstanding human acceptance or clean-host packaging.

Use native file dialogs and portable code. Verify pane resizing, import/form access and long-value inspection at the supported minimum window size and Windows scaling settings. No mobile, browser, chart or future-workspace layout is introduced here.
