---
id: 8
type: story
title: "Search and reuse execution history safely"
parent: epic-agent-knowledge
covers: [R4, R7, R9, R10]
after: [2]
refined: true
hitl: false
risk: high
---

# Search and reuse execution history safely

## Description

Add shared durable execution lifecycle and desktop/CLI history search, inspect, open-as-draft and explicit rerun. Own interrupted/pre-snapshot/persistence-failure semantics, SQL/context identity, first-write safety and backup compatibility; protect current SQL and previous-result labels. Follow knowledge schema work in the shared persistence lane.

## Requirements

The following criteria were approved on 2026-11-15.

1. **Shared execution identity** (R4, R7)
   **Given** an explicit desktop or CLI query with its SQL available and a selected library,
   **When** the request is submitted,
   **Then** one execution identity is assigned before SQL validation or snapshot acquisition and is retained through success, rejection, cancellation, timeout or interruption.
   **And** internal catalog/schema/history reads do not create execution history. Argument errors or unreadable SQL files before submission remain command errors, not invented executions.

2. **Durable start and honest save status** (R4, R7)
   **Given** a submitted query,
   **When** its initial history record is written,
   **Then** execute only after that record is confirmed committed; failed or uncertain persistence preserves the SQL and reports that the query has not run.
   **And** uncertainty is reconciled by the same operation identity before another attempt. History-save retry never itself executes SQL.

3. **Inspectable facts and context** (R4, R9)
   **Given** a recorded execution,
   **When** desktop or CLI inspects it after restart,
   **Then** it exposes original SQL, optional submitted name, origin (desktop/CLI), creation/start/end times and duration where known, requested limits, actual outcome and error/limit details, and snapshot identity when acquired.
   **And** absent times or snapshots remain unknown, not fabricated. Retain known robot/session/source identities and captured readable labels, distinguishing requested context from proven contributing context. Arbitrary projections/aggregates do not acquire guessed attribution or hidden predicates; unavailable contribution context is explicit. No result-row archive or historical snapshot retention is promised.

4. **Terminal outcomes and interrupted work** (R4, R7)
   **Given** a running record,
   **When** execution settles or its owner disappears,
   **Then** success (including zero rows or explicitly limited results), failure, cancellation, timeout and interruption remain distinguishable; requesting cancellation alone does not establish its outcome.
   **And** opening another process or exceeding an elapsed-time threshold cannot mark a live run interrupted. Recovery establishes that its owning execution is no longer active before recording interruption. If the terminal outcome was never committed and cannot be recovered, show it as unknown after interruption rather than guessing success/failure; retain any known snapshot and original identity.

5. **Failure-safe finalization and retry** (R4, R7)
   **Given** a query that has settled,
   **When** saving its terminal history state fails or its commit acknowledgement is lost,
   **Then** the caller retains the actual query result/error separately from history-save status and preserves the complete finalization input for recovery; it never claims an unconfirmed state was saved.
   **And** retrying identical finalization input with its stable operation identity returns the committed outcome without duplicate records or another query. Changed-input identity reuse and stale/conflicting transitions are rejected without overwriting prior committed state. Cancellation cannot prevent the bounded finalization/recovery attempt. Recovery input survives process restart, with an explicit error if even recovery retention fails.

6. **Bounded search and inspection** (R4, R10)
   **Given** history from both interfaces in one library,
   **When** the user searches in desktop or CLI,
   **Then** case-insensitive literal text search matches SQL, optional name and retained context labels/identities; filters support outcome and robot/session/source identity, and newest-first results use execution identity to break time ties.
   **And** results are bounded, disclose more matches and allow retrieving older matches without silently dropping them. Context filters preserve the requested-versus-contributing distinction. Loading, no history, no matches, missing record and read failure remain distinguishable; desktop retry retains filters and selection. Search and inspection execute no stored SQL.

