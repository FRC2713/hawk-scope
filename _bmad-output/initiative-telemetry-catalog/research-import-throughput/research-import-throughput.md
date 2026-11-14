---
title: Telemetry import throughput — evidence
type: codebase
repository: C:/Users/wtoth/Src/hawk-scope
commit: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
branch: master
status: complete
validation: normal
created: 2026-11-13
updated: 2026-11-13
claims: {unverified: 1, verified: 7}
---

# Telemetry import throughput

The current writer combines two costly choices: a new physical column for every source-field binding, and a separate engine append/flush for every field buffer. The implementation explicitly traded many simultaneous wide appenders for one at a time to avoid quadratic memory growth. That rationale is documented in code; a comparative performance justification for the resulting design was not found in the inspected history. Exact observations do not inherently require either choice. [1][2]

A new bounded experiment retained the same sparse observations while changing write granularity: 128 per-field writes took 3.02–3.63 seconds and produced 128 files; one bulk insert took 0.156–0.168 seconds and produced one file. Adding 1,024 unused historical columns made the per-field case take 17.74–29.80 seconds. These are synthetic SQL write-path results, not measured Rust application speedups. [14]

The implementation proposal is in [the separate performance plan](../plan-import-throughput.md). This report records evidence and its limits.

## Questions and scope

1. How does Hawk Scope prepare, store, query and regenerate exact observations?
2. Why was the current buffering strategy introduced?
3. How does Bigdata ingest and query telemetry, and what did its experiments establish?
4. What bulk-ingestion mechanisms are documented and available in the pinned runtime?
5. What do bounded experiments establish about batching and schema width?

Code/history claims use Hawk commit `8a4ddb339bc245472c6b4cdbca168a54604a19ce` and clean Bigdata commit `58ac589bd06a2be6ab4bd89e05123b45209f7443`. Current uncommitted progress/logging additions were separately inspected; they do not change the physical schema or 8,192-observation per-field threshold. Research did not alter production code or user libraries. Three independent researchers and a fresh-context verifier supplied the digests in this folder. [1][4]

## 1. The current import path

The importer copies and hashes the original, syncs it, reads the staged bytes into memory, and traverses the decoder to collect field bindings and observation counts. It then acquires the writer lock, checks duplicate content and ownership again, retains the original, starts a transaction, inserts catalog metadata, adds a typed column for each field, traverses observations again, writes telemetry and controls, and commits. Cancellation/failure rolls back; uncertain commit acknowledgement is reconciled against the source marker. `src/core/import.rs:619 (import_assigned) @8a4ddb3`. [1]

Each WPILog start/lifecycle or Hoot schema signal receives an independent field ID. One telemetry row stores source ID, source sequence, original microseconds, and exactly one populated value column; the other field columns are null. Scalar integers, floats, booleans, strings, supported arrays, and opaque binary records retain their types. Same timestamps and repeated values remain distinct observations. `src/core/import.rs:1094 (prepare_fields) @8a4ddb3`, `src/core/import.rs:905 (flush_field) @8a4ddb3`. [1]

The physical table is per robot. Each new source adds new generated field columns, even when it repeats existing names and declared types. Field identities therefore grow both the catalog and the physical table schema. `src/core/storage.rs:192 (create_robot) @8a4ddb3`, `src/core/import.rs:803 (import_assigned) @8a4ddb3`. [1]

Buffers are per field, capped at 8,192 observations each. Every full buffer opens an appender for the three attribution columns plus that field, appends rows, explicitly flushes, and drops it. At the end, each residual buffer does the same. A field with one remaining value therefore causes its own final flush and progress increment. A separate controls appender remains open. The threshold bounds rows per field, not total bytes: many fields or large arrays/blobs can still consume substantial memory. `src/core/import.rs:1185 (write_telemetry) @8a4ddb3`. [1]

Queries construct wide raw views with attribution joins. Regeneration verifies retained bytes and existing field bindings, then uses the same writer to replace only that source's derived rows inside a transaction. A storage change therefore affects import, raw query construction, regeneration, backup/restore and maintenance—not just one loop. `src/core/query.rs:166 (snapshot) @8a4ddb3`, `src/core/import/regenerate.rs:52 (bind_fields) @8a4ddb3`, `src/core/import/regenerate.rs:241 (regenerate_controlled) @8a4ddb3`. [3]

Existing tests cover large exact integers, arrays, opaque bytes, entry reuse, same-timestamp observations, Hoot collisions across a flush boundary, duplicates, rollback, retained originals, regeneration and held-reader snapshots. Private decoder-oracle tests are ignored unless explicitly enabled. They are preservation evidence; their existence does not establish import throughput. [3]

## 2. Why it was written this way

Commit `4d96f6a2034b4ff28e26c18610b3480b9ff52dec`, “Implement telemetry catalog and simplify egui desktop” (2026-11-11), already includes the narrow buffers and the comment explaining quadratic memory growth from keeping one wide appender per field alive. Commit `a51ad948baed805362034b9aa24e36e00c47f1d8`, “feat: regenerate telemetry from retained originals” (2026-11-12), extracts and reuses the existing writer; it does not introduce that strategy. [2]

