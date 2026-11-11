---
name: Hawk Scope
status: final
updated: 2026-11-10
sources:
  - ../../../initiative-telemetry-catalog.md
  - .memlog.md
---

> Historical and superseded on 2026-11-11. See [archive notice](README.md). This file does not define the current UI or current verification status.

## Foundation

Local desktop on Windows, Linux, and macOS using egui/eframe and egui_plot. Inherit ordinary widget behavior; this document specifies Hawk Scope's task/navigation differences. [DESIGN.md](DESIGN.md) owns visual identity and provisional tokens.

Will works during/after practice, at home, and in event pits with poor or no internet. The main loop is import → investigate a question or rerun an analysis. Most single-match viewing happens in AdvantageScope. **[ASSUMPTION]** Initial posture is an internal FRC-team tool; broader distribution and specific accessibility needs remain unelicited.

Local import, browsing, SQL, and charts work without internet. External Claude Code/Codex discover the full catalog through CLI/skills, potentially exposed tools, without a desktop selection or copied-context handoff. Desktop selection is not an access boundary. Agent-service connectivity is separate from offline local CLI usability.

HTML reports and notes remain external, manually shared in Slack for the first release. Executable notebooks and automatic pit diagnostics are not selected first-release features. Current initiative R23–R24 require follow-on shared cloud data and browser-link analysis handoff; their UX remains open.

## Information Architecture

| Surface | Entry and purpose | Reference / flow |
|---|---|---|
| Catalog explorer/document | Find robots, events, matches, practice sessions, and local storage. | [Catalog](mockups/key-catalog.html); Flow 1. |
| Session details | Open entry; inspect sources, metadata, practice names/tags, and alignment status. | Catalog mock; Flow 1. |
| Import review | Drop files/folders or Import logs, choose robot, review whole batch. | [Import](mockups/key-import.html); Flow 1. [Create robot](mockups/key-robot-create.html) shows the focused form over the pending import. |
| Import results | Per-file outcomes: imported, duplicate skipped, failed, or cancelled/not processed. Retain successful imports and offer Retry failed files. Cancellation stops remaining work while keeping completed imports. | [Import results](mockups/key-import-results.html); Flow 1. |
| Analysis explorer | Explicitly saved named queries; create/open query. | [Saved analysis](mockups/key-query.html); Flow 2. |
| Query document | Named tab with SQL, chart setup, results, fields, help. | [New draft](mockups/key-query-new.html), [chart setup](mockups/key-query.html); Flow 2. |
| Execution history | Independent sidebar entry outside Analysis; search/rerun exploratory and prior SQL in a named History tab. | [History](mockups/key-history.html); Flows 2 and 7. |
| Fields & mappings | Entry beneath each robot opens its named tab; inspect and manage rename mappings. | [Fields & mappings](mockups/key-fields.html); Flow 4. |
| Knowledge viewer | Secondary on-demand read-only view; source, robot/season applicability, and inferred/confirmed status. Entry: collapsed Advanced section. | [Knowledge viewer](mockups/key-knowledge.html); Flow 5. |
| External CLI/agent | Headless discovery, import, queries, history, and scoped knowledge. | Non-GUI; Flows 3 and 8. |
| Alignment preview | CLI generates a self-contained local HTML overlay; desktop retains status/warnings. | [Local alignment report](mockups/key-alignment.html); Flow 6. |

Catalog and Analysis collapse independently. Named document tabs identify active work. Optional catalog selection prefills editable SQL filters; all catalog data stays available. Startup destination, tab restoration, and splitter behavior are implementation choices; edited-tab closing follows State Patterns.

Robot-scoped rename mappings (R8) are managed through **both desktop and CLI/agent workflows**. **Fields & mappings** appears under each robot and opens a named workspace tab. Show field types, units, and affected sessions when connecting an old name to its replacement. Validation and recovery rules appear below. Flow 6 defines the alignment correction/overlay workflow (R17). User chose **desktop alignment warning/status only for now**, not a dedicated editor. R17's correction and preview requirement is still binding; the CLI-generated local preview and explicit apply workflow are accepted.

## Voice and Tone

Use explicit verbs: “Import logs,” “Run query,” “Save query,” “Open folder.” Distinguish source log, session, query, saved analysis, and execution result. Keep robot/season context where ambiguity is possible. Use the import labels **Needs your decision**, **Ready to import**, and **Excluded**. Unsupported-format errors name the actual and supported versions. “Alignment unknown” must not become “Synchronized” merely because grouping succeeded.

