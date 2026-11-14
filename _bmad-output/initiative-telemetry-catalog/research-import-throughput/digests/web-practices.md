# Official bulk-ingestion evidence
Accessed 2026-11-13 UTC. Publisher: DuckDB Foundation / duckdb-rs maintainers. Documentation pages undated unless stated. Retrieved this run by independent web researcher with no project context.

1. https://raw.githubusercontent.com/duckdb/duckdb-rs/v1.20000.1/crates/duckdb/src/appender/arrow.rs — exact pinned release has append_record_batch; splits to duckdb_vector_size, allocates/converts chunks then duckdb_append_data_chunk. Not zero-copy.
2. https://raw.githubusercontent.com/duckdb/duckdb-rs/v1.20000.1/crates/duckdb/src/appender/mod.rs — appender-arrow feature gate; append_rows loops append_row; row conversion allocates vectors; explicitly check flush errors, Drop cannot report them.
3. https://raw.githubusercontent.com/duckdb/duckdb/v2.0.0/src/include/duckdb.h — direct chunk APIs exist; reset invalidates data/validity pointers; direct FFI adds ownership/type-safety burden.
4. https://duckdb.org/docs/2.0/data/appender — buffers and uses connection transaction; flush checks constraints. Explicit per-source BEGIN/COMMIT preserves source atomicity.
5. https://duckdb.org/docs/2.0/data/parquet/tips — row group default 122880, minimum2048; row-group/file/thread choices trade compression, memory, parallelism and pruning. Not a telemetry performance guarantee.
6. https://ducklake.select/docs/stable/duckdb/metadata/adding_files — stable1.1: transactional registration without copying, ownership transfers to lake; allow_missing uses initial defaults, not type repair; extra and invalid field IDs fail. Types constrained.
7. https://ducklake.select/docs/stable/duckdb/usage/schema_evolution — metadata evolution avoids rewriting existing files; precision-loss promotions exist, so exact types must be kept. No quantitative schema-growth cost supplied.
8. https://ducklake.select/docs/stable/duckdb/advanced_features/data_inlining — default10 rows, per-schema-version inlining; raising threshold moves telemetry into metadata, no evidence that it cures bulk throughput.
9. https://ducklake.select/docs/stable/duckdb/maintenance/merge_adjacent_files — each insert without inlining creates file(s); generally aim for files at least a few MB, bounded compaction can consume substantial memory; auto_compact is not automatic after-write invocation.
10. https://duckdb.org/docs/2.0/guides/performance/how_to_tune_workloads — reuse connections; disabling preserve_insertion_order can reduce large-import memory where physical order is unnecessary; configure spill but not all memory is bounded by the engine limit.

Version caveat: DuckLake stable docs say1.1. Exact local extension capabilities must be probed separately. No source gives a universally optimal batch size or throughput for this workload.
