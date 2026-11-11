# Query and CLI simplification review

Date: 2026-11-11. Review of the unadopted query and storage proposals, supported by primary documentation and inspection of `../bigdata`. Recommendations below are design judgments, not runtime verification. The approved requirements remain read-only analysis and SQL-selected sources.

## Keep the useful contract; reduce transport bookkeeping

| Item | Recommendation | Reason and consequence |
|---|---|---|
| Ordered column descriptors and row arrays | Keep | SQL permits duplicate output names; arrays preserve their positions without inventing unique keys. Include column name and logical type. |
| Actual JSON null | Keep | A missing SQL value must not become the string `"NULL"`; that string can be real telemetry. |
| Exact integer and decimal transport | Keep for BIGINT/HUGEINT and exact decimals; ordinary bounded counts and small integer types can be numbers | JSON consumers commonly use binary64. Integer values outside its exact range need strings. Encoding every small integer as a string is defensible but not necessary. Define encoding by column type, consistently, rather than switching based on each value. |
| Nonfinite floats | Keep an explicit policy; simplify tags | JSON cannot represent NaN or infinity as numbers. A typed float column can use documented string tokens for these values, including negative zero if exact sign preservation matters; a per-cell object such as `{"float":"NaN"}` adds little when column type already disambiguates it. |
| Binary and telemetry arrays | Keep | Base64 bytes and recursively encoded primitive arrays cover real WPILog types. Preserve empty arrays distinctly from null. |
| Fully general nested structs, maps, intervals and temporal component formats | Defer until required by fixtures or supported SQL output | These are usable DuckDB results but a complete independent type protocol is a larger feature. State the initial supported result types and return an explicit unsupported-result-type error for others; users can explicitly cast in SQL. Do not silently stringify arbitrary values. |
| `ordinal`, `returned_rows`, `nullable: unknown` | Remove | Position and row count are derivable; unknown nullability adds no information. Avoid multiple representations that must agree. |
| Both request and execution IDs | Remove duplication | A synchronous local CLI has no demonstrated need for two IDs. Introduce one run ID with query history when that consumer exists. Import idempotency is a separate concern. |
| Full limits map and elapsed time on every result | Optional diagnostics | Keep execution bounds, but their full echo is not required for interpreting rows. A truncation reason and relevant reached cap suffice; elapsed time can be verbose output or later history. |
| Library/snapshot context | Keep once per result where it supports consistency/history | It records which catalog was queried; it need not be repeated on every row or duplicated across envelopes. |

RFC 8259 explains the interoperable exact-integer range and excludes nonfinite JSON numbers. This supports explicit numeric encoding, not a new all-purpose tagged-value framework. Arrow already provides typed columns and validity information for native execution; JSON should be the small CLI adapter around those values. [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259), [Arrow columnar format](https://arrow.apache.org/docs/format/Columnar.html).

## Raw-row metadata

Keep source identity, timestamp and source order sufficient to locate each observation. Expose robot/session/recording convenience columns through catalog joins or views instead of requiring physical repetition in every row. An internal publication generation need not become an ordinary raw SQL field merely because replacement uses it.

Defer `_hs_observed_fields` until a concrete decoded source distinguishes a top-level explicit-null observation from no observation. WPILog's standard value types have no general null sample type; its Finish control record ends an entry and is not a null observation. Custom types are permitted, so this is not proof that no future decoder will need presence information. If such a fixture appears, add the smallest appropriate representation then. Arrow validity alone would not preserve absence versus explicit null: both map to null without additional semantics. [WPILog specification](https://raw.githubusercontent.com/wpilibsuite/allwpilib/main/datalog/doc/datalog.adoc).

## Read-only enforcement: retain the requirement, narrow the implementation promise

Keep a separate query connection with read-only DuckLake attachment, no automatic creation/migration, preloaded required extensions, disabled extension autoload/install, locked configuration, cancellation and resource limits. Keep one result-producing statement as an initial endpoint simplification; it is not a security guarantee. SQL itself remains responsible for choosing sources.

Do not claim that parsing a SELECT or opening the catalog read-only proves all SQL is read-only. DuckDB exposes functions that execute serialized SQL, and extensions can expose other side effects. Conversely, promising a complete recursive scalar/function whitelist before testing the pinned runtime risks building and maintaining a private SQL dialect. First prove a small supported runtime configuration against concrete mutation paths: DDL/DML, COPY/export, ATTACH/configuration, extension install/load, dynamic SQL and any exposed SQLite writer functions. If a dangerous capability cannot be disabled reliably, restrict or reject it explicitly. An exhaustive sandbox remains an unproven claim, not an acceptance criterion already met. [DuckDB SQL/JSON functions](https://duckdb.org/docs/current/data/json/sql_to_and_from_json), [DuckDB security guidance](https://duckdb.org/security), [DuckLake connection options](https://ducklake.select/docs/stable/duckdb/usage/connecting).

Catalog-only access and prohibition of arbitrary external reads are additional product restrictions, not logical consequences of read-only analysis. It is reasonable to support only managed catalog relations in the first tracer, but label that as initial scope. Do not introduce hosted adversarial-SQL infrastructure or extra source selectors to satisfy this local workflow.

## Output limits and CLI errors

Keep row/byte bounds, cancellation and explicit truncation. Never run the query again just to report a full count. A cap is meaningful even for trusted SQL because accidental large output is common. Distinguish successful bounded previews from execution failure; a timeout should not silently masquerade as an ordinary complete result. The exact default caps can follow measurements on representative recordings.

Keep `catalog`, `schema`, `query` and explicit import/robot actions. Prefer a small stable error vocabulary with readable detail; add a distinct code only where callers have a different recovery action. Cancellation, busy/conflict, invalid input and uncertain committed outcome can warrant distinctions. Avoid mirroring every engine error as a permanent public enum or exposing a generic operation service merely to support a local import command. Import protocol details are reviewed separately.

## What ../bigdata demonstrates

- `src/query.rs:332` executes through Arrow and obtains column types. This supports retaining typed native values and schema-driven JSON encoding rather than designing a second internal value system.
- `src/query.rs:374` onward converts values to display strings, including the literal `NULL`; its optional `QueryCell` path distinguishes null, boolean and numeric text. Reuse the lesson about exact numeric text, not the ambiguous display-string wire contract.
- `src/query.rs:404` calls `get_total_count` after truncated output. Do not copy this: rerunning arbitrary analysis adds cost and can observe different results.
- `src/lib.rs:539` and the CLI query formatter around `src/cli.rs:1940` use columns, row arrays and a truncation flag. This is evidence that a compact result is usable, not justification for adopting historical implementation choices wholesale.
- `src/query.rs:103` uses DuckDB's serialized parser to inspect statement shape. Useful precedent for parsing, but not evidence of complete side-effect enforcement.

Recommended next refinement is a tiny golden fixture set: int64 beyond 2^53, SQL null versus literal `NULL`, NaN/infinity, binary, an empty list, duplicate column names, a capped result and concrete attempted writes. These fixtures decide the initial encoder and read-only gate without making a full serialization framework or threat model a prerequisite.