**[ASSUMPTION]** Proposed state labels: “Untitled query,” “Not run,” “Running,” “Unsaved changes.” Exact copy remains reviewable.

## Component Patterns

| Component | Behavioral contract / open detail |
|---|---|
| Explorer section | Independent collapse; expanding does not navigate. Resize/restore details open. |
| Catalog item | Robot → event → match and practice sessions, with source types. Optional selection prefills SQL only; exact gesture provisional. |
| Analysis item | Explicit save stores name, SQL, chart type, axes, and series. Running alone does not create a saved item. |
| Document tab | Identifies active document; switching is navigation, not execution. Unsaved edits show an indicator; closing offers Save / Discard / Cancel. Duplicate-name rules remain open. |
| Action | Verb-labeled operation with stable meaning. Menus retain inherited indicators. |
| Search/input | Catalog/history searchable. Robot creation follows R2 name/season/team metadata and the setup flow below. |
| Disclosure | Secondary content appears in place. Ready import groups start collapsed; actionable ambiguity prominent. |
| Session details | Practice-only custom names/tags; retain stable identity/provenance. Edit after import in session details; catalog search includes practice names and tags. Desktop alignment is warning/status only for now. |
| Import group | Complete preview before committing; manual create/attach for ambiguous files under R15–R16. Ambiguous files require an explicit grouping choice or skip; exact gating presentation remains an implementation detail. |
| Status message | Per-file outcomes and alignment offset/method/uncertainty or unknown. Never solely `{colors.attention}` or `{colors.error}`. |
| SQL editor | SQL owns filters; any catalog data queryable. Save configuration; rerun computes fresh results. No automatic import-triggered run or filter expansion established. |
| Field/help panel | Robot-scoped field discovery and query guidance; distinguish raw versus analytical views. Insertion mechanics open. |
| Fields & mappings | Inspect old/new names, types, units, and affected sessions before connecting equivalent fields. Desktop and CLI/agents manage the same robot-scoped mappings. Never convert changed meaning/unit/type through a rename. |
| Chart setup | Save chart type, axes, and series with SQL. Controls reveal on demand within the query document; changing configuration marks that document unsaved. |
| Knowledge viewer | Read-only desktop inspection; maintenance remains through CLI/agents. Preserve source and applicability, and distinguish inference from confirmed fact. Entry is available inside the collapsed Advanced section. |
| Result table | Contributing robot/session context retained. Running query keeps its starting membership/schema/mappings/alignment. |
| Chart | Line, scatter, bar; hover values, zoom/pan, series toggles. Saved setup restored on rerun. Chart setup starts collapsed and expands on demand; incompatible results show the table and a chart-setup repair prompt. |
| Storage summary | Total disk use and ability to locate managed data. Breakdown and folder targets open. |
| History entry | Timestamp, query name or SQL excerpt, outcome, duration, and robot/session context identify an execution. Open as new draft copies SQL without running or changing saved analysis. Rerun explicitly executes against current inputs and adds a new execution. |
| Alignment preview | Read-only local before/after overlay for a candidate correction. Generating a preview does not apply it; the CLI applies that exact candidate after review. |

Visual rules are in DESIGN.md, including `{components.document-tab.active-indicator}`. Disabled mock controls do not define production behavior.

### Setup and history behavior

Create robot is available from Catalog and the import robot selector. A focused form asks for name, season, and optional team number; creating the robot selects it. When opened during import, the form returns to the preserved batch. Cancel preserves the batch without creating a robot. Validation errors keep entered values; possible duplicate identities are shown for review rather than merged automatically.

Practice names/tags are edited through Edit practice details in session details, with Save and Cancel. Keep import review focused on grouping. Catalog search matches practice names and tags; competition sessions have no equivalent editing controls. This placement and search behavior are accepted.

History has its own sidebar entry outside the collapsible Analysis section and opens a named document tab with search and execution rows. Searching covers SQL/query name and robot/session context. Opening a row shows execution metadata and SQL; Open as new draft and Rerun are separate explicit actions. History is an execution record, not a guaranteed stored-result snapshot. A rerun uses current committed data and interpretation, with its own timestamp; it does not promise identical results. Chart setup is restored only when available in that execution's record, never borrowed silently from a subsequently edited saved analysis.

## State Patterns

