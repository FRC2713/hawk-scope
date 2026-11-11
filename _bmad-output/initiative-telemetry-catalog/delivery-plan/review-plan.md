# Draft tree and dependencies review

Reviewed 2026-11-10 against the Product Owner Tree and Dependencies checks, current initiative R1–R30, proposed TOML, implementation plan and architecture AD-1–AD-12. This is a proposed split outside the active tree, not a ready-to-build ticket set. No active tickets, epic envelopes or historical spike status were changed.

## Result

The six-outcome split is coherent and covers all thirty requirement IDs. The ordered lane avoids undeclared parallel ownership of core/schema/UI files. Keep R23–R24 as required follow-on epics, separate from offline release completion. **Three fixes** make prerequisites and shared ownership concrete before promoting/refining the split; **two suggestions** improve story readiness. Split approval is the one outstanding **ask**.

## Fix

1. **Give shared decision gates an accountable owner and output.** The introduction and story 1.1 depend on “Decision gates,” but neither draft artifact assigns delivery of storage adoption, process/transaction coordination, query boundary or build matrix. Story 2.1 then gates shared query shapes after 1.1 already executes raw SQL; story 4.1 gates structured CLI compatibility after three increments consume the CLI. Architecture AD-6/AD-9/AD-12 requires shared coordination and mutation contracts before dependent implementations, not independently selected later. Assign the opening epic responsibility for producing the gated contracts, with explicit evidence/decision outputs and dependencies. Separate the minimal raw-query/CLI contract needed by 1.1 from later analytical-view and agent-specific extensions. The contracts need not become a separate horizontal epic or repeat completed experiments.

2. **State shared requirement portions and handoffs explicitly in both artifacts.** R4 appears in epics 2/3, R5 in 1/4, and R10 in 1/3. The prose mostly explains this, but TOML descriptions only repeat titles and `after.needs` repeats “Integrated previous increment and shared core contracts.” Add the actual handoffs: 1 supplies core robot/import/discovery/raw-query CLI and shell; 2 supplies interpretation and query APIs; 3 supplies saved-analysis/execution APIs and reusable workspace; 4 supplies skills/knowledge. Also name early responsibility for cross-cutting R7/R21/R29: robot-scoped identity, committed publication and safe raw queries must constrain epic 1, even though complete interpretation/concurrency/recovery acceptance belongs to later epics. Story 2.5 should finish and verify starting-view behavior for the expanded model, not introduce the first safe lifetime/transaction design after earlier packages ship. Retain one accountable owner per full requirement and state contributions rather than duplicating ownership vaguely.

3. **Allocate retained-source and operational acceptance before the catalog package ships.** Epic 1 owns R20, but its checks prove retained bytes/restart, not regeneration when original external paths are unavailable. Story 4.6 mentions retained-source verification only at final handoff. Assign the regeneration check to 1.8 or an earlier appropriate entry and consume that verified capability in 4.6. Also explicitly assign the architecture's pre-release storage-lifecycle gate (archive/deduplication, cleanup with active readers, backup/restore and upgrade/diagnostic policy) to opening-epic planning/delivery; decide the supported minimum policy rather than silently adding a general backup or migration feature. This closes a hidden operational prerequisite in Architecture “Deferred” and “Evidence and Remaining Validation.”

## Suggest

1. **Tighten the first story of each epic when slicing.** Story 1.1 is a meaningful vertical tracer across desktop/core/storage/CLI and platforms. Story 2.1 should state its initial analytical fixture uses known same-recording/reference continuity; otherwise its check can appear to require alignment supplied only in 2.3. Story 3.1 runs a query but does not yet traverse saved-analysis/execution persistence, and 4.1 does not traverse knowledge. A minimal persisted saved query/execution or sourced note can make those epics' opening tracers touch their new layers without implementing all later features. This is refinement guidance, not a reason to invent more epics.

2. **Make story gates concrete as readiness work.** The table checks are useful runnable intentions, and every implemented epic closes with a cleanup-only sweep and packaged increment. Before executable leaves are created, identify real fixture sources, expected analytical rows, fault-injection mechanism, platform runners and the accepted budgets; include any user-run setup as a human-in-the-loop step. Keep follow-on epics unrefined until their UX/access/hosting contracts exist. Do not convert example data or unselected DuckLake/marimo directions into prerequisites.

## Ask

- **Approve the six proposed outcome boundaries and serial delivery order after the fixes above.** This is the split decision, not permission to start implementation or adopt storage. No further scope question is forced by this review. On approval, create the epic envelopes and active tree, record the opening platform/tracer and sequencing decisions, resolve concrete references, and run `tickets.py status` on the new tree. Reconcile the existing historical GPUI spike structurally without marking it completed or making it the production baseline.

## Coverage and applicability notes

| Accountable epic | Requirement IDs |
|---|---|
| 1 — local catalog | R1–R3, R5 (base CLI), R9–R11 (catalog/platform portion), R15–R16, R18, R20, R25, R28, R30 |
| 2 — trusted analysis | R4 (query engine/interpretation), R7–R8, R17, R21–R22 |
| 3 — analysis workspace | R4 (query workspace), R10 (analysis composition), R13–R14, R26, R29 |
| 4 — agents/knowledge | R5 (agent-facing completion), R6, R12, R19, R27 |
| 5 — shared data | R23 |
| 6 — shared analysis | R24 |

All proposed `covers` IDs exist. The serial epic graph is acyclic and ordered; stories also form forward chains with cleanup after preceding features. The lane is an explicit collision-management choice, not a claim that every preceding feature is an intrinsic technical prerequisite. Follow-on 6 consumes shared-data capability from 5; no provider, runtime or native embedding is selected.

Architecture provides the shared semantic home. Native platform setup is correctly first; GPUI remains experimental reference evidence. Source-backed units have homes: decoders/catalog/storage (1), mappings/alignment/raw and analytical queries (2), editor/charts/saved analyses/history (3), CLI skills/knowledge/viewer (4), shared data (5), browser handoff (6). AdvantageScope remains an optional touch point, not an invented required integration.

Epic-envelope Outcomes/Done when/Boundaries/companions, parent-to-child requirement references and active-tree status checks are not yet applicable because the user has not approved the split. Their absence is not a defect in this draft. The parent reports the active tree contains only the historical spike; this review does not claim a new production tree was validated by the CLI. No implementation evidence or closure claim was assessed.

## Parent disposition

All three Fix findings applied to the proposal: opening-epic gate owners/outputs, explicit overlap and handoff descriptions in both artifacts, and source-regeneration/lifecycle checks before catalog delivery. Both suggestions recorded as executable-entry refinement gates. Split approval remains pending; no implementation or active production tree started.
