---
id: 6
type: story
title: "Verify the first-release handoff"
parent: epic-agent-knowledge
covers: [R1, R2, R3, R4, R5, R6, R7, R8, R9, R10]
after: [5, "3.7"]
refined: true
hitl: true
risk: high
---

# Verify the first-release handoff

## Description

Package both skills and verify installed Windows import/query/report/history/knowledge plus current desktop recovery. Consolidate pending Epic 3 native acceptance with a person, preserve Linux/macOS release checks and exclude deferred native workspace acceptance.

Deliver reproducible packages and an evidence-backed handoff for the epic's existing behavior. A person enables each installed skill in a fresh conversation, performs the Windows desktop acceptance and records the results. This story integrates delivery checks; feature contracts remain with their owning stories.

## Requirements

Verify: From an installed package, demonstrate both agents answering and producing offline reports across a rename, history explicit rerun and later scoped recall; record person-performed Windows desktop acceptance and failure checks, plus honestly outstanding release-platform checks.

1. **Identify and exercise the delivered packages** (R1, R3)
   **Given** stories 5.5 and 3.7 are in review or done and their outstanding acceptance obligations are listed,
   **When** the Windows application and shared skill bundles are prepared in new directories outside the checkout,
   **Then** the handoff identifies their source state, executable/runtime and file hashes, fixture hashes, required interpreter and supported agent setup, with reproducible packaging and verification commands.
   **And** the installed application uses its bundled runtime and both installed skills resolve their companions and helpers without the checkout. Missing dependencies or changed bundle contents fail visibly; existing installations are not overwritten. Separate application and skill bundles are acceptable when their pairing and setup are explicit.

2. **Prove both installed agent workflows** (R1, R2, R3, R9)
   **Given** small independent expected-result fixtures and separate installed Codex and Claude Code workspaces with the desktop closed,
   **When** a person enables each skill and runs fresh conversations covering the approved general, match and robot question set and requested import,
   **Then** retained loading evidence, versions, prompts, commands, responses and answers prove discovery, explicit library/context selection and actual bounded queries, including a field rename and mixed import outcomes.
   **And** an independent reviewer compares answers and executed SQL with the fixture oracle, preserving exact values, nulls, duplicate observations, source origins, continuity and limits. Empty results, rejected queries and unavailable evidence remain distinct; failed attempts and recovery remain visible. Answer keys stay outside agent workspaces and prompts. Injected skill text, version probes or process exit zero do not satisfy this criterion.

3. **Deliver reports that remain useful offline** (R2, R3, R7, R8, R9)
   **Given** each installed agent has executed the fixture queries,
   **When** it creates a report and a moved copy is opened in an actual browser with network access blocked and the library/CLI unavailable,
   **Then** findings, charts, exact embedded results, executed SQL, creation time and source context agree with the independent expectations; conversion limits and unknowns remain visible, no external asset request or query occurs, and browser/version evidence is retained.
   **And** a second report leaves the first unchanged. A forced destination failure and filename collision preserve prior files and retained input without a completed-looking partial report. Use the output, size and no-overwrite rules owned by story 5.7.

4. **Verify history reuse against current inputs** (R4, R7, R9, R10)
   **Given** installed desktop and CLI executions with success, failure, cancellation and interrupted outcomes,
   **When** history is searched after restart, opened in SQL and explicitly rerun after a fixture input changes,
   **Then** the original SQL, context and outcome remain intact; opening executes nothing and protects existing edits, and the deliberate rerun creates a distinct linked record using current inputs. Both agents demonstrate search and explicit reuse.
   **And** an installed persistence-failure/retry check distinguishes query outcome from save outcome, retains recoverable SQL, and proves save retry never executes. Initial-save failure prevents execution. Reuse the history owner's interruption and fault fixtures; do not imply stored historical rows or reproducible old snapshots.

5. **Verify scoped knowledge and read-only inspection** (R5, R6, R7, R10)
   **Given** sourced knowledge created through each installed agent and distractor notes for another robot or season,
   **When** a later fresh conversation recalls and refines applicable knowledge and a person inspects it in the desktop,
   **Then** recall excludes inapplicable notes, preserves independent source evidence and inferred/confirmed status, and a stale concurrent refinement retains the submitted input without overwriting the committed revision.
   **And** desktop inspection exposes source/applicability/status without editing or executing queries; loading, empty, no-match and read-error states remain distinct and retry retains filters. Use the approved 5.2 and 5.4 contracts rather than adding a maintenance UI.

6. **Complete the Windows native acceptance record** (R7, R9, R10)
   **Given** the delivered package, comparison fixtures and pending story 3.7 native checklist,
   **When** a person performs that checklist and the current desktop history/knowledge/recovery journeys,
   **Then** the handoff records tester, date, package-manifest hash, OS, display scaling and per-step pass/fail evidence, including exact-value inspection, reviewed alignment, preserved raw results, changed-input notices, Previous result identity, cancellation, edit protection and close/reopen.
   **And** concurrent desktop/CLI changes and a recoverable write failure preserve prior committed state and recoverable input. Errors and truncation remain visible. Automated or agent-operated inspection does not close a person-performed gate; missing or failed steps remain unmet, and earlier ticket status is not silently changed.