These rules apply across desktop and local CLI operations where relevant. [Recovery references](mockups/key-recovery.html) illustrate separate situations, not simultaneous application panels.

| Surface/state | Accepted behavior |
|---|---|
| All local surfaces / offline | Continue import, browsing, SQL and charts without sign-in or an agent service. |
| Loading, focus and read failure | Load within the affected surface while other work remains usable. Preserve existing content labeled as last loaded; failed first load shows the actual error, never an empty collection. Retry retains search/selection. Background completion does not steal focus; closing a dialog restores focus to its trigger. |
| Empty and filtered collections | Distinguish no data from no search matches and from load failure. Catalog offers create/import; fields distinguish no fields from no mappings. Knowledge retains applicability/source labels and stays read-only. History and knowledge retain filters on Retry. |
| Import / ready or ambiguous | Separate grouping summaries from explicit create/attach decisions; keep replay recordings separate. Whole-batch preview precedes commitment. |
| Import / unsupported REVLOG | Name the actual unsupported version and supported v2; never silently convert. |
| Import / running, partial failure or cancellation | Skip identical file contents already imported under the same robot automatically, regardless of filename/folder. Identical contents assigned to another robot require an explicit choice; do not silently skip or reassign them. Retain committed imports, report each file's outcome and offer Retry failed files. Cancel stops remaining work while keeping completions. On storage exhaustion explain the error and mark unfinished files failed or not processed; no partial file appears successfully imported. Not-processed files may be included in a subsequent import. |
| Session / unknown alignment | Show warning/status with offset, method and uncertainty or unknown. Flow 6 supplies correction and preview without a desktop editor. |
| Query / new, empty or failed | Identify the document; a new draft has no results. Preserve SQL and distinguish a successful zero-row result from execution failure. |
| Query / running or cancelled | One running query per tab. Show Cancel, then Cancelling until stopped. Keep SQL and chart setup. Previous completed results may remain labeled Previous run with timestamp; never present them as output of the failed/cancelled run. Record the execution outcome in History. |
| Data or interpretation changes | Running queries retain their starting view. Mark displayed results as from an earlier view once a relevant committed change is known; offer explicit Rerun. Do not rerun automatically or alter filters. |
| Saved analysis / edited or closing | Explicit Save persists SQL and chart configuration. Indicate unsaved changes on the tab; closing offers Save / Discard / Cancel. Running records history without overwriting saved configuration. |
| Save failure or concurrent edit | Keep local edits and the dirty tab, including after Save during close. Offer Retry or Save a copy on failure; no saved indicator until persistence succeeds. On conflict offer Open latest separately or Save a copy, never silent overwrite. A missing/deleted saved analysis can be saved as a new one. Discard remains explicit. |
| Chart configuration no longer fits | Show fresh results as a table and missing/incompatible columns beside Chart setup. Retain settings for repair; never substitute columns or present the previous chart as current. |
| Mapping invalid or changed elsewhere | Explain incompatible fields, ambiguous target or cycle and retain the proposal for correction. Reject stale saves; Reload current mapping preserves the local proposal for comparison. Removal requires confirmation identifying the mapping and affected sessions; source data stays intact. |
| Alignment preview/apply failure | Keep prior alignment. A stale candidate requires a new preview and review. Unknown evidence/continuity stays unknown; manual acceptance does not establish measured confidence. |
| Folder cannot open | Show the actual managed path with Copy path and Retry. File-browser failure does not imply missing data. AdvantageScope integration remains a candidate. |

## Interaction Primitives

Navigation changes active document; actions perform named operations; disclosures expand in place. File/folder drop and explicit Import logs are intake paths. Inherit egui mouse/keyboard mechanics unless specified otherwise.

**[ASSUMPTION]** Preserve edits across tab switches and provide keyboard access to core tasks. Edited-query closing uses the agreed Save / Discard / Cancel choice. Shortcut assignments, resizing, and chart keyboard equivalents remain open; IDE styling does not imply unchosen IDE bindings.

## Accessibility Floor

**[ASSUMPTION] Proposed, not verified compliance:** keyboard access to core tasks, predictable focus order, labeled expanded/selected/busy/error states, table access to chart values, no hover-only essential actions, text equivalents for statuses, and usable text scaling. Verify native behavior on all three platforms; do not assume framework conformance. Visual contrast lives in DESIGN.md. Screen-reader scope, minimum sizes, and non-pointer chart controls remain open.

