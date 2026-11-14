# Telemetry design comparison

Decision: identify how current implementation choices affect ordinary log ingestion, opening, querying and maintenance; distinguish necessary data preservation from avoidable application complexity. Research only, no implementation.

Scope is current working trees, including uncommitted implementation: Hawk Scope at HEAD 8a4ddb339bc245472c6b4cdbca168a54604a19ce and ../bigdata at HEAD 3ce7965860a0c76f2dc6695cac8f6d4fa1b23de9. source-manifest.json fingerprints current code. Commit-only research would omit the implementation under investigation, so current-file evidence is explicitly authorized; never label dirty code as committed code.

Questions:
1. How do both repositories represent, ingest and query telemetry, and which database/file operations scale with logs, observations or fields?
2. How do library opening, schema upgrades, retained-original recovery, locks, backup and maintenance work in both repositories, and what mechanisms overlap?
3. How do tests and benchmarks exercise realistic populated, fragmented, multi-log workloads, and what decisions/history explain the implemented representations and validation gates?

Each analyzer: at most 15 relevant code/test files; history at most 10 relevant commits. Search first, read relevant symbols, return compact cited factual digest. Cite repository/path:line and symbol, distinguish current working tree from HEAD/history. Mark load-bearing claims and unknowns. No heavy execution, new benchmarks, live library access or code edits. Read code, tests, executable benchmarks and relevant code documentation. Plans are not evidence of implementation; specifically named plans may be used only as evidence of stated decision rationale. No assumptions that older implementation is faster merely because simpler.

Default exclusions: .git, target, _bmad, .agents, _bmad-output, plans/tickets/specs, except named rationale documents in individual briefs. No default web research; use official primary docs only if a specific engine capability needs external verification.
