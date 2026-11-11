# Hoot table separation review

Recommendation, 2026-11-09: keep Hoot and WPILog in separate physical source collections and separate robot/format query tables; share the session catalog and explicit alignment service. Make combined analytical timelines an explicit selection. This is an architectural recommendation inferred from the code, documentation and measurements below, not a measured victory for separate SQL tables. No benchmark or implementation change was performed for this review; only existing artifacts and six Parquet footers were read.

## What separation means

These are four independent decisions:

| Layer | Recommended contract |
| --- | --- |
| Session grouping | One session may contain independent WPILog, Hoot and REV recordings; retain recording identity, replay/run boundaries and provenance. A session need not contain WPILog. |
| Time interpretation | Preserve integer source timestamps; derive session time using a versioned alignment with method, offset, uncertainty or unknown status and continuity boundaries. A shared native clock can justify an alignment only with evidence. |
| Physical storage | Source-owned immutable parts, with robot and format separation. For DuckLake, start with per-robot/per-format tables in one catalog, retaining source IDs and session/continuity keys; do not make a catalog or necessarily a SQL table per recording. For plain Parquet, retain independently selectable source collections and an exact inventory. |
| Default inclusion | Source-scoped analytical views. Adding a Hoot recording to a session must not silently increase WPILog query row counts, weights or latency. Explicitly selected Hoot fields route to Hoot; an explicit combined operation requests both timelines. |

Architecture constraints are AD-3 through AD-6 and AD-9 in `architecture-telemetry-catalog.md:51-91`: independent recordings, explicit time/continuity, raw plus sample-driven analytical views, one consistent starting snapshot and storage adoption by evidence. These are requirements, not empirical findings. Physical separation is compatible with them. The interpretation of "default sample-driven" needs to state **which selected recordings drive the samples**; it does not require every recording in the session to participate.

## What "not epoch based" establishes

The user's precise use of "epoch" remains unresolved. If it means robot loop/iteration snapshots, CTRE documents that status signals arrive at their configured frequencies and logging is independent of the main robot loop. That directly supports asynchronous Hoot observations and potentially much higher row counts. It does not make WPILog inherently loop-based: WPILib defines timestamped records, with microsecond FPGA time on the roboRIO; application loggers may organize those records around loops. Sources: [CTRE Signal Logging](https://v6.docs.ctr-electronics.com/en/stable/docs/api-reference/api-usage/signal-logging.html), [WPILib DataLog documentation source](https://github.com/wpilibsuite/wpilib-docs/blob/main/source/docs/software/telemetry/datalog.rst).

If "epoch" means Unix wall-clock epoch, that is a separate clock-origin question. Local Hoot decoder code reads a Unix-seconds header (`../hoot-polars/src/header.rs:24`) and decodes a 40-bit record timestamp with a +1 adjustment (`../hoot-polars/src/framing.rs:317-337`). Bigdata constructs a wall-clock anchor at source time zero (`../bigdata/src/ingestion.rs:748-764`, tested at `3502-3515`). These observations establish the implementation's representation, not a universal proof that two recordings' raw clocks coincide. The adjacent decoder checkout is supporting code evidence; the app dependency pins Hoot revision `9e61d069...` (`../bigdata/Cargo.toml:54`), and this review did not establish that the adjacent checkout is exactly that revision.

Neither clock interpretation requires mixed physical tables. Different sample rates remain relevant even when timestamps are perfectly aligned. Never replace R17 uncertainty/reset handling with raw timestamp equality or file-start zeroing.

## Existing behavior and cost evidence

Bigdata already stores separate files under `robot/event/match/origin/source`. The automatic combination happens in the query layer: `create_telemetry_view` scans all origins with `union_by_name`, and analytical windows partition by robot/event/match rather than source (`../bigdata/src/query.rs:482-554`, `288`, `741`). The mixed-origin test explicitly demonstrates WPILog values carried into a Hoot row after applying an offset (`1475-1559`). Separating files alone therefore does not remove this cost or change the semantics.

Hoot ingestion already requests device-grouped narrow batches and writes stable groups (`../bigdata/src/ingestion.rs:1113-1141`); the supporting decoder describes those batches and deterministic `source_sequence` ties (`../hoot-polars/src/polars_adapter.rs:26-28`, `99-118`). This is narrower physical storage with a wide logical interface, not a universal typed long-form table. The query test at `../bigdata/src/query.rs:1563` covers collapsing equal-timestamp narrow parts. Do not accidentally count those physical fragments as independent analytical samples.

Read-only inspection this run of the six original snapshot Parquet footers selected by `../bigdata/target/storage-layout-followup-20261108/setup.json` gives:

| meimcounting / 2026marea / ef11 | Physical rows | Original Parquet bytes | Files |
| --- | ---: | ---: | ---: |
| WPILog | 22,443 | 15,277,987 | 1 |
| Hoot | 2,041,661 | 231,638,814 | 5 |
| Combined | 2,064,104 | 246,916,801 | 6 |

