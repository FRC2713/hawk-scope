---
title: 'Create self-contained HTML analysis reports'
type: 'feature'
ticket: 7
created: '2026-11-15'
status: done
baseline_revision: 'f0b3bdfe06c3075add70e4047b1bd8d827170f42'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/AGENTS.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-create-self-contained-html-analysis-reports.md'
  - 'C:/Users/wtoth/Src/hawk-scope/docs/interpretation-handoff.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Installed agents can query telemetry but cannot deliver a portable report that preserves exact evidence and protects previous output from failed writes.

**Approach:** Add a shared retained-evidence report writer and skill guidance, producing bounded self-contained static HTML with positional charts, exact tables and source details. Verify the actual packaged workflow in both agents and a browser.

## Boundaries & Constraints

**Always:** Follow all eight approved story requirements. Use captured typed results with SQL, outcomes, limits, run/snapshot and explicit contributing source context. Preserve exact encodings and row multiplicity. Render without invoking the CLI or opening a library. Publish a unique complete file under `<output-root>/reports/`, default root current directory, outside every contributing library after resolving links. Maximum 10,000 total rows and 16,777,216 final UTF-8 bytes. Keep scope/snapshots separate. Treat all content as escaped text. Record agent-operated verification honestly. Existing master authorization is recorded in the prerequisite plan; clean tree and metadata refresh passed.

**Never:** Direct storage reads, query retries, silent sampling or truncation, inferred synchronization/units, report registration, new runtime dependency for charts, desktop/core/schema changes, global agent configuration edits, automatic browser opening, overwrite of previous reports, or claims that agent-operated checks complete 5.1/3.7 human acceptance.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Captured results | Complete bounded typed datasets | Exact tables/data, findings, SVG points with dataset/row/column associations | Refuse malformed evidence or missing SQL/context before publication |
| Types and plotting | Duplicate labels, decimal/list/blob/nonfinite/null, equal times | Positional selection, exact values preserved; nonfinite/nonnumeric selected values visibly omitted with counts | No float coercion of stored evidence; disclose coordinate approximation |
| Scope and resets | Multiple snapshots/groups or unknown alignment | Separate datasets; points never invent continuous lines; origins/continuity inspectable | Require explicit aggregate contributing context |
| Outcomes | Empty, limited, failed/cancelled/timed-out | No-data output; partial warning with actual limits; failed datasets refused | Retain inputs, no rerun |
| Bounds | Exactly/over row and byte limits | At limit succeeds, above fails with narrowing guidance | Bound input/rendering before publication |
| Paths | CWD/library, symlink/junction, custom output root | Safe absolute unique timestamp/token path in reports | Refuse managed-library destinations; no guessed root |
| Publication | Collision, concurrent writer, write/flush/link/cleanup fault or interruption | Old hash unchanged; new complete file or no final file | Bounded collision retry; nonfinal temp cleanup or explicit remaining path |
| Offline viewing | Moved report, CLI/library unavailable, network blocked | Readable findings/charts/tables/SQL without resource requests | No script, external assets or execution |

</intent-contract>

## Code Map

- `skills/hawk-scope/scripts/run_query.py`: `run` retains request limits/library, SQL, command, outcome and `response.data`. Accept complete/empty/limited only; preserve raw retained envelope. Leave guarded query path unchanged.
- `src/core/query.rs`: authoritative ordered descriptors and arrays, `decimal-string`, `base64`, `json`, recursive lists and nonfinite string encodings; limit reason is `{kind, limit}`. Duplicate names are valid.
- `skills/hawk-scope/query-contract.md`: discovered raw/analytical joins; analytical-only origins/segments. Extend guidance with complete source/origin/uncertainty context.
- `scripts/package_agent_skills.py`: copies entire skill and hashes resources; no new generator necessary. `tests/test_agent_skills.py` has exact resource list to update.
- `scripts/verify_agent_skills.py`: reusable tiny fixture and ordinary imports, package checks and identity substitution. `tests/fixtures/comparison-expected.json` is literal independent A and C oracle.
- `docs/agent-skills.md` and evidence `agent-skills-guidance-2026-11-15.json`: prior real installed query runs passed, separately from pending human acceptance. CLI/package at `C:/Users/wtoth/AppData/Local/Temp/hawk-agent-guidance-v2-app`; fixture at sibling `hawk-agent-guidance-v2-evidence/library`.
- Codex 0.169.0 supports fresh `exec --ignore-user-config -c 'windows.sandbox="elevated"' --sandbox workspace-write --skip-git-repo-check --add-dir <library> --json --output-last-message <path>`. Claude 2.1.278 supports fresh `-p --output-format stream-json --verbose` with project skill. Probe help before use, retain failures and transcripts, never inject skill text or oracle.
- Chrome/Edge installed; actual offline browser inspection and network instrumentation needed, source inspection insufficient.

