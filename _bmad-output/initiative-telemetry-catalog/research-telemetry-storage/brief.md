# Telemetry storage selection brief

Date: 2026-11-08. Type technical; shape SELECT; headless Run authorized by caller. Target architecture input, not an architecture decision.

## Requirements (caller supplied; not technology evidence)
Local Rust desktop plus headless CLI on Windows/Linux/macOS; concurrent GUI and agents; no cloud/team service requirement. Shared GUI-independent core. Queries need one starting snapshot of files, schema/identity mappings, alignment offsets and reset boundaries. Imports become visible to later queries. WPILog/Hoot/REVLOG v2, heterogeneous sparse high-rate signals and structs, multiple recordings/sessions, robot/event/match provenance; retain raw timestamps; scoped rename-only identity; cross-robot comparisons explicit. Joins, windows and aggregates across sessions underpin loop spikes, correlated current/activity, cycle time and full-match segmentation. Durable independently written domain notes and searchable query history. Build time matters strongly. Scale unknown; do not invent measurements.

## Gates and preference weights (assumed headlessly)
Gates: offline desktop deployment; crash-recoverable publishing; feasible simultaneous local query/import with consistent metadata; preserve raw types/times and identity semantics; no mandatory external service. Preferences: correctness/custom protocol reduction 35%, deployment/build simplicity 25%, query/format fit 20%, portability/exit 10%, maturity 10%. Scores are judgment, not measured speed.

## Plan
Physical formats (Parquet, Arrow IPC/Feather, DuckDB native; screen ORC/SQLite); table layers (custom SQLite manifest, DuckLake, Iceberg, Delta); correctness and lifecycle integration. Compare 3-5 complete stacks, separating physical format from table layer. Standard preset caps eight sources/dimension/round, depth two; normal verification; red team off; no HTML in headless. Available surfaces: web search/open plus public GitHub connector; official documentation preferred. Research inline due shared concurrency slots; independent final semantic review requested from parent. Budget estimated 15-25 minutes; stop honestly on unresolved compatibility.

## Firewall and claims
Never conclude from training data alone. Project context shapes questions only. Every technology claim must trace to a digest source retrieved this run. Record publisher, publication date (undated when absent), access date and confidence. Independent corroboration absent means unverified, even when official documentation is credible. Version/compatibility require particular care; stable/dev discrepancies are findings.

## Scope addition 2026-11-08
User explicitly adds ClickHouse: evaluate server, clickhouse-local and chDB separately, native Rust/client boundaries, Windows/Linux/macOS offline deployment, snapshot and maintenance semantics. Retain no mandatory external service gate; daemon-free is a preferred proposed architecture, not a user prohibition on all local subprocesses. ClickHouse may reopen the deployment tradeoff if evidence warrants.

## November 19 cloud selection

Approved technical deepening with one designated uploader per team library and many readers. Compare native DuckDB in both locations, native DuckDB plus ClickHouse Cloud, and DuckLake in both locations. Preserve offline import and analysis, retry safety, consistent units and server-free local use. Score cloud performance and concurrency 35%, operations and transfer reliability 30%, SQL compatibility 20%, and cost and migration 15%. Preserve the independent live-reader requirement unless explicitly revised.
