---
id: 2
type: story
title: "Persist and retrieve scoped knowledge"
parent: epic-agent-knowledge
covers: [R1, R5, R7]
after: [7]
refined: true
hitl: false
risk: high
---

# Persist and retrieve scoped knowledge

## Description

After the query/report path, add shared CLI source/applicability/inferred-confirmed knowledge records and both skill workflows. First writes include revision/conflict handling, schema compatibility and backup/restore; retain independent source evidence when report files move.

## Requirements

Verify: Save a sourced note, recall it in a later conversation in each agent, exclude a different robot/season, reject a stale edit without lost input, and restore the same record and source context from backup.

The following criteria were approved on 2026-11-15.

1. **Sourced notes** (R1, R5)
   **Given** an explicitly selected library and a reusable definition or finding,
   **When** either agent saves it through the shared CLI,
   **Then** a successful response identifies one durable record and its revision, with a title, plain-text claim, assumptions/limits, explicit applicability, inference status, source evidence and creation/update times.
   **And** missing claim, scope or source evidence is rejected without a partial record. Notes are open-ended explanations, not executable templates.

2. **Explicit applicability** (R5)
   **Given** records scoped to one robot, one season, or all robots/seasons,
   **When** recall requests a known robot,
   **Then** it returns that robot's notes, notes for its stored season, and explicitly global notes; notes for another robot or season are excluded.
   **And** season-only recall returns that season's notes and global notes, not individual robot notes. Scope omission is rejected on writes and applicable recall; explicit all-record inspection is available for maintenance and is not presented as applicable recall. Robot identity is the catalog identity, never team number or a guessed name. A conflicting robot/season request is rejected. Broader scope requires supporting source evidence, not automatic generalization from one robot.

3. **Evidence survives external-file changes** (R5, R7)
   **Given** a note based on a user statement, a document, or executed telemetry SQL,
   **When** it is saved and later inspected with the original conversation, document or report unavailable,
   **Then** the catalog still contains the supporting statement/excerpt, its attribution and capture time, and any assumptions or limits.
   **And** telemetry evidence includes executed SQL, run/snapshot identity when available, contributing robot/session/source identities, ordered typed result evidence supporting the claim, and original outcome/limits. An excerpt is explicitly identified as an excerpt and preserves exact values, nulls, types and source context; it must not imply a complete result or guarantee a historical rerun. A path, URL, hash or run ID alone is insufficient. Optional report paths are references, not owned files.

4. **Inference and confirmation** (R5)
   **Given** a newly inferred claim or an edit to a claim, its scope, evidence or limits,
   **When** it is saved,
   **Then** it is inferred unless the request includes an explicit user confirmation of that resulting claim and scope, retained with attribution and time.
   **And** an existing confirmation is invalidated by those substantive edits unless renewed; a title-only edit may preserve it. Successful SQL execution and model confidence never constitute user confirmation. Missing confirmation evidence rejects a request to mark a note confirmed; it does not silently promote it.

5. **Discover and inspect without execution** (R1, R5)
   **Given** saved notes,
   **When** the CLI searches titles/claims within explicit applicability or inspects a record by identity,
   **Then** results expose scope, inference status and revision, and inspection returns the retained evidence and limits without executing stored SQL.
   **And** bounded results disclose when more records exist; empty matches, missing record and read failure are distinguishable. Contradictory notes remain separate, inspectable claims; no automatic merge or choice of truth occurs.

6. **Conflict-safe refinement and retry** (R1, R7)
   **Given** two callers editing the same revision,
   **When** the first edit commits and the second submits its stale expected revision,
   **Then** the second receives a conflict identifying the current revision, the first edit remains intact, and the second's complete submitted input remains available for inspection and deliberate resubmission.
   **And** updates require an expected revision. Create/update requests carry a stable operation identity: retrying identical input after a lost response returns the original committed result without duplicating the record or revision; reusing that identity with different input is rejected. No conflict is resolved through blind retry or silent overwrite.

7. **Failure and concurrent access** (R7)
   **Given** committed records and retained mutation input,
   **When** validation, storage, process interruption or commit-response failure occurs while desktop/CLI access overlaps,
   **Then** readers see complete committed states, earlier committed data survives, and the caller receives either confirmed success, confirmed failure or an explicitly uncertain result that can be reconciled using the operation identity.
   **And** the skill retains the request before writing and reports saved only after confirmation; rejected or uncertain requests remain recoverable. Existing desktop query, cancellation and previous-result behavior continues to work.

8. **Schema compatibility and recovery** (R7)
   **Given** a supported existing library without knowledge records or a library using an unsupported newer schema,
   **When** the new CLI opens or prepares it for knowledge writes,
   **Then** the supported upgrade preserves all prior records and identities and an interrupted upgrade cannot leave a partially usable schema; unsupported versions fail actionably without mutation.
   **And** a backup restored into a separate library preserves knowledge identities, current revisions, applicability, confirmation evidence, source evidence and retry identities, with external sources/reports unavailable. The prior supported backup format remains restorable through a documented compatibility path. A corrupt or unsupported backup does not alter the existing library.

9. **Both installed agents recall and refine** (R1, R5)
   **Given** the installed skill outside the checkout, a small prepared library and a normal analytical conversation,
   **When** each supported agent encounters a reusable sourced finding and later starts a fresh conversation for a related question,
   **Then** it saves and discovers applicable knowledge through the CLI without requiring a remember-this prompt, cites the retained evidence and inference status, and excludes unrelated robot/season facts.
   **And** each agent demonstrates refinement and stale-edit recovery. Retain actual installed-skill loading evidence, prompts, commands and responses; injected skill text or mocked conversations do not substitute for this check. Explicit user confirmation of a fact may be supplied in the fixture conversation and must remain distinguishable from agent inference.

## Boundaries

- Use the epic's shared-core, catalog-placement, CLI envelope and interpretation contracts. Physical schema, CLI flag spelling, and safe resource bounds are implementation choices, documented and tested without silent truncation.
- Preserve ordinary report files, exact query values, attribution, continuity/unknowns and current desktop SQL behavior. Recall never executes saved evidence or treats historical claims as newly verified telemetry.
- Extend installed-skill mutation authority only for these knowledge operations; preserve existing restrictions on import, mapping, alignment and other catalog changes.
- Desktop knowledge inspection belongs to 5.4; execution history belongs to 5.8. This story adds no report registry, semantic/vector search, automatic contradiction resolution, cloud synchronization, deletion workflow, or revision-history browser.
- Existing 5.1/3.7 person-performed acceptance and release-platform checks remain pending independently.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements R1/R5/R7 and Constraints
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, Story 5.2 and Evidence and limits

## Notes

- Decision: 2026-11-15 — User approved criteria 1–9 and committing this refinement: explicit robot/season/global applicability, retained independent evidence, user-attested confirmation, revision-safe repeatable writes, supported library upgrades and backup restoration. This resolves the first-persistence questions; implementation remains a separate step.
- Risk: high; wrong scope or lost evidence can produce plausible incorrect answers. Retain the existing risk classification.
- Verification beyond criteria: independently audit the small fixture's expected recall membership and exact retained evidence, including two robots in one season and another season, then compare both agents' answers against that oracle. Include concurrent stale edits and fault injection from the first durable write.
- Waits on story 5.7 because: the query/report path supplies executed evidence. Its current state is review; no dependency or acceptance status changes are proposed.
- Validation: 2026-11-15 — Independent Ticket check passed: references, criteria, epic/architecture consistency and prerequisites verified; epic status reported no drift, cycles or dependency/order conflicts. Build plan returned to draft with its blocker cleared; implementation has not started.
