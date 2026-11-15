---
id: 7
type: story
title: "Create self-contained HTML analysis reports"
parent: epic-agent-knowledge
covers: [R2, R3, R7, R8, R9]
after: [1]
refined: true
hitl: false
risk: high
---

# Create self-contained HTML analysis reports

## Description

Extend the installed Hawk Scope skill for Claude Code and Codex so either agent can turn executed query evidence into a self-contained HTML report. The reader can inspect findings, charts, exact results and source context after moving the file and disconnecting the library. This story owns report creation and file safety; it consumes the discovery/query path delivered by 5.1.

## Requirements

Verify: Run the bounded report question below in fresh installed conversations in both agents outside the checkout. Compare the embedded results, displayed values and chart associations against the independent fixture oracle. Generate a second file, move the first and open it offline with the library unavailable. Exercise focused empty/limited/invalid-result, size-boundary, collision, concurrent-write and interrupted-write checks.

1. **Reports from executed evidence** (R2, R3, R8, R9)
   **Given** the installed skill, an explicitly selected existing library and a report request,
   **When** either agent creates a report,
   **Then** it discovers scope/schema and executes bounded read-only queries through the existing helper; the report contains findings and at least one suitable chart for plottable results, backed by the captured results rather than invented values.
   **And** the delivered report-writing entry point can also render retained query evidence without invoking the CLI or reopening the library. It accepts captured typed results plus explicit narrative, chart selection and source context; malformed evidence, missing SQL/context or ambiguous column selection fails with an actionable error before publication. Duplicate column labels are addressed by position, not silently collapsed.

2. **Inspectable context and exact data** (R8, R9)
   **Given** one or more captured query results,
   **When** the reader opens the report,
   **Then** it includes the question/title, findings, UTC creation time, readable robot/session/source names, executed SQL, query outcome and limits, and an inspectable exact result table and embedded structured data with ordered column descriptors and row arrays.
   **And** details retain each query's run/snapshot association and robot/session/recording/source/field identities, value origins and relevant continuity/alignment context. Separate snapshots remain separate; aggregate projections require explicit contributing context. Missing context is not filled from a later catalog observation or hidden desktop selection. Exact integers/decimals, nulls, duplicate labels, row multiplicity, lists, blobs and nonfinite encodings survive embedding without lossy float conversion. The report contains its evidence, not links to local sidecar files required to understand it.

3. **Faithful charts** (R2, R8, R9)
   **Given** supported numeric result columns and explicit axis/series selections,
   **When** a chart is rendered,
   **Then** every plotted observation maps to a captured dataset, row and column; axis labels identify the clock or source sequence and any known unit. Equal-time observations remain distinct and inspectable in source order. Separate robot/session/source/continuity groups are not joined into a continuous line; null or unknown placement does not become zero or a synchronized time.
   **And** raw versus interpreted series and carried values are distinguishable with their actual origins in the accompanying table/details. Numeric chart coordinates may be approximate, but affected charts disclose that fact and retain exact source values in labels/details. Selected chart values that cannot produce finite coordinates or are nonnumeric are omitted from plotting with a visible reason and actual count while remaining intact in the embedded data. No silent sampling, timestamp deduplication, resampling or invented units/uncertainty is allowed. Unknown grouping or ordering uses separate points rather than an invented continuous line.

4. **Offline, ordinary HTML** (R3, R8)
   **Given** a completed report copied or moved away from its original directory,
   **When** it is opened in the system browser with network access blocked and the CLI/library unavailable,
   **Then** findings, charts, tables, SQL and evidence remain readable from that one file, with no network request, query execution or catalog write.
   **And** the initial template uses embedded CSS, inline SVG charts and escaped embedded data; it requires no JavaScript, CDN, external fonts, images, browser extension or server. Titles, labels, SQL, narratives and data are treated as text, including HTML/script-like content; they cannot execute or load resources. A restrictive content policy backs this behavior. Opening is a user action, not an automatic side effect of generation.