## Tasks & Acceptance

**Execution:**
- [x] `skills/hawk-scope/scripts/write_report.py` -- implement explicit retained-evidence JSON entry point, validation, incremental bounded static HTML/SVG, positional chart selection, exact structured embedding, and atomic no-clobber publication.
- [x] `skills/hawk-scope/report-contract.md`, `SKILL.md`, `query-contract.md` -- document input schema/example, source/origin attribution, discover/query/report workflow and retry retained evidence without SQL. Keep labels short for telemetry analysts, e.g. "Results" and "SQL and sources".
- [x] `tests/test_reports.py` -- tiny matrix tests for types/context, chart associations, escapes/CSP, exact bounds, path resolution, collision/concurrency/interruption and fault injection; prove earlier hashes/input retention.
- [x] `tests/test_agent_skills.py`, `docs/agent-skills.md`, `README.md` -- update package resource checks and documented report usage/verification.
- [x] `scripts/verify_reports.py` -- bounded real CLI A/C oracle verification and reusable independent report checks; retain exact commands/results and distinguish synthetic renderer tests from real CLI evidence. Reuse fixture setup without broad backup suite.
- [x] `_bmad-output/initiative-telemetry-catalog/evidence/reports-2026-11-15.json` -- retain verification summary and paths/hashes of external packages, fresh installed-agent transcripts/answers/reports, independent oracle comparison and offline moved-file rendered inspection. Record any unavailable checks as unmet.

**Acceptance Criteria:**
- Given installed skills outside the checkout, when each fresh agent receives only the approved bounded question and CLI/library/output paths, then it discovers and queries through the helper and creates a report whose raw values 9007199254740993/42/null, interpreted values 9007199254740993/42/42, sequence 0/1/2, time 10/10/20 and carried origin sequence 1/time 10 match the independent oracle; unknown uncertainty stays unknown and exact labels survive coordinate approximation.
- Given retained evidence including synthetic complex types and C reset rows, when the report entry point renders with CLI/library unavailable, then exact ordered data and source/snapshot/origin context survive and chart observations map to source rows/columns without invented continuity or placement.
- Given invalid or oversized input and publication faults, when invoked through the writer, then no partial final report appears, old reports and inputs remain unchanged, and actionable errors identify narrowing/retry/cleanup actions.
- Given two completed reports, when the first is moved and opened offline with CLI/library unavailable, then actual browser inspection confirms readable findings/charts/tables/SQL with no external resource requests; the first hash remains unchanged by the second creation.
- Given the packaged result, when an independent reviewer checks retained CLI results, embedded data, displayed values, chart associations, both-agent explanations and fault evidence, then all approved checks pass or are explicitly reported unmet. No existing human acceptance gate is closed by this story.

## Implementation Notes

- 2026-11-15 implementation agent: delivered retained-envelope writer, report contract and skill/query guidance, package-resource checks, focused tests, real-CLI A/C verifier and docs. No Rust/core/schema changes or query helper changes were necessary.
- `python -m unittest discover -s tests -p test_reports.py`: 10 passed, including exact row/UTF-8 byte bounds, real killed-process interruption, injected write/flush/fsync/link/cleanup failures, concurrent publication, collision exhaustion and resolved symlink/junction checks.
- `python -m unittest discover -s tests -p test_agent_skills.py`: 6 passed.
- Packaged v1 writer at `C:/Users/wtoth/AppData/Local/Temp/hawk-reports-skills-v1`; `scripts/verify_reports.py` passed using `hawk-agent-guidance-v2-app` and external `hawk-reports-evidence-v1`. Literal A/C oracle, exact embedded and displayed data, all plotted associations, unavailable-library rendering, second creation and moved-file hashes passed. Final skill package `hawk-reports-skills-v2` changes only query-contract heading/EOF formatting; writer identical.
- Evidence summary: `_bmad-output/initiative-telemetry-catalog/evidence/reports-2026-11-15.json`. Fresh installed Codex/Claude and actual offline browser/rendered/network checks remain **unmet** at implementation handoff and are assigned to the parent orchestrator. Static inspection is not browser acceptance. Existing 5.1/3.7 human acceptance stays pending.