The evidence supports a local memory workaround, not a measured selection of the fastest durable layout. Preserving separate field lifecycles explains why identities were kept distinct. It does not establish that those identities must each be physical columns. No comparative layout benchmark or PR rationale was found within the inspected history; the repository has no configured remotes for a PR lookup. This is a limit of the search, not proof that no discussion ever occurred. [1][2]

## 3. What Bigdata does differently

Bigdata separates conversion from publication. WPILog conversion writes typed 10,000-row Parquet parts. Hoot uses a stable writer per parser group and rotates before the next batch after reaching 250,000 rows; that is a threshold, not an exact maximum. Compatible named columns are reused across sources rather than receiving a new physical column for every source binding. The code does not establish a whole-process memory bound for its decoders. [4]

Publication gathers the entire source's files and calls `ducklake_add_data_files` once inside one transaction with schema changes and source/part inventory. Incompatible logical types are rejected. When physical types still differ after compatibility checks—for example, nested NULL-list types—Bigdata can create immutable files with normalized types. Before registration, it casts their values back and checks equivalence using `EXCEPT ALL`. Missing-column tolerance is not a substitute for type compatibility. [4][5]

Its historical three-log registration screening reported 136.633 seconds for commits per part, 16.643 seconds for per-source transactions with looped calls, and 13.428 seconds for per-source bulk registration. These were single, fixed-order, warm-cache runs over already converted data; normalization, creation and verification were separate. Hawk already commits per source, so those ratios must not be presented as a transaction fix available to Hawk. The transferable evidence is bulk source publication and typed files. [5]

Bigdata is not an unqualified performance oracle. Its recorded migration of 160 sources and 899 parts took about 57 minutes including exact normalization checks. Its filesystem publication, DuckLake transaction and application SQLite reconciliation also have separate boundaries. Its analytical views forward-fill and select among equal-timestamp rows; those output counts cannot certify exact raw-observation preservation. Hawk should retain its existing observation and publication guarantees. [4][5]

## 4. Official guidance and pinned API feasibility

The pinned Rust release `duckdb 1.20000.1` implements `append_record_batch`, gated by `appender-arrow`, which Hawk does not currently enable. The method converts Arrow arrays into DuckDB-sized data chunks and calls the chunk append API. It is not zero-copy. In contrast, `append_rows` loops through `append_row`; replacing the method name alone would retain row-level conversion and allocation. Explicit flush errors must be checked before commit because errors during Drop cannot be returned. [6]

DuckDB appenders buffer work and use the connection's transaction. Bulk batches and commit boundaries are separate concepts: one source can contain many bounded batches and still publish atomically. Direct C chunk APIs also exist in DuckDB 2.0.0, but add pointer-lifetime, validity-mask and type-safety responsibilities. No retrieved evidence justifies adopting custom unsafe FFI ahead of the supported Rust batch API. [6][7]

Parquet registration avoids copying already-written files and is transactional. Registered files become DuckLake-owned and may later be deleted by its maintenance. Missing columns use initial defaults with `allow_missing`; unsupported type/field-ID mismatches are errors. Hawk's actual extension (`417a9117f5`) accepted missing historical columns in this run's probe. General DuckLake documentation currently describes stable 1.1; the tested capability is stronger evidence for this exact deployed build than assuming every current option exists. [9][14]

Parquet row-group size, file size, compression and thread count trade CPU, memory and scan/pruning efficiency. DuckDB documents a 122,880-row default row group and 2,048-row minimum; these are starting points, not telemetry-specific tuning results. DuckLake's compaction guidance prefers avoiding many tiny files, while compaction itself can consume memory. Increasing inlining moves more data into the metadata catalog and is not an evidenced substitute for bulk ingestion. [8][11][12]

Connection reuse and explicit ordering keys can reduce ancillary costs. Disabling physical insertion-order preservation is only valid if the source sequence remains exact and consumers explicitly order when needed. Engine memory limits do not bound every application allocation or decoder buffer. These are secondary questions after write granularity and schema width. [13]

## 5. Reproducible bounded experiment

`ingestion_probe.py` creates a new temporary catalog for each case. Python DuckDB is 2.0.0; it loads Hawk's packaged DuckLake `417a9117f5` and SQLite scanner `e223dc0149`, uses four threads and a 1 GB engine limit. The initial comparison has 8,192 observations across 128 DOUBLE fields, one populated value per row, explicit source/sequence/microseconds, and one transaction in every case. Two repetitions reverse mode order. No user catalog is opened. [14]

| Write strategy | Historical columns | Write + commit, seconds | Parquet files | Parquet bytes |
|---|---:|---:|---:|---:|
| Per-field insert | 0 | 3.018–3.633 | 128 | 1,645,820 |
| One bulk insert | 0 | 0.156–0.168 | 1 | 164,771 |
| Parquet creation + registration | 0 | 0.198–0.220 | 1 | 106,014 |
| Per-field insert | 1,024 | 17.740–29.802 | 128 | 14,187,900 |
| One bulk insert | 1,024 | 0.561–0.643 | 1 | 266,999 |
| Parquet creation + registration | 1,024 | 0.307–0.469 | 1 | 106,014 |
| Typed narrow bulk insert, 32-character field IDs | Not applicable | 0.0595–0.0604 | 1 | 109,684 |

