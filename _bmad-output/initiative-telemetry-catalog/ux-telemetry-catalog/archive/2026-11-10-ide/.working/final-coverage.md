> Historical and superseded on 2026-11-11. See [archive notice](../README.md). This file does not define the current UI or current verification status.

# Final distillation coverage — 2026-11-10

Read the full current memlog, both spines, full initiative, all eleven key-screen HTML bodies and their shared CSS/delta, and empty imports inventory. Used the previously read design spec and all five configured examples; re-read SKILL.md. This is the required final extraction and Pass 1 coverage check, not another optional reviewer dispatch. Both spines remain draft for parent polish/promotion.

## Accepted contract extracted

- Independently collapsible Catalog/Analysis, named tabs, independent History entry outside Analysis, collapsed Advanced/Knowledge. History placement is accepted for now.
- Whole-batch grouping preview, explicit ambiguity handling, per-file recovery, focused robot creation returning to preserved import, post-import practice-only naming/tags/search.
- Unrestricted SQL with optional prefilled filters; explicitly saved SQL plus chart type/axes/series; line/scatter/bar with hover, zoom/pan and series toggles. History opens a fresh draft or explicitly reruns current inputs without overwriting saved work.
- Shared desktop/CLI rename mappings; sourced read-only desktop knowledge. Accepted failed-save/conflict, cancellation/previous-results, chart repair, mapping validation/removal, loading, import and folder recovery.
- Warning-only desktop alignment plus offline CLI-generated candidate HTML before/after overlays and explicit stale-checked CLI apply. No metadata mutation from preview. Gaps/reset boundaries and unknown uncertainty remain visible.

Consolidated two overlapping state/recovery tables into one accepted contract. Removed stale open workflow language, preserved implementation choices and provisional tokens, and extracted robot-form, import-outcome and alignment-report visual composition. No mock files edited.

## Pass 1

| Category | Coverage |
|---|---|
| Flows | Eight Will flows have numbered steps, climax and failure paths. Flow 1 R1–R3/R15–R16/R20; Flow 2 R4/R13–R14/R21–R22; Flow 3 R5–R6/R12/R19; Flow 4 R7–R8/R21; Flow 5 R19; Flow 6 R17/R21–R22; Flow 7 R4/R14/R21; Flow 8 R2/R5–R6/R14/R19. R9–R11/R18 are cross-cutting identity/framework/platform requirements. |
| Tokens | YAML parses; every brace reference resolves. Eleven hex colors; semantic inherited typography; contrast targets and measured opaque pairs retained. Literal tokens remain provisional, rendered native contrast unverified. |
| Components | Twenty identical named rows across visual and behavioral tables. Robot form/import results reuse inputs/actions/status/table rather than invent parallel widgets. |
| States | Shared loading/focus/error/empty/offline baseline plus accepted import, save, query, chart, mapping, knowledge/history, alignment and folder recovery. Setup validation and edited close are specified. Native implementation still needs verification. |
| Visual references | All eleven references linked inline from spines, all links resolve. One precedence statement in DESIGN.md. No imports to reconcile. CLI-only steps are written flows as requested. |

## Surface references

| IA surface | Reference |
|---|---|
| Catalog, session details, storage | key-catalog.html |
| Import review / robot setup / per-file results | key-import.html / key-robot-create.html / key-import-results.html |
| Analysis / query / chart / field help | key-query.html and key-query-new.html |
| History | key-history.html |
| Fields & mappings | key-fields.html |
| Knowledge | key-knowledge.html |
| Local alignment preview | key-alignment.html |
| Representative recovery alternatives | key-recovery.html |
| CLI ingestion, discovery, knowledge/history reuse, candidate generation/apply | Spine-only by requested CLI exclusion; visible alignment report mocked. |

Basic egui forms, individual error variants, and executable chart interactions are specified by tables rather than separate interactive mocks. The robot and recovery mocks illustrate representative layouts, not every state. No browser/native render verification claimed.

## Parent polish/promotion issues

1. `key-import.html` retains Edit name & tags inside ready groups, conflicting with accepted post-import-only session-detail editing. Remove these obsolete controls during promotion; the spine controls.
2. Older mock notes in key-fields/key-query-new/key-catalog still call some now-accepted behavior proposed. Update annotations to distinguish accepted behavior from illustrative literal details. AdvantageScope remains candidate.
3. Catalog button wording is Edit name & tags; experience calls it Edit practice details. Normalize wording during polish without changing the accepted entry/Save/Cancel workflow.
4. Parent reconciled the initiative during extraction: re-read the updated ticket in full. R8/R10/R13/R14/R17 now match accepted UX; R25?R30 cover practice naming, saved analyses, knowledge viewer, import recovery, recovery consistency and storage. Flow 1 now cites R25/R28/R30, Flow 2 R26/R29, Flow 4 R29, and Flow 5 R27. No upstream reconciliation gap remains.

## Remaining scope and verification

No previously identified first-release workflow blocker remains: the twelve accepted proposals close alignment, recovery, setup and reuse gaps. Exact CLI commands, thresholds, duplicate detection, safe partial-file handling, filters/naming, splitters and startup restoration remain implementation choices; implementation must preserve the contract.

Literal styling, keyboard/chart equivalents, accessibility baseline, final scaling/overflow and three-platform native verification remain provisional or unverified; this extraction does not claim release readiness. AdvantageScope handoff remains an optional feasibility decision.

R23–R24 remain required follow-on UX: shared cloud data and browser-link recipient read/interact/copy/extend with explanatory context and rerun/provenance guarantees. They are not offline first-release blockers. The local alignment report is not the R24 shared-analysis workflow. Prior review/validation files are historical snapshots, not a new review of the consolidated pair.
