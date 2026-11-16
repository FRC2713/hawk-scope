# Comparison and DuckDB evidence

Accessed 2026-11-16; researcher: parent. Bigdata code at 3ce7965860a0c76f2dc6695cac8f6d4fa1b23de9. This comparison did not use a fresh-context firewall.

- Bigdata creates robot-owned field identity views `v_r{robot_id}_fields`: sorted raw-name alternatives become COALESCE expressions, projected to identity short_name; regular execution wraps expressions with last_value IGNORE NULLS. Metadata is aligned timestamp, original timestamp, robot, event and match. Source: ../bigdata/src/query.rs:303-379 (register_field_identity_view) @ 3ce7965.
- Group names still embed robot and group IDs, with a sanitized canonical suffix. Source: ../bigdata/src/query.rs:579-606 (schema_group_view_name) @ 3ce7965.
- Forward filling partitions by robot/event/match and orders by aligned time/origin/source/original time/sequence; QUALIFY collapses sequence rows. This is a different continuity policy from Hawk Scope, not evidence of suitability. Source: ../bigdata/src/query.rs:655-660 (analytical_window) @ 3ce7965.
- Lake raw view creation joins committed active source inventory and UNION ALL BY NAME across tables; this is not merely free renaming. Source: ../bigdata/src/lake.rs:756-800 (create_view) @ 3ce7965.
- Agent guidance tells callers to discover the actual view name, use short names, and explicitly project compatible columns for cross-robot comparisons. Source: ../bigdata/src/prompts/analysis_knowledge.md:3-25 (Available SQL VIEWs) @ 3ce7965. Documentation is evidence of guidance, not proof its every SQL claim is correct.
- Robot field identities are unique on (robot_id, short_name), not globally. Source: ../bigdata/src/db.rs:111-130 (schema migration SQL) @ 3ce7965.

External primary sources: DuckDB Foundation, documentation undated, accessed 2026-11-16. These establish engine capabilities, not Hawk Scope implementation or benchmark results.

- https://duckdb.org/docs/2.0/sql/statements/create_view : views are not materialized; query is run when referenced; schema-qualified names and CREATE OR REPLACE VIEW supported; duckdb_views() exposes definitions.
- https://duckdb.org/docs/2.0/sql/statements/create_macro : native scalar and table macros support parameters; additional API, not required for static named projections.
- https://duckdb.org/docs/2.0/sql/dialect/keywords_and_identifiers : ordinary and double-quoted identifiers are case-insensitive; quote escaping doubles quotes. Do not depend on automatic duplicate-column suffixing as a stable naming policy.
- https://duckdb.org/docs/2.0/data/parquet/overview : projection and filter pushdown available on Parquet scans; does not prove propagation through Hawk Scope windows, joins or DuckLake.

Hawk Scope pins duckdb and libduckdb-sys 1.20000.1 in Cargo.toml/Cargo.lock at fe88d30. No new-version-only SQL feature is needed by the recommendation. No runtime or performance test was executed for this digest.