## Key Flows

These are illustrative narratives constructed from Will's stated usage, not observed sessions or performance benchmarks.

### Flow 1 — Import practice logs (Will, after practice)

Requirements: R1-R3, R15-R16, R20, R25, R28, R30.

1. Will drops logs/folders and chooses a robot; newest-created is the R2 default. If none exists, Create robot returns him to this batch after name/season entry; cancelling preserves the pending batch.
2. He scans the complete grouping preview, expands a group if needed, and resolves ambiguous attachments.
3. He imports and reviews per-file outcomes; practice names/tags make sessions recognizable. He edits these afterward in session details.
4. **Climax:** he sees the new sessions with source provenance in the catalog, ready to investigate across sessions.

Import assumes files copied from another machine, typically after recording; no special live-recording detection, stability waiting or changing-file deferral flow is required. Format-supported endings after sudden power loss are not rejected solely for lacking a clean recording shutdown.

Failure: unsupported versions fail explicitly; ambiguous grouping is not silently accepted. Identical file contents already imported under the same robot are skipped automatically, regardless of filename/folder. Cross-robot content matches require an explicit choice before publication; a match discovered during execution returns the affected file for resolution while retaining committed imports. Successful imports remain available when another file fails; the summary offers Retry failed files. Cancelling stops remaining work and retains completed imports. An incomplete file must not be shown as successfully imported. Folder access and disk use support local housekeeping.

### Flow 2 — Investigate locally (Will, in a pit without internet)

Requirements: R4, R13-R14, R21-R22, R26, R29.

1. Will opens a named saved analysis or creates a new query. To reuse exploratory work, he follows the separate History path in Flow 7.
2. He discovers fields and writes/edits SQL; catalog selection can prefill filters but never restrict access.
3. He runs locally, reviews robot/session context, and inspects a line/scatter/bar chart with hover, zoom/pan, and series toggles.
4. He explicitly saves useful SQL and chart setup; exploratory runs remain in separate searchable history.
5. **Climax:** he quantifies performance using local data despite having no internet.

Failure: no rows, SQL errors, and incompatible chart setup need distinct outcomes; recovery follows the rules above. New imports do not silently change saved filters or trigger execution.

### Flow 3 — Ask an agent (Will, at home)

Requirements: R5-R6, R12, R19.

1. Will asks Claude Code or Codex about a robot, match, or trend.
2. The agent discovers the catalog/schema through CLI/skills without a desktop handoff.
3. It executes queries using robot-scoped signals and applicable sourced knowledge; inferred knowledge is not automatically confirmed fact.
4. **Climax:** Will receives a data-backed answer with identifiable sessions; applicable knowledge can be recalled later.
5. He may share an external report/notes manually in Slack.

Failure: unknown alignment, changed signal meaning, and inapplicable knowledge must not be treated as trustworthy evidence. Alignment correction follows Flow 6; offline desktop analysis remains available.

### Flow 4 — Connect a renamed field (Will, comparing practice sessions)

Requirements: R7-R8, R21, R29.

1. Will opens **Fields & mappings** beneath the relevant robot.
2. He inspects the old and replacement field names, their types, units, and affected sessions.
3. He connects names representing the same signal. A meaning, unit, or type change remains a distinct field.
4. **Climax:** a subsequent query can address the signal across the rename. CLI/agents use the same mapping.

Failure: incompatible signals must not be treated as renames. Invalid edits explain the problem; conflicts preserve local work and removal requires confirmation. Running queries retain their starting interpretation.

### Flow 5 — Inspect learned context (Will, reviewing an agent answer)

Requirements: R19, R27.

1. Will opens the secondary knowledge viewer when he wants to inspect what the agent has retained.
2. He reads a note alongside its source, robot/season applicability, and inferred or confirmed status.
3. **Climax:** he understands the evidence and limits of that note before relying on it.
4. If correction is needed, he uses the CLI/agent workflow; the desktop viewer is read-only.

Failure: missing provenance or uncertain applicability must remain visible as unknown, not implied confirmation. Loading, empty, filtered and failed states remain distinct; exact filter controls and wording are implementation details.

### Flow 6 - Review an alignment correction (Will, investigating mismatched signals)

Requirements: R17, R21, R22.