## Plan Change Log

## Verification Results

- Parent reran 10 report tests and 6 skill tests successfully. Tiny real CLI A/C oracle verification passed; no Rust adapter was changed.
- Fresh installed Codex 0.169.0 and Claude Code 2.1.278 conversations outside checkout created reports through packaged v2. Both reports matched all 19 projected data/context/origin fields for each of the three A rows, exact displayed cells and five chart observations. Codex retained one BOM-related rejected attempt before correcting the same scoped SQL; Claude succeeded on its first query. Parent independently checked both findings and final answers.
- Parent found and fixed an in-library output-root escape through an outward reports junction; the added test passes. Actual browser inspection found overlapping SVG axis text; final v4 separates the axis label and uses compact ticks and distinct marker labels. Exact values remain unchanged in labels/details/tables.
- Final v4 rendered unchanged retained evidence from both agents while the CLI executable and fixture library were renamed unavailable. Second creations preserved first bytes; moved files rendered in Chrome 157.0.8103.52 with CDP offline mode and HTTP(S)/WS(S) blocks. Only local document requests occurred; no scripts or resources loaded. Parent inspected chart, table and SQL/details screenshots after the layout fix.
- Matrix audit: captured/typed results and scope/reset rows covered by report tests plus literal A/C verifier; outcomes, boundaries, paths and publication covered by all 10 executed tests; offline movement covered by actual browser runs. All passed. Evidence summary: `../../../evidence/reports-2026-11-15.json`; external raw evidence under `C:/Users/wtoth/AppData/Local/Temp/hawk-reports-evidence-v1/reviewer`.
- Final package is `C:/Users/wtoth/AppData/Local/Temp/hawk-reports-skills-v4`. Fresh conversations used v2; final v4 changes were verified using retained agent inputs and focused tests without rerunning SQL. Existing 5.1 and 3.7 person-performed acceptance remains independently pending.

## Review Triage Log

### 2026-11-15 — Review pass
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Chart series could allocate the full rows × series expansion before byte checks — verified that 10,000 rows and 10,000 repeated selections were valid input but allocated 100 million point tuples. Re-engaged the implementing agent: it now caches bounded per-column statistics, rejects guaranteed oversized SVG before expansion, and streams points/details. A deterministic repeated-series regression passes and preserves duplicate selections and omission counts. No new public limit or API was added.

## Design Notes

Full route because shared writer, failure-boundary tests and packaged integration exceed 100 lines and five files. Use standard-library Python alongside the existing helper. Scatter points are a suitable initial chart and avoid inventing continuous lines. Use same-directory exclusive temporary output, flush/close, and atomic no-overwrite hard-link publication; unsupported hard links fail actionably rather than falling back to replacement. Validate resolved paths again immediately before publication. HTML uses system fonts, inline SVG/CSS, native details and escaped JSON in an inspectable inert container with restrictive CSP.

## Verification

- `python -m unittest discover -s tests -p test_reports.py` -- all matrix checks including exact boundaries and failure paths pass.
- `python -m unittest discover -s tests -p test_agent_skills.py` -- helper/package regressions pass.
- Package with `python scripts/package_agent_skills.py --output <new-external-dir>` and run `python scripts/verify_reports.py` with its implemented documented arguments against the packaged CLI and tiny fixture; retain literal A/C oracle comparisons and commands. Each fixture CLI deadline is 30 seconds.
- Fresh external Codex and Claude installed-skill runs using the exact story question, no oracle/reference SQL. Retain operator/date/version/manifests/fixture/prompt/commands/responses/answers/report paths/hashes. Independently compare each.
- Actual browser: record browser/version, block network and collect resource-request evidence; inspect screenshot/rendered moved file with CLI/library unavailable. Inspect table/details plus chart labels, not HTML source alone.
- Focused Rust regressions only if an adapter is touched; no broad data or backup suites needed for a standalone writer.