All cases checked row count, distinct sequences and each populated field's value/time/field association. A review identified a NULL-comparison blind spot in the initial assertions; `verify_probe.py` rechecks the saved outputs with null-safe comparisons and source/range checks, separately from the unchanged timings. Narrow storage carries an explicit field ID instead of using physical columns as identity and has the same observation count as the sparse format. No aggregation is performed. [14]

**Limits:** SQL generates data and performs inserts, so this isolates engine write shape rather than benchmarking the Rust decoder, Arrow conversion or full application. Only DOUBLE values with unique timestamps/values are covered; repeated-observation and mixed-type preservation still need their own tests. Timing excludes connection initialization, table creation and verification. The historical columns have no historical rows; they isolate schema width, not archive scan costs. Two warm-machine observations are screening evidence, not distributions or release acceptance. Compression paths differ between engine insertion and explicit ZSTD COPY. Peak RSS, list/blob behavior, cancellation, migration and projected query latency remain implementation gates. [14]

The preceding application investigation measured a real 1.5 MB Q48 log at 18.373 seconds through an existing release CLI, versus 0.430 seconds through wpilog-polars conversion, and an instrumented current-core run at 26.097 seconds with about 84% in telemetry writing. Those are prior-run observations recorded in the earlier plan, not rerun or promoted to controlled benchmarks here. The output semantics differ. [15]

## Source appendix

All web sources retrieved 2026-11-13 UTC; documentation dates are unspecified unless noted. Local source dates are commit dates, not measurement dates.

| Ref | Source | Evidence location |
|---|---|---|
| [1] | Hawk import/storage/README, baseline8a4ddb3 | [Writer digest](digests/writer-history.md); code citations above |
| [2] | Hawk introducing and regeneration commits, 2026-11-11/12 | full commit IDs in section2; [writer digest](digests/writer-history.md) |
| [3] | Hawk query/regeneration and preservation tests, baseline8a4ddb3 | [Writer digest](digests/writer-history.md) |
| [4] | Bigdata code, commit58ac589 | [Bigdata digest](digests/bigdata.md), ingestion.rs/lake.rs/query.rs |
| [5] | Bigdata executed experiment/migration reports, 2026-11-11 | docs/storage-real-ducklake-2026-11-11.txt; docs/ducklake-switch-2026-11-11.txt at58ac589 |
| [6] | duckdb-rs maintainers, tagged1.20000.1 | [Arrow appender](https://raw.githubusercontent.com/duckdb/duckdb-rs/v1.20000.1/crates/duckdb/src/appender/arrow.rs), [row appender](https://raw.githubusercontent.com/duckdb/duckdb-rs/v1.20000.1/crates/duckdb/src/appender/mod.rs) |
| [7] | DuckDB Foundation, engine2.0 | [Appender](https://duckdb.org/docs/2.0/data/appender), [C header](https://raw.githubusercontent.com/duckdb/duckdb/v2.0.0/src/include/duckdb.h) |
| [8] | DuckDB Foundation, engine2.0 | [Parquet tips](https://duckdb.org/docs/2.0/data/parquet/tips) |
| [9] | DuckDB Foundation, DuckLake stable1.1 | [Adding files](https://ducklake.select/docs/stable/duckdb/metadata/adding_files) |
| [10] | DuckDB Foundation, DuckLake stable1.1 | [Schema evolution](https://ducklake.select/docs/stable/duckdb/usage/schema_evolution) |
| [11] | DuckDB Foundation, DuckLake stable1.1 | [Merge adjacent files](https://ducklake.select/docs/stable/duckdb/maintenance/merge_adjacent_files) |
| [12] | DuckDB Foundation, DuckLake stable1.1 | [Data inlining](https://ducklake.select/docs/stable/duckdb/advanced_features/data_inlining) |
| [13] | DuckDB Foundation, engine2.0 | [Workload tuning](https://duckdb.org/docs/2.0/guides/performance/how_to_tune_workloads) |
| [14] | New local synthetic experiment, 2026-11-13 | [Probe](ingestion_probe.py), [runner](run_probe.py), [12-case results](probe-results.jsonl), [narrow results](narrow-results.jsonl), [null-safe verification](verification-results.jsonl) |
| [15] | Prior application investigation, 2026-11-12 | [Prior plan/evidence](../plan-catalog-import-diagnostics.md), investigation section |

## Recheck boundaries

Commit-anchored facts remain historical facts. Recheck API availability, extension behavior and Arrow/Parquet type support whenever dependency/runtime versions change. The exact field-type and lifecycle constraints, migration behavior, whole-process memory and query performance must be verified in the implementation spike. No measured application improvement or accepted migration exists yet. Metadata-only schema evolution avoids rewriting old files, but does not promise zero cost for growing schemas. [10]
