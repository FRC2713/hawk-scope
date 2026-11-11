---
id: 1
type: spike
title: "Can GPUI support Hawk Scope's desktop and CLI workflows?"
parent: backlog
covers: [R11]
after: []
assignee: ""
refined: true
hitl: false
risk: medium
---

# Can GPUI support Hawk Scope's desktop and CLI workflows?

## Description

Build a small executable prototype to answer the remaining framework questions from the GPUI research. Hawk Scope's architecture, UX design, and production desktop stories wait on this answer. Exercise the catalog, SQL, charts, and history workflows with deterministic sample telemetry; this spike does not deliver production ingestion or satisfy the initiative's release requirements.

Record the answer in `../initiative-telemetry-catalog/gpui-feasibility-results.md`, relative to this ticket. Recommend adopting GPUI, retaining it conditionally pending named checks, or falling back to egui. A documented failed experiment is a valid spike outcome; unexecuted checks are not passes.

## Approach

1. Recheck compatibility and pin a coherent GPUI and component dependency set. Keep the query/sample-data layer independent of UI types and document reproducible setup.
2. Implement one provisional workbench and a headless CLI in the same executable, backed by the same sample query service. Use a real local SQL engine; do not simulate query results from fixed strings.
3. Exercise chart correctness, query execution, cancellation, result limits, and headless dispatch. Capture a rendered screen if the available desktop environment permits it.
4. Configure native build jobs for Windows, Linux, and macOS. Run the checks accessible from this environment and distinguish configured jobs, successful builds, and observed launches.
5. Publish the evidence and recommendation against the existing egui research baseline. Stop at this prototype and decision report; do not build a second full UI or broaden into production features. No elapsed-time estimate is imposed.

## Acceptance Criteria

1. **A reproducible, pinned GPUI application has an explicit three-OS build path.**
   Verify: Setup instructions identify crate versions/revisions, toolchains, native prerequisites, and a proposed CPU/OS runner matrix. Build automation covers Windows, Linux, and macOS. The results report lists commands and outcomes for each platform, marking unavailable runners and launch checks as unverified. Any compile blocker has its diagnostic and attempted resolution recorded.

2. **One workbench connects catalog selection to real SQL results, charts, and history.**
   Verify: With a deterministic fixture containing at least two robots and two sessions per robot, a user selects a session, edits and executes SQL, sees a tabular result with robot/session context, plots numeric telemetry over time, and reruns an earlier query from history. An invalid query produces a visible error and a subsequent valid query succeeds. Empty results have a clear empty state. History may be in memory for this spike.

3. **The same executable supports useful headless operations.**
   Verify: Document and run CLI commands for catalog discovery and SQL queries with machine-readable output. CLI execution does not initialize a GUI or require a display. Check output redirection, nonzero exit status for invalid SQL/arguments, and interruption of a long query; record observed Windows console behavior. Compare at least one CLI result with the desktop's query service result.

4. **Time-series rendering respects telemetry time and recording boundaries.**
   Verify: A deterministic chart fixture includes irregular sample intervals, missing values, two recordings, and a known constant offset. The chart uses numeric elapsed time rather than equal point spacing, breaks lines across explicit gaps/reset boundaries, and displays the two recordings with labels. An offset control shifts one recording by the supplied amount without changing raw timestamps. Record expected and observed coordinates or equivalent test evidence plus a visual check when available. Document whether native components suffice or custom plotting is necessary.

5. **Queries do not lock the desktop or grow result memory without a bound.**
   Verify: A deliberately expensive query runs off the UI thread, can be cancelled, and permits a subsequent query. Result transfer has an explicit row limit and a visible truncation indication. The report names fixture sizes, records available timing/memory measurements, and distinguishes measured responsiveness from source inspection. No production performance target is inferred from synthetic data.

6. **The framework recommendation follows the measured evidence.**
   Verify: `../initiative-telemetry-catalog/gpui-feasibility-results.md` records exact dependencies, run commands, test outcomes, platform limitations, chart behavior, screenshot location where available, and outstanding risks. Compare GPUI findings with the cited egui baseline, identify any reasons to prefer the fallback, and state what remains before unconditional adoption. Do not declare GPUI adopted solely because CI files exist or a single platform compiles.

## Boundaries

- Refer to the parent for product scope and constraints. This ticket investigates R11 and samples workflows relevant to R3-R5, R10, R13-R14, R17-R18; it does not close those production requirements.
- No production WPILog/Hoot/REVLOG ingestion, schema rename engine, agent skills, in-app chat, OpenRouter, JavaScript runtime, or arbitrary agent-generated UI.
- Do not silently replace GPUI with egui. Report a GPUI failure and fallback recommendation with evidence.
- Build automation is a deliverable; publishing, pushing, and acquiring remote runners are not required or authorized by this ticket.

## References

- parent — _bmad-output/backlog/backlog.md
- research — _bmad-output/initiative-telemetry-catalog/research-gpui-desktop-framework/research-gpui-desktop-framework.md, Proposed prototype and downstream use; Directional comparison.
- provisional design — this ticket, Notes.

## Notes

- Decision: 2026-11-06 — User authorized writing this prototype ticket and delegating its implementation, following the proposed catalog/SQL/results/chart/history, shared executable, three-platform, and telemetry correctness scope. No further kickoff approval is needed.
- Provisional design: Use a left robot/session sidebar; a main area with SQL input and Run/Cancel actions above the results; a time-series chart below; and a compact recent-query list. Show the selected robot/session, query errors, row limits, and offset with units. Use readable typography, consistent spacing, and a restrained theme. This supplies layout direction for the approved basic prototype; production UX design follows the framework evaluation.
- Risk: Medium because a misleading positive result could commit later desktop work to an unsuitable framework. Keep unavailable checks explicit and separate recommendation from adoption.
- Investigation: Choose and document a provisional native runner/CPU matrix during implementation; it is not a commitment to release minimum OS versions or single-host cross-compilation.
- Investigation: Use synthetic fixtures for reproducible checks and label their limits. Real mixed-log validation belongs to later ingestion and synchronization work.