5. **Predictable location and new files** (R7, R8)
   **Given** a caller-selected output root, defaulting to the invocation's working directory,
   **When** report creation succeeds,
   **Then** it writes under `<output-root>/reports/` and returns the absolute completed path. The filename is `report-<UTC timestamp>-<unique token>.html`, using filesystem-safe characters; titles and query identifiers are not path components. The output-root option changes the root, not the folder convention.
   **And** the resolved destination must be outside every contributing managed library, including through existing symlinks/junctions. If the working directory is inside a library, require another root rather than guessing one. Repeated requests, identical timestamps and concurrent writers create distinct files without overwriting any existing file. A detected collision either selects a new unique name with a bounded retry or reports failure; no replace-existing mode is provided.

6. **Publication and recoverable failure** (R7, R8)
   **Given** an existing report and captured input evidence,
   **When** rendering, writing, flushing or publishing another report fails or is interrupted,
   **Then** the earlier file remains byte-for-byte unchanged, inputs remain available for retry, and no incomplete file is exposed as a completed `.html` report. Readers see either no new final file or the complete new file; completion is reported only after successful publication.
   **And** temporary output is clearly nonfinal, is removed on handled failures where possible, and any cleanup failure identifies the remaining path. Process interruption may leave a nonfinal temporary file but never a partial final report. Retry renders retained evidence without automatically rerunning SQL. Permission errors, disk/write failures and publication collisions have actionable messages. The contract covers application failures/process interruption, not a new power-loss durability guarantee.

7. **Bounded, truthful outcomes** (R7, R8, R9)
   **Given** empty or service-limited query results, an unsuccessful query, or an oversized report request,
   **When** report creation is attempted,
   **Then** empty success produces a visible no-data report without a fabricated chart; limited success retains all returned rows and prominently states the actual limit and partial scope. Failed/cancelled/timed-out queries are refused as result datasets, retain their original evidence and are never replaced with earlier successful rows or described as empty success.
   **And** the initial report accepts at most 10,000 result rows in total across its datasets and publishes at most 16 MiB (16,777,216 bytes) of final UTF-8 HTML, including tables, embedded data and assets. Inputs/rendering are bounded before an oversized artifact can be published. Above either limit it fails with the measured excess where available and guidance to narrow the query explicitly; it never silently truncates, raises limits, splits reports, or retries queries. Exactly-at-limit and just-over-limit behavior is checked with small deterministic tests. These report limits do not change CLI query limits.

8. **Packaged both-agent verification** (R2, R3, R7, R8, R9)
   **Given** the packaged skill with all report resources and the small prepared fixture,
   **When** each installed agent answers the bounded report question in a fresh conversation outside the checkout,
   **Then** retained evidence includes operator/date, agent version, skill and CLI package hashes, fixture identity, prompt, commands, query responses, final answer and report path/hash. An independent comparison checks the literal expected values, scope, origins, chart associations and explanations for each agent.
   **And** browser verification records the browser/version, offline enforcement, rendered inspection and absence of resource requests with the CLI/library unavailable. A second creation leaves the first hash unchanged. Deterministic checks cover write failures/collision/concurrency, escaped content, precision, nulls, continuity and size limits using tiny inputs. Agent-operated checks are identified as such; unavailable agents/browser checks remain unmet, not mocked success. No person-performed step is newly required by this story; existing 5.1 and 3.7 human acceptance remains pending independently.

## Bounded verification case

Reuse 5.1's three-observation Comparison / Session A case and the independent A rows in the comparison oracle. Give each agent CLI/library locations, an output root and this question, but no reference SQL, expected rows or answer key:

> Create an offline HTML report for robot Comparison, Session A. Compare raw old_speed and its interpreted value at each observation in source order, include a chart and explain any carried value using its origin time. Include executed SQL and source context. Keep exact values inspectable.

Expected raw values are `9007199254740993`, `42`, null; interpreted values are `9007199254740993`, `42`, `42`. Source sequences are 0/1/2 at source times 10/10/20 us; the third speed originates at sequence 1/time 10. Unknown uncertainty remains unknown. Identity substitution is allowed; deriving expected values from report output is not. Use sequence as the primary chart axis for this case and retain source times; approximation of the large integer must be disclosed while its exact label/table value stays intact.