7. **Carry durable records through recovery** (R4, R5, R7, R9)
   **Given** the installed fixture library includes telemetry, mappings/placement, history, knowledge and retained retry inputs,
   **When** it is backed up and restored to a new destination with external logs and report files unavailable,
   **Then** independent comparisons confirm the original typed evidence, identities, context, outcomes and knowledge revisions/applicability survive under the current compatibility contract; no query is resumed or silently rerun.
   **And** unsupported or corrupt input cannot publish a valid-looking restored library. Reports remain ordinary files outside catalog backup obligations. Reuse the owners' upgrade, regeneration and archive fixtures without inventing a new storage format.

8. **Publish an honest acceptance handoff** (R1–R10)
   **Given** the final packages and all prerequisite evidence,
   **When** delivery verification is summarized,
   **Then** each criterion links to exact commands or human steps, tested source/package state, executed counts and results; deterministic checks, agent behavior, independent answer review and person-performed acceptance are recorded separately.
   **And** unchanged supported evidence may be reused with its scope and source identity; summaries alone, zero-match runs and evidence invalidated by later changes do not count as passing. Rerun affected checks and callers after fixes, then required broader checks after review fixes settle. Retain Linux x64 and Apple Silicon macOS release build/runtime/native/packaging checks, recording each as passed, failed or not run; Windows relocation proves neither clean-host operation nor network isolation. Missing Windows acceptance prevents a completed handoff; outstanding platform checks remain explicit release-preparation obligations.

## Boundaries

- Preserve shared CLI/query authority, exact encodings, explicit context, snapshot identity, cancellation and current compatibility rules. Agent model access is separate from offline local query/report behavior.
- Preserve Catalog/SQL, one temporary SQL buffer, explicit Run, previous-result identity and current loss protection. Consume the existing design and the approved history/knowledge story details; no UI redesign is required.
- No native chart editor, saved workspace, report registry/browser, in-app chat, cloud service, hosted report or paid benchmark requirement. Missing feature scope discovered during acceptance is recorded for separate work; never weaken the oracle to pass delivery.
- Application and skill packaging, bounded acceptance automation, instructions and evidence are the implementation scope. Reuse prerequisite fixtures and acceptance records rather than rebuilding their test systems.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements, Constraints, Done when and Boundaries
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, Story 5.6 and Evidence and limits that matter
- handoff — docs/interpretation-handoff.md, Recovery and package evidence; Person-performed native acceptance
- handoff — docs/agent-skills.md, Query setup and acceptance; Offline analysis reports; Requested imports and historical reuse
- handoff — docs/history-handoff.md, Desktop; Recovery and backups; Verification scope
- handoff — docs/knowledge-handoff.md, Verification and recorded evidence limits
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md, Components and Layout
- design — _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, State Patterns and Responsive & Platform, as scoped by the epic's approved agent-first decision
- prerequisite — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-refactor-sweep.md, Requirements and handoff obligations

## Notes

- Decision: 2026-11-15 — User deferred story 5.3's person-performed testing to this end-of-Epic-5 handoff. Explicitly complete its six bounded journeys in both installed agents with independent answer/SQL review, fresh recall workspaces, original history/report preservation and retained failed attempts. Reuse the 5.3 plan's verified evidence where still applicable, prepare clean fixtures against the final packages, and keep human acceptance pending until actually performed. This deferral unblocks 5.3 implementation status; it does not waive these checks or the separate 3.7 native acceptance.

- Decision: 2026-11-15 — User approved criteria 1–8, high risk and committing this refinement. Implementation remains a separate step.

- Risk: high, retained from the entry; an incomplete package or misleading acceptance claim could ship plausible wrong answers or unsafe recovery. Beyond the criteria, require an independent review of the final evidence-to-package mapping and all outstanding acceptance claims before release.
- Validation: 2026-11-15 — Independent Ticket check passed with no required fixes. `uv run .agents/skills/bmad-agent-po/scripts/tickets.py --project-root . status _bmad-output/initiative-telemetry-catalog` exited 0 with 25 tickets and no dependency/order diagnostics for this draft. References resolve; no implementation tests were run for this documentation-only refinement. Prerequisites must be rechecked before execution.
- Evidence: 2026-11-15 — At refinement review, story 5.5 is backlog, 3.7 is in review with person-performed acceptance pending; 5.3 is in progress and 5.4 is backlog. Prerequisites are not settled for execution. Re-read final plans and installed guidance after 5.5; working-tree changes in the 5.3 area are not accepted delivery evidence.
- Evidence: 2026-11-15 — Current application and skill packages are separate. Knowledge/history implementations and report helpers exist; the epic's earlier note that no knowledge/history CLI exists is historical evidence, not the current implementation baseline.
- Waits on 5.5 because: its final cleanup dispositions and tested source state define the release candidate and remaining acceptance obligations.
- Waits on 3.7 because: interpreted-comparison package evidence and its pending human checklist must be carried into this installed handoff, without claiming that review means accepted.

- Acceptance: 2026-11-16 — User confirmed "done they all work close as passed" after the final remaining-check list. Story 5.6 is done/passed. See the companion plan and `story-verify-the-first-release-handoff-acceptance.json`; remaining human/platform checks are recorded as user-reported passes, with no invented environment metadata.
