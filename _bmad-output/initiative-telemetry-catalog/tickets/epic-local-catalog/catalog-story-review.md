# Local catalog draft story validation

Reviewed 2026-11-10 using the PO Ticket, Set and Dependencies checks.

Verdict: **Pass for draft breakdown review; not ready for implementation.** The epic remains `refined: false`, the local architecture remains draft, and the first entry carries the shared-contract and breakdown-review gate. No leaf stories or implementation plans exist.

## Evidence and coverage

- Read the consolidated epic, its draft story index, initiative requirements, local and parent architecture, accepted UX and rendered PO check/ticket instructions. Historical GPUI code is not treated as production adoption.
- Ran `uv run .agents/skills/bmad-agent-po/scripts/tickets.py --project-root . status _bmad-output/initiative-telemetry-catalog`: 11 planned stories; no unpinned prerequisites, undeclared prerequisites or order conflicts. The dependency chain is acyclic, ending at 2.11.
- All 15 epic requirements have implementation ownership before the final verification story. Shared covers describe distinct increments; final 2.11 verifies the integrated outcomes rather than supplying missing features.

| Requirements | Implementation ownership |
| --- | --- |
| R1-R2 formats and robot/session identity | 2.1 baseline; 2.2 duplicate/publication extension; 2.3 Hoot; 2.4 REV; 2.5 mixed intake |
| R3-R4 discovery and headless raw query | 2.1 baseline; 2.3-2.5 format/choice extensions; 2.6 completed discovery |
| R5-R7 naming, catalog shell and native framework | 2.1 baseline; 2.5-2.6 complete catalog workflows; 2.11 installed acceptance |
| R8-R9 Hoot/REV rules | 2.3-2.4 core support; 2.5 mixed review; 2.7 regeneration |
| R10 platform delivery | 2.1 Windows native baseline and human launch verification; 2.11 Windows installed handoff; Linux/macOS verification deferred to release preparation |
| R11 retained sources and regeneration | 2.1 retention; 2.2 failure safety; 2.7 regeneration; 2.8-2.9 lifecycle |
| R12-R14 practice metadata, import recovery and storage access | 2.2 core outcomes; 2.5 review/recovery; 2.6 discovery and storage access |
| R15 backup/restore and retention | 2.7 regeneration prerequisite; 2.8 backup/restore; 2.9 safe reclamation |

The accepted SQL-owned selection and read-only boundary, robot isolation, offline shared core, per-file publication, managed-source retention, and copied-file assumption are preserved. No live-recording detection or waiting workflow was added. Later interpretation, workspace, knowledge and cloud ownership remains unchanged.

## Finding resolved during review

The first draft of 2.1 described minimum safe publication and source identity, while 2.2 explicitly introduced duplicate checks. That wording could invite a tracer that publishes duplicates before the follow-up story. The parent corrected 2.1's description and verification to require same-robot content duplicates to skip and unresolved cross-robot matches to remain unpublished from the first write. The final index now agrees with the epic constraints and delivery table; 2.2 extends concurrency, recovery and resolution coverage.

## Dependencies and handoffs

The single lane is justified by common core, schema, decoder, UI and lifecycle code. Decoder stories consume the established publication contract; batch UI consumes their grouping/choice services and 2.2's per-file outcomes. Regeneration precedes restore. Maintenance protects readers and the import/regeneration/backup operations already implemented. The cleanup-only sweep waits for every implementation entry; integrated release follows it and supplies the verified catalog/raw-query/CLI contract to epic 3. No circular handoff was found.

## Appropriately left to refinement

- The first tracer remains the largest risk: finalize physical schema/identity, read-only query/CLI and publication/reader contracts plus native pins, fixtures and budgets before estimating its executable size. It is a valid thin vertical outcome, but do not call it ready while those gates remain.
- 2.9's size depends on the chosen upgrade policy. Its explicit gate requires a split if actual migration implementation is needed; unsupported-version refusal alone is not evidence that a broader migration promise has been fulfilled.
- Cross-robot choices, real Hoot/REV fixtures, regeneration compatibility and backup consistency mechanisms are explicitly gated on the entries that consume them. They need not be invented to approve this draft sequence.
- Detailed acceptance commands, native visual checks and additional high-risk checks belong in pulled/refined stories. Their absence is not a defect in these unrefined entries.

No remaining blocking defect was found in the draft coverage or dependency structure. This review does not finalize the architecture or approve production readiness.