## Auto Run Result

Status: built.

Delivered ordinary offline HTML reports through the shared installed skill: retained typed evidence, exact tables/JSON, positional SVG charts, source/origin/snapshot context, explicit outcomes and limits, bounded rendering and atomic no-clobber publication. No Rust, catalog schema or desktop behavior changed.

Files changed:
- `skills/hawk-scope/scripts/write_report.py` — retained-evidence validation, static rendering and safe unique publication.
- `skills/hawk-scope/report-contract.md` — input schema, concise analyst-facing writing, limits and retry instructions.
- `skills/hawk-scope/SKILL.md`, `query-contract.md` — report workflow and attribution guidance.
- `tests/test_reports.py` — 11 focused type, precision, outcome, bounds, path, concurrency/interruption and fault tests.
- `tests/test_agent_skills.py` — complete packaged resource expectations.
- `scripts/verify_reports.py` — tiny real CLI A/C oracle, embedding/table/point checks and external workspaces.
- `docs/agent-skills.md`, `README.md` — portable report setup and verification, with links valid in application packaging.
- Evidence summary and this plan — hashes, commands, independent comparisons, browser inspection and review record.

Review: one medium patch applied, zero deferred and zero rejected findings. Chart expansion now uses bounded statistics and streaming, with early guaranteed-size refusal. Follow-up review recommended: false; one medium patch, no high patches, and no specific unverified residual implementation risk. Parent also corrected a library-root link edge case, inspected/fixed axis overlap, and checked packaged documentation links.

Final verification after review repair:
- `python -m unittest discover -s tests -p test_reports.py`: 11 passed.
- `python -m unittest discover -s tests -p test_agent_skills.py`: 6 passed.
- Final skill package: `C:/Users/wtoth/AppData/Local/Temp/hawk-reports-skills-v5`; all installed resource hashes match.
- `scripts/verify_reports.py` against final v5 with new external `hawk-reports-evidence-v2`: passed literal A/C oracle, 30-second CLI deadlines, exact embedding/displayed cells/point associations, unavailable-library rendering, two-file preservation and movement.
- New fresh installed Codex 0.169.0 and Claude Code 2.1.278 conversations both passed the exact bounded question. Both independently matched 19 projected values/context/origins per A row and five chart observations. Codex recovered one BOM-related query error without changing scope; Claude had one successful query. Raw transcripts and attempted commands retained, including command-line recovery.
- Final Chrome 157.0.8103.52 inspection passed with CDP offline mode and HTTP(S)/WS(S) blocks, executable and library unavailable, and moved reports. Only local HTML document requests occurred. Findings, chart, exact-value tables and expanded SQL/source details inspected. Second generation preserved first bytes and inputs remained available without SQL reruns.
- Matrix audit passed: all matrix rows covered by executed tests, real A/C CLI comparisons, both installed sessions and actual offline browser checks.

Final evidence is summarized in `../../../evidence/reports-2026-11-15.json`, with full raw artifacts under `C:/Users/wtoth/AppData/Local/Temp/hawk-reports-evidence-v2/reviewer`. Earlier v1/v2/v4 verification above is chronological; the final v5 package and v2 evidence are the release evidence for this run.

Residual limits: ordinary filesystem hard-link support is required; power-loss durability is not promised. These agent-operated checks do not complete existing 5.1/3.7 person-performed acceptance. No push performed.

### Epic 5 acceptance reconciliation (2026-11-16)

Status: **done — passed**. The user accepted all remaining checks in story 5.6 and explicitly requested reconciliation of Epic 5 tracking. See [final acceptance](story-verify-the-first-release-handoff-acceptance.json) and [handoff evidence](story-verify-the-first-release-handoff-plan.md). This closes this story's carried acceptance obligations and supersedes earlier pending/built/blocked statements in this chronological record. Existing implementation, review and test evidence is retained; no new test run or environment details are claimed.