Use the existing nine-observation fixture's C reset rows for the continuity check; do not create large logs or rerun the full backup/alignment suite. Small synthetic captured envelopes test duplicate labels, decimal/list/blob/nonfinite encodings and text containing markup. Mark these as renderer checks, separately from real CLI and agent evidence. Inspect the moved report in an actual browser; checking HTML source alone does not prove rendering or offline behavior. Use 30-second fixture CLI deadlines without changing product defaults.

## Boundaries

- Consume 5.1's discovery, guarded queries, evidence and portable packaging. Preserve explicit scope during schema/error recovery and all existing outcome/cancellation behavior. No new SQL engine, schema resolver or direct storage reads.
- Own the first report template and its safe file publication. Reports are ordinary user-managed files outside the catalog, without report registration, listing, retention, database migrations, library backup obligations, webview or desktop report browser.
- Preserve current desktop SQL, dirty-edit protection, cancellation and previous-result behavior. Run focused existing regressions only for adapters actually touched.
- Knowledge remains 5.2, searchable execution history 5.8, broader question/ingestion journeys 5.3, and installed release/native acceptance consolidation 5.6. No saved chart workspace, cloud sharing or automatic import is added.
- Report generation packages existing results; it never calls alignment-apply, changes mappings or recomputes interpretation. Existing alignment preview/apply behavior is unchanged.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements R2/R3/R7/R8/R9, Constraints and report lifecycle Notes.
- prerequisite — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-answer-one-question-through-both-headless-skills.md, discovery/evidence rules and Bounded verification case.
- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, 5.7 guidance and incompatible prototype contracts.
- contract — docs/interpretation-handoff.md, Query results and snapshots; Names and reviewed placement.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, Samples, ordering and continuity; Value origin and staleness.
- fixture — tests/fixtures/comparison-expected.json, A raw_rows/before_rows and C reset rows; identity-only substitutions.

## Notes

- Decision: 2026-11-15 - User approved the refinement and criteria 3–7 output/asset/size defaults: `<output-root>/reports/`, working-directory default, unique timestamp/token filenames, static embedded SVG/CSS, exact embedded data with disclosed plotting approximation, 10,000 total rows and 16 MiB final HTML. The refinement is approved; the entry's output/asset/size unknown is resolved.
- Report layout: For a telemetry analyst opening one report, show title/question, creation time and scope, then findings and any partial-data warning, charts with captions/legends, exact result tables, and expandable native HTML details for SQL and source evidence. Use short headings such as "Findings", "Results" and "SQL and sources". Readable names lead; IDs stay in details. Use system fonts, labeled axes, text plus color to distinguish series, and horizontal table scrolling when needed. This is the bounded initial layout; a separate UX exploration is optional, not a native UI redesign.
- Waits on 5.1 because: it supplies the installed skill/query/evidence path. Its plan is built/in review; human acceptance is not complete. The later agent-operated guidance checks do not close that gate. Keep dependency order and existing plans unchanged.
- Risk: high because a plausible chart can hide wrong scope, rounding or continuity and a failed write can lose prior reports. Beyond normal criteria, require an independent reviewer to compare captured CLI data, embedded exact data, chart associations and both agent explanations against the literal oracle, and inspect fault-injection evidence.
- Implementation planning: Reuse the alignment preview's static rendering/escaping patterns where suitable, but do not copy its direct final-file write as proof of atomic publication. Choose the smallest shared report writer and platform-safe publication mechanism during build; expose it through the packaged skill without requiring a new catalog service or a new runtime dependency solely for charts.
- Refinement status: Approved by the user on 2026-11-15 and marked refined. No implementation, execution-status change or completion of previous acceptance is authorized by this refinement.

- Validation: 2026-11-15 - Fresh-context Ticket review found no blockers or required fixes; dependency status reports no unpinned/undeclared dependencies or order conflicts. Clarified that omission counts concern selected chart values, not ordinary context columns. User subsequently approved the reviewed defaults; refined status is true.
