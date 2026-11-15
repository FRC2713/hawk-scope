---
id: 4
type: story
title: "Inspect knowledge on demand"
parent: epic-agent-knowledge
covers: [R6, R7, R10]
after: [3]
refined: true
hitl: false
risk: medium
---

# Inspect knowledge on demand

## Description

Add the standard-egui read-only knowledge viewer with source, applicability and inferred/confirmed status, preserving filters and loading/empty/no-match/error distinctions. Do not add a report browser or permanent new navigation shell.

## Requirements

Verify: Inspect CLI-created knowledge in desktop, filter to no matches and force a read failure; source context remains inspectable, filters survive retry and no knowledge editing controls appear.

The following criteria were approved on 2026-11-15.

1. **Inspect on demand** (R6, R10)
   **Given** an open library in Catalog or SQL,
   **When** the user opens Knowledge from the existing More menu,
   **Then** a nonmodal standard-egui window offers search, applicability choices, a list and selected-note details.
   **And** closing and reopening it retains filters within the app session; no knowledge editing, confirmation or deletion controls appear.

2. **Explicit scope and search** (R6)
   **Given** robot-specific, season-specific and global notes,
   **When** the user searches titles/claims with All knowledge, a robot, or a season selected,
   **Then** All knowledge explicitly inspects all scopes; robot and season choices follow story 5.2 criterion 2 exactly, with the active choice visible and no hidden Catalog-selection filter.
   **And** the initial choice is All knowledge. Bounded results disclose that more matches exist and allow narrowing the search; they do not claim to be the complete set. Contradictory notes remain separate.

3. **Claims and evidence remain inspectable** (R6)
   **Given** a selected saved note,
   **When** the user inspects it,
   **Then** its title, complete claim, applicability and Inferred or Confirmed status are readable, with revision, creation/update times, assumptions/limits, source excerpts, attribution/capture time and any confirmation evidence available in details.
   **And** retained telemetry evidence exposes executed SQL, available run/snapshot and robot/session/source identities, exact typed values, original outcome and limits, including excerpt labels. Long content remains selectable and scrollable. Missing original documents or moved reports do not hide retained evidence or imply fresh verification.

4. **Loading, empty and no matches differ** (R6)
   **Given** a library whose knowledge is loading, absent, or excluded by the current search/scope,
   **When** the viewer loads its list or selected details,
   **Then** it shows local loading feedback until the outcome is known, No knowledge only for a successfully established empty library, and No matching knowledge for an empty filtered result in a nonempty library.
   **And** a read failure never appears as empty success. A note hidden by changed filters clears its details rather than substituting another note.

5. **Recover without losing context** (R6, R7)
   **Given** entered filters and optionally a previously loaded list or note,
   **When** a list or detail read fails and the user chooses Retry,
   **Then** the affected surface explains the failure and relevant recovery, retains the filters and retries the requested read.
   **And** retained content is explicitly last loaded, never presented as a fresh successful result. Failure to load one note does not display another note's details under its title.

6. **Refresh concurrent changes coherently** (R6, R7)
   **Given** a note loaded in desktop while a CLI caller commits a refinement,
   **When** the user chooses Refresh,
   **Then** the current committed record can be inspected with the same filters and selection when still applicable; a now-hidden or missing selection is cleared with an explanation.
   **And** claim, scope, status and evidence shown together belong to one committed revision. Obsolete background responses cannot replace a newer search or selection. A failed refresh follows criterion 5.

7. **Read-only, usable desktop integration** (R6, R7, R10)
   **Given** user-authored SQL, an active query or a previous result,
   **When** the user opens, searches, inspects, refreshes, retries or closes Knowledge,
   **Then** SQL edits, query cancellation, result identity and changed-input labels remain intact; inspection neither executes stored telemetry SQL, creates execution-history records nor mutates knowledge. Unsupported library schemas produce an actionable read error rather than a viewer-triggered migration.
   **And** search, scope, selection, details and recovery are keyboard-accessible with labeled controls, visible focus and local scrolling at reduced window sizes and Windows scaling. Background completion does not steal focus.

## Boundaries

- Consume story 5.2's shared knowledge records and applicability rules; this story owns only read support needed for desktop inspection and its states. Do not reinterpret confirmation or broaden a note's scope.
- Preserve existing navigation, import, history and SQL behavior. Add no permanent destination, report browser, embedded browser, automatic rerun, semantic search, knowledge maintenance or revision-history browser.
- No status filter, pagination system or cross-launch viewer-state persistence is required. Search bounds must remain honest; filters must not silently operate on only a truncated subset.
- Keep existing person-performed acceptance and release-platform obligations separate. This story can be verified with agent-operated native inspection and focused automated checks.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements R6/R7/R10 and Constraints
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-persist-and-retrieve-scoped-knowledge.md, criteria 1–5 and Boundaries
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md, Layout & Spacing and Components
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, State Patterns, Interaction Primitives and Accessibility Floor
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, Story 5.4 and incompatible contracts

## Notes

- Decision: 2026-11-15 — User approved criteria 1–7, medium risk and committing this refinement. Keep More → Knowledge as a nonmodal window for now, after considering a permanent tab; begin with explicitly labeled All knowledge. Preserve the existing dependency on 5.3. Implementation remains a separate step.
- Validation: 2026-11-15 — Independent Ticket check passed against the epic, cited references and architecture with no required fixes. Epic status reported no drift, cycles or dependency/order conflicts. Story 5.4 remains backlog and is not ready to build while 5.3 remains backlog/unrefined. Documentation-only refinement; no implementation tests run.
- Risk: medium, retained from the entry; misleading applicability or stale evidence could mislead analysis, while inspection itself cannot change records.
- Waits on story 5.3 because: the approved delivery order completes broader agent knowledge workflows before desktop inspection. It remains backlog, not review/done; refinement does not authorize starting this story or change that dependency.
- Verification: Use a small CLI-created fixture with two robots in one season, a robot in another season, global/season/robot notes, both statuses and independently expected search membership. Inspect exact large integer/null evidence and a source whose original file is unavailable. Exercise empty library, no match, delayed load, list/detail failure and retry, and concurrent CLI refinement while filters/selection change. Record rendered Windows keyboard, scaling and long-content inspection plus SQL-preservation checks; never count unrun checks as passing.