7. **Open safely and run explicitly** (R4, R7, R10)
   **Given** a selected historical execution and the current desktop SQL buffer,
   **When** the user chooses Open in SQL,
   **Then** its exact SQL is proposed for the existing buffer without execution; replacing unexported edits uses the existing loss confirmation, Cancel retains them, and replacement is blocked during an active query.
   **And** a subsequent explicit Run executes the visible SQL against current inputs, records a new execution linked to its source history entry, and leaves the original unchanged. CLI provides equivalent inspect/export-SQL and explicit rerun actions; missing inputs fail normally without silently substituting sources. History never restores old rows as a newly executed result.

8. **Preserve current result behavior** (R7, R9, R10)
   **Given** an existing desktop result and editable SQL,
   **When** history is opened, a rerun fails/cancels, or history persistence fails,
   **Then** SQL edits and the previous result retain their own identities and existing changed-SQL/changed-input labels; no automatic rerun occurs.
   **And** history bookkeeping alone does not falsely report changed telemetry or invalidate the starting view. Concurrent desktop/CLI activity preserves snapshot consistency, exact typed results, existing limits and cancellation behavior.

9. **Compatibility and recovery from the first write** (R4, R7)
   **Given** a supported existing library or backup,
   **When** history storage is first prepared or a backup is restored into a separate library,
   **Then** atomic schema preparation preserves existing telemetry/knowledge and identities; restored history retains SQL, context, outcomes, links and retry identities without external report files.
   **And** read-only history inspection does not silently migrate an older library. Unsupported versions, interrupted upgrades and corrupt backups cannot publish partial state or alter the existing library. Restored nonterminal records do not claim their original query resumed. Document and verify the prior supported backup compatibility path.

## Boundaries

- Consume the epic's query, catalog-placement, shared-core and CLI contracts. Preserve API envelopes and cancellation/timeout distinctions while exposing query outcome and history-save outcome separately.
- This story supplies desktop/CLI history; fresh installed-agent history journeys belong to 5.3 and release acceptance to 5.6. Existing 5.1/3.7 human acceptance remains separate.
- Keep one temporary SQL buffer and standard egui controls. No report browser, saved workspace, result-row store, analysis-group entity, automatic replay, history editing/deletion or retention policy is introduced.
- Physical schema, command spelling, resource bounds and owner-liveness mechanism are implementation choices; document them and prove the observable concurrency/failure rules with small fixtures.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements R4/R7/R9/R10 and Constraints
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, Story 5.8 and Evidence and limits
- contract — docs/interpretation-handoff.md, Query results and snapshots; Recovery and package evidence
- persistence precedent — docs/knowledge-handoff.md, schema compatibility, operation reconciliation and backup restoration
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md, Layout & Spacing and Components
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, SQL states and Interaction Primitives; history-specific layout is recorded below

## Notes

- Decision: 2026-11-15 — User approved this refinement and the initial-save policy: block execution when its initial durable record cannot be confirmed, retaining SQL. Criteria 1–9 settle the history/search, interrupted-run and persistence/retry contracts; implementation remains a separate step.
- Decision: 2026-11-15 — User approved a History button within SQL opening a standard egui window with search, outcome/context filters, selectable results and details. Open in SQL acts on the selected record; Run remains in the existing editor. This extends the existing design without a separate UX exploration.
- Risk: high; lost execution identity or misleading outcomes can cause incorrect reuse and duplicate execution. Retain the approved high-risk classification.
- Verification beyond criteria: independently compare a tiny fixture's expected execution ledger with desktop/CLI outputs across pre-snapshot rejection, cancellation, timeout, process termination, lost commit acknowledgement and concurrent live runs; prove that persistence retries execute no SQL and history writes alone do not trigger changed-telemetry labels.
- Waits on story 5.2 because: history shares its schema/persistence lane. Story 5.2 is built and in review as of 2026-11-15; this refinement changes no prerequisite or acceptance status.
- Validation: 2026-11-15 — Independent Ticket check passed: criteria, references, architecture consistency and prerequisite verified; no unresolved blockers or dependency/order diagnostics. The board lists 5.8 as ready to start; implementation has not started.
