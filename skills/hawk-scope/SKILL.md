---
name: hawk-scope
description: Answer scoped robot telemetry questions from an explicitly selected, existing Hawk Scope library, on this computer through the CLI or on the team's shared server, using bounded discovery and SQL.
---

Read [setup.md](setup.md) and [query-contract.md](query-contract.md) before operating.
Resolve this skill directory first; run its bundled `scripts/run_query.py` by
absolute path. It requires Python 3.11 or later and no third-party modules.

Choose the requested action before following the analysis steps below:

- **Find or inspect prior SQL:** read [history-contract.md](history-contract.md)
  and use `scripts/run_history.py search` / `get`. Stop after inspection. Do not
  execute a baseline, verification, or replacement query.
- **Explicitly rerun prior SQL:** inspect the selected record, complete any
  requested import, then use `run_history.py rerun` once. Use its captured result
  for the answer/report. Skip the new-analysis query step below. The historical
  count is known only from retained earlier evidence, not from a new baseline.
- **Recall or refine knowledge:** use scoped knowledge search/get and the existing
  update workflow in [knowledge-contract.md](knowledge-contract.md). Verify setup,
  discover the robot identity/season, then search/get applicable notes. Answer the
  recalled claim with its attribution, status and limits; for refinement, update
  the matching note with the supplied attestation. Stop there. Do not continue
  through the telemetry-analysis catalog/query/save steps below unless the user
  also requests new telemetry analysis. Missing calibration evidence means it is
  not established by the retained sources, not that no calibration exists.
- **Answer a new telemetry question:** follow the analysis steps below.

1. Verify a working Python 3.11+ interpreter as described in setup.md, then confirm
   the supplied executable and existing library, or the shared server address and
   token for remote mode (setup.md). If neither is set up, stop with the setup
   action needed. Never guess a library location. Import only when explicitly requested, following [import-contract.md](import-contract.md).
2. Use the helper for `catalog robots`, then `names discover --robot ID`: it lists
   the robot's sessions, sources, readable columns and tested example SQL. Use the
   robot-scoped `catalog sessions`, `recordings`, `sources`, `fields`, `signal_names`,
   `alignments`, `source_provenance` or `schema` only for a question discovery leaves
   open. Retain the responses. Resolve the requested
   names to unique identities and exact fields/types/relations. Missing or ambiguous
   identities or fields require reporting or clarification; do not substitute or
   broaden scope. Exact recorded paths share a typed column across sources on a robot. Inspect explicit mappings for different paths.
3. Read [knowledge-contract.md](knowledge-contract.md) and proactively search applicable knowledge now, before analysis. Inspect its source evidence and distinguish recalled claims from current telemetry. For a general inventory question, discover robot/season scope first; do not use maintenance-wide recall.
4. Write one SELECT/WITH using discovered identifiers and explicit robot, session
   and source predicates. Quote identifiers with doubled embedded double quotes.
   Order observations by source time, then source sequence for equal times.
   From `signals`, name only the signals you need, and select each one's
   `<name>_origin_time_us` with attribution, time and alignment.
   Averages over `signals` are per epoch, not per recorded value or per second. For aggregates, retain the contributing context in
   accompanying evidence. Execute bounded queries through the helper only.
   Use the four published readable examples and the observations/epochs/signals distinction in query-contract.md.
   For summaries, time above a threshold, value changes and values at a moment,
   adapt [sql-recipes.md](sql-recipes.md). To find a column from everyday words, use
   `names find --robot ID --text "shooter speed"`; synonyms match, and results are
   candidates to confirm in discovery.
   Keep the same scope during error recovery and schema probes; a row LIMIT does
   not replace robot/session/source predicates.
5. Check the actual outcome before using rows. Explain with readable names first,
   exact identities in evidence, executed SQL and each run/snapshot association.
   Raw and filled executions remain separate observations of their snapshots;
   never imply different snapshots form a consistent combined result. Follow the
   exact-value, carry and outcome rules in query-contract.md.
6. After analysis,
   save reusable findings or refine matching notes through `scripts/run_knowledge.py`.
   Retain evidence, scope and inference status; never treat model inference as user
   confirmation. Follow its revision/conflict and uncertainty recovery rules.
7. For an HTML report, read [report-contract.md](report-contract.md). Build its
   explicit input from retained query envelopes and captured source context, then
   run bundled `scripts/write_report.py`. Include findings and a positional chart
   for plottable data. Return the completed absolute path. Retry rendering from
   retained evidence without rerunning SQL; never open the browser automatically.

Match questions require `search TEXT --robot ID` and discovered event/match metadata, then explicit session/source predicates. Labels are not identities or shared clocks. For robot comparisons discover available sessions/signals and state unsupported timing or incompatible signals. Changed labels/values must come from discovery, never a fixed answer template.

Use only explicit headless discovery/query commands and the requested import,
history and knowledge operations in their contracts. For an explicitly requested native read-only client, follow [direct-client.md](direct-client.md). Ordinary agent analysis uses the bounded CLI helper. No other catalog writes, mapping/alignment edits or maintenance. Evidence files may be written outside the library. Do not alter global
agent configuration. Do not retry cancellation automatically or bypass limits.