1. Will sees an alignment warning in session details, with recording identities, offset, method and uncertainty or unknown status. Desktop remains warning/status only.
2. Through the offline CLI directly or an agent using it, he prepares a correction using shared-signal correlation, paired event times or a constant offset.
3. He opens a self-contained local HTML report showing before/after signal overlays, recording and signal identities, units, proposed offsets, evidence, uncertainty, gaps and reset boundaries. Preview changes no catalog metadata.
4. After reviewing or revising the candidate, he explicitly applies it through the CLI. A changed underlying alignment or recording invalidates the preview and requires another review.
5. **Climax:** subsequent queries and desktop status use the correction; raw timestamps and already-running queries retain their original interpretation.

Failure: insufficient evidence remains unknown. Manual acceptance does not imply measured confidence or safe continuity. Preview/apply failure preserves the prior alignment. Corrections are interpretation metadata separate from original logs. Exact commands and confidence thresholds remain implementation decisions.

### Flow 7 - Reuse a previous execution (Will, back in the pit)

Requirements: R4, R14, R21.

1. Will opens History and searches by robot, session, query name or SQL.
2. He inspects an execution's time, outcome and context, then chooses Open as new draft to edit without execution or Rerun to execute against current inputs.
3. **Climax:** a new execution answers his question without changing the original record or a saved analysis.

Failure: missing fields leave SQL available for repair; incompatible chart settings show the table and a repair prompt. History does not promise stored result snapshots or identical rerun results.

### Flow 8 - Import and reuse context headlessly (Will, at home)

Requirements: R2, R5, R6, R14, R19.

1. Will or his agent discovers or creates a robot identity through the CLI and imports logs under it. Ambiguous grouping requires explicit create/attach choices; per-file outcomes are available without the desktop.
2. In a later conversation, the agent finds prior SQL and knowledge applicable to the robot/season, preserving sources and inferred/confirmed distinctions.
3. It executes fresh analysis and refines reusable knowledge through the shared CLI rules.
4. **Climax:** Will gets an evidenced answer without repeating ingestion or relying on the prior conversation context.

Failure: inapplicable knowledge is excluded and ambiguous applicability exposed. Agent-service failure does not prevent local CLI or desktop work.

Required follow-on shared-data and recipient journeys R23-R24 remain a separate UX design task.


## Inspiration & Anti-patterns

Modern IDEs contribute the split collapsible explorer and named working documents. `../bigdata` is the negative reference: inconsistent labels that navigate, open popups, or reveal menus, plus excessive simultaneous detail. Removal of chat helped but did not resolve that inconsistency.

## Responsive & Platform

Three-platform desktop parity required. No first-release mobile layout specified. Future on-the-go cloud access is follow-on work. Native file opening, scaling, minimum window dimensions, and overflow require platform validation; HTML breakpoints are not approved native acceptance criteria.

## Telemetry Interpretation

R15–R17 remain authoritative: grouping is not synchronization; preserve raw timestamps, constant-offset method and uncertainty, recording identity, and reset boundaries. Desktop warning-only does not remove R17's correction and overlay-preview obligation. R22 raw observations and sample-driven analytical carry-forward remain distinct; never carry values through unestablished continuity.

R8 renames map robot-scoped identity only, not meaning/unit/type conversions. Desktop and CLI share interpretation rules and query-start consistency.

## Implementation Choices and Handoff

The twelve accepted behavior proposals close the previously identified first-release alignment, recovery, setup and history workflow gaps. History's independent sidebar placement is the current accepted baseline, revisitable later.

- Implementation choices: exact CLI syntax, alignment-confidence thresholds, content fingerprint encoding and cross-robot duplicate resolution controls, query naming rules, field insertion, filter controls, startup/tab restoration, splitters and storage breakdown. Preserve the accepted behavior above when selecting these details.
- Visual/native verification: literal tokens, final typography/scaling, minimum window dimensions, overflow, keyboard/chart equivalents and accessibility baseline remain provisional or unverified. Validate egui/eframe and egui_plot on Windows, Linux and macOS; mock acceptance is not evidence of native conformance.
- Candidate convenience: AdvantageScope handoff needs feasibility and unavailable-viewer behavior before inclusion. Folder access is required independently.
- Initiative R8/R10/R13/R14/R17 and R25-R30 now incorporate the accepted UX. Preserve these requirement links when splitting implementation work.
- Required follow-on: design R23-R24 shared-data/account/sync and browser-link read/interact/copy/extend journeys separately. First-release external analysis sharing remains manual; the local alignment report does not implement R24.
