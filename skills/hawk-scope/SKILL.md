---
name: hawk-scope
description: Answer scoped robot telemetry questions from an explicitly selected, existing Hawk Scope library using bounded headless CLI discovery and SQL.
---

Read [setup.md](setup.md) and [query-contract.md](query-contract.md) before operating.
Resolve this skill directory first; run its bundled `scripts/run_query.py` by
absolute path. It requires Python 3.11 or later and no third-party modules.

1. Verify a working Python 3.11+ interpreter as described in setup.md, then confirm
   the supplied executable and existing library. If either is missing,
   stop with the setup action needed. Never guess a library location or import data.
2. Use the helper for `runtime`, `catalog robots`, then robot-scoped `catalog
   sessions`, `recordings`, `sources`, `fields`, `signal_names`, `alignments`,
   `source_provenance` and `schema`. Retain the responses. Resolve the requested
   names to unique identities and exact fields/types/relations. Missing or ambiguous
   identities or fields require reporting or clarification; do not substitute or
   broaden scope. Repeated names do not prove equivalence; inspect explicit mappings.
3. Write one SELECT/WITH using discovered identifiers and explicit robot, session
   and source predicates. Quote identifiers with doubled embedded double quotes.
   Order observations by source sequence (including equal timestamps and resets).
   Select attribution, time, continuity, alignment/uncertainty and actual per-field
   origins alongside values. For aggregates, retain the contributing context in
   accompanying evidence. Execute bounded queries through the helper only.
   Use the raw/analytical column distinction and join example in query-contract.md.
   Keep the same scope during error recovery and schema probes; a row LIMIT does
   not replace robot/session/source predicates.
4. Check the actual outcome before using rows. Explain with readable names first,
   exact identities in evidence, executed SQL and each run/snapshot association.
   Raw and analytical executions remain separate observations of their snapshots;
   never imply different snapshots form a consistent combined result. Follow the
   exact-value, carry and outcome rules in query-contract.md.
5. Read [knowledge-contract.md](knowledge-contract.md). Proactively recall applicable
   sourced knowledge after resolving the robot and before analysis. After analysis,
   save reusable findings or refine matching notes through `scripts/run_knowledge.py`.
   Retain evidence, scope and inference status; never treat model inference as user
   confirmation. Follow its revision/conflict and uncertainty recovery rules.
6. For an HTML report, read [report-contract.md](report-contract.md). Build its
   explicit input from retained query envelopes and captured source context, then
   run bundled `scripts/write_report.py`. Include findings and a positional chart
   for plottable data. Return the completed absolute path. Retry rendering from
   retained evidence without rerunning SQL; never open the browser automatically.

Use only explicit headless discovery/query commands and the knowledge operations
in knowledge-contract.md. No direct SQLite, DuckDB or Parquet access, other catalog
writes, extension loading, imports, mapping/alignment edits or maintenance. Evidence files may be written outside the library. Do not alter global
agent configuration. Do not retry cancellation automatically or bypass limits.