Hoot contributes about 91 times the physical rows and 15.16 times the bytes of WPILog in this paired session. This is strong evidence for this workload, not a universal Hoot multiplier. Bytes are derived Parquet, not original `.hoot` versus `.wpilog` sizes. Row counts come from `parquet_file_metadata(...).num_rows`, not new scans/benchmarks. Exact files and bytes: `../bigdata/target/ducklake-comparison-20261108-230004/manifest.json:1797-1829`; corresponding files are under that snapshot's `files/` tree. The Hoot rows comprise source `4d75b9024edb3f1f` (327,898) and source `913ec10c50187f97` (1,713,763); WPILog source `512ac639e01e3f57` has 22,443. Whole-manifest aggregation this run gives Hoot 753 files / 2,279,506,188 bytes and WPILog 146 / 1,411,977,456 bytes; corpus composition differs, so that aggregate is not a paired-source ratio.

The handoff was read fully. Its paired-session replay results favor safely pruned Parquet over per-robot DuckLake for forward-fill, while broad analysis and setup/memory often favor DuckLake (`../bigdata/docs/parquet-ducklake-agent-handoff.txt:40-95`, `105-138`, `228-251`). The layout harness explicitly retains all origins before forward-fill (`../bigdata/bench/experiments/storage_layout_followup.py:92`, `130-143`). Its raw battery workload filters WPILog at line 141; the forward-filled battery workload at line 142 aggregates the combined timeline. Therefore the backend comparisons retain equal semantics and are valid for those workloads; they do **not** measure the incremental cost of Hoot inclusion or demonstrate which backend wins a source-scoped default.

Inference: adding Hoot timestamps changes the weighting of `avg(wpilog_battery)` over a forward-filled union even when no Hoot value is projected. It also changes `count(*)`, lag operations and sample-driven charts. Projection pruning alone cannot remove those rows while preserving the existing query's meaning. Explicitly changing the sampling contract is necessary before origin pruning is safe.

## Recommended query behavior and tradeoffs

Expose clearly named robot-scoped WPILog and Hoot raw/analytical relations, with recording filters. Discovery lists all recordings and signals without reading all telemetry. A WPILog-focused session view uses WPILog observations only. A Hoot-only session remains fully usable. When a field has multiple eligible independent recordings, preserve attribution or require an explicit recording/combination choice; never silently coalesce their values solely because names match.

Offer two explicit cross-source operations with different semantics: (1) union selected aligned observations and forward-fill on their combined sample timeline; (2) attach Hoot state with a backward as-of lookup at selected WPILog/event samples. The latter preserves the driving sample count. Return contributing source time and value age, obey established continuity and expose uncertain alignment. A sample-weighted mean on the union is not a duration-weighted mean. Exact timestamp joins are not the general alignment operation for asynchronous data. Choose tie ordering and freshness rules in the shared query contract rather than inventing universal tolerances here.

A mixed per-robot physical table with format/source partitions can be an acceptable implementation if plans demonstrably eliminate unselected sources before expensive processing. Existing layout experiments already partition DuckLake by origin/source (`storage_layout_followup.py:109-110`), so "one table" does not necessarily mean interleaved bytes. Separate format tables provide a clearer cost boundary, smaller format-specific schemas and independent compaction policies. Their costs are more schema/view management and explicit cross-table query planning. Separate catalogs are unnecessary for this distinction; the handoff's topology experiment supports a shared catalog and documents the transaction coordination cost of separate catalogs (`parquet-ducklake-agent-handoff.txt:78-94`). This does not directly benchmark separate format tables.

Keep the existing grouped Hoot representation as the initial candidate. Source separation does not imply rewriting everything to long-form or one enormous wide table. Typed long-form can make signal filtering explicit but introduces row multiplication and pivot/join costs; those are design tradeoffs, not measured gains here. The ingestion checklist explicitly leaves device/frame grouping versus typed long-form comparison open (`../bigdata/docs/ingestion-performance-checklist.md`, "Consider narrower Hoot Parquet parts").

Sparse forward-fill must retain predecessor observations needed at the requested interval's start; filtering to only in-range rows loses initial state. Maintain required robot schema/types even when selected parts omit columns. Keep windows within proven recording/clock continuity and cross-source alignment groups; do not simply reuse bigdata's match-only windows or its missing-offset-to-zero fallback as Hawk Scope's R17 implementation. These restrictions follow AD-4-AD-6 and the handoff's pruning cautions at lines 246-251. A query must pin both data membership and interpretation metadata across all selected tables.

## Smallest next test and unresolved decisions

Before changing the backend conclusion, reuse the six-file paired session above and existing isolated engines. Run a bounded comparison of WPILog-only battery analysis, Hoot-only projected signals and explicit combined analysis, using identical requested semantics on each backend. Compare source-separated relations with a mixed table whose source filter is applied before the window. Record selected files/rows, setup, first/warm latency and peak memory; inspect plans for accidental Hoot access. Do not compare WPILog-only results with the old combined average as though they should match. No full-corpus conversion is needed.

Add one tiny correctness fixture containing unequal sample rates, an offset, equal timestamps, a predecessor before the time filter, independent recordings and a clock reset. Assert that adding unrelated Hoot data leaves WPILog-only results unchanged; explicit union and backward-as-of produce their documented different cardinalities; unknown/reset-crossing alignment never forwards values. This test validates the proposed semantic change; the real paired fixture validates its cost.

Unresolved: the user's intended meaning of epoch; acceptable latency/memory budgets; required default driving samples when users select fields spanning formats; production continuity/tie/freshness rules; whether source-pruned mixed tables match separate format tables in this workload. The present evidence supports source-selective defaults and separate physical collections, but cannot quantify the benefit of separate DuckLake SQL tables or select DuckLake versus Parquet for the revised default.

