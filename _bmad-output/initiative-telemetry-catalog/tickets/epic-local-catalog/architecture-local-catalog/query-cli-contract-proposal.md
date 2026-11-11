---
title: Raw query and CLI contract proposal
status: proposal
created: 2026-11-11
updated: 2026-11-11
scope: Shared query and headless interfaces for story 2.1 onward
---

# Raw query and CLI contract proposal

This proposal continues [the storage contract](storage-contract-proposal.md) under adopted LC-1 and LC-2. It defines one shared contract for desktop and CLI, with later agents consuming the CLI. It does not select dependency versions or claim that native enforcement has been tested. Full analytical views remain epic 3; saved analyses/history and agent knowledge remain epics 4 and 5. Proposed command spellings, result encoding and single-statement execution are engineering recommendations for review, not previously approved product decisions.

## Discoverable raw relations

Expose `raw.robot_<stable_id>` for each robot, generated from that robot's current raw table and catalog records within the query's transaction. Discovery returns the exact SQL identifier; users and agents never reconstruct it from display names. Each relation exposes typed `f_<field_id>` value columns plus these reserved metadata columns:

| Column | Meaning and type |
| --- | --- |
| `_hs_robot_id`, `_hs_session_id`, `_hs_recording_id`, `_hs_source_id` | Stable string identities resolved through same-snapshot catalog records. |
| `_hs_source_sequence` | Exact signed 64-bit decoder observation order within a source. |
| `_hs_source_time_us` | Exact signed 64-bit source-clock microseconds; not an assertion of cross-recording alignment. |
| Clock/reset context, when supported | Expose decoder-proven boundaries when needed, derived from source/sequence ranges where possible; no universal per-row segment UUID. |

Only source identity, source time and source sequence are universal physical sample metadata; robot/session/recording attribution is derived in the view. No generation ID or observed-field list is required on every row. For standard WPILog observations, sparse null cells mean the field was not sampled in that row; retain any nested payload nulls in their typed value. If a later decoder can emit an explicit top-level null sample, define its presence representation with that decoder before implementation.

The relation preserves raw row multiplicity, including equal timestamps and unchanged repeated values. Its catalog joins must be one-to-one; core relationship checks prevent a missing or duplicate registry row from silently dropping or multiplying samples. A generated raw relation does not fill values, align time, filter sessions, or apply a separate source-selection state. Current-generation replacement happens in the physical table under the storage protocol; it is not a hidden query filter.

Expose read-only discovery relations for robots, sessions, recordings, sources and fields. Field discovery returns field ID, exact SQL column identifier, source name/binding, logical type, known unit/description and applicable robot/source identities. Stable IDs avoid collisions with user names; the caller can alias columns to readable labels. Incompatible same-name fields remain distinct. Human-friendly mapped signal names and aligned analytical views are epic 3 extensions.

SQL chooses all participating data. Catalog UI selection may prefill visible, editable predicates only. There is no required robot/session query flag, hidden predicate or mandatory extra selection step. SQL result columns are exactly the user's projection: do not append attribution columns to aggregates, change grouping, or infer contributing sessions from a projected label. Raw relations make attribution available; result metadata identifies the library and starting snapshot, not unverifiable row-level lineage. Queries without `ORDER BY` have no ordering promise; source time/sequence can express source-local order, while an ordering across recordings does not establish synchronization.

## Execution and read-only enforcement

Accept one parsed, result-producing read query per request, including CTEs, joins, subqueries, aggregates, windows and set operations. Permit a trailing semicolon and comments. Reject multiple statements before any user statement executes. Discovery commands cover schema inspection; mutation, transaction-control, configuration, attachment, extension-loading, maintenance and export statements are not accepted by the analysis endpoint. A future script feature would be a separate decision, not silently supported by splitting on semicolons.

Use an isolated query engine instance/configuration, separate from write-capable application operations. Trusted bootstrap loads the packaged extensions, attaches the existing DuckLake catalog with `READ_ONLY` and creation/migration disabled, and creates only the connection-local bindings needed for the requested query. Hold the shared lifecycle lock and establish the transaction snapshot before reading metadata or constructing bindings. Execute the user statement once; do not run it during validation or run a second query to count all results.

Read-only attachment and statement classification are layers, not sufficient proof by themselves. On the pinned native runtime, test and block reachable write paths, including dynamic SQL execution and extension helpers callable from a SELECT. Preload only required packaged extensions, disable installation/autoload, prevent user-controlled attachments/configuration changes and keep query instances separate from mutation operations. Bootstrap-generated views contain trusted application SQL, not imported source strings. Execute user SQL once; do not validate by running it.

Do not commit to building a general recursive SQL capability language or exhaustive function allow-list before the runtime probe establishes what controls are necessary and available. Choose the smallest enforceable boundary that passes direct and indirect mutation tests; if it cannot be enforced, leave that gate open rather than falling back to a keyword filter. The synthetic SQLite authorizer is not evidence for DuckDB enforcement.

The tracer only needs imported catalog reads. Whether to allow arbitrary external read-only files/URLs is a separate product choice, not a consequence of read-only SQL. Defer that choice and any general filesystem sandbox; do not silently make catalog-only access an adopted restriction. External writes, runtime extension installation and mutation helpers remain incompatible with the read-only endpoint. This is a local application's mutation boundary, not a claim of hosting hostile SQL safely.

Query cancellation closes its cursor and transaction and releases the lifecycle lock. A streaming or lazy result keeps those resources until consumed or explicitly closed. The initial CLI materializes a bounded result before producing its envelope, so callers never mistake an interrupted JSON stream for a completed response. Desktop may display incremental rows but labels them incomplete until completion. Later execution-history persistence is a separate core mutation and must not confer write authority on user SQL.

## Typed result envelope

Keep one versioned JSON envelope with `api_version`, `ok`, and query `data` containing ordered `columns`, `rows`, `complete`, and starting `snapshot_id`. Use one `run_id` for execution identity; do not add a second request ID. A run ID need not imply persisted history before epic 4. Column descriptors need only name and logical type, plus encoding when it differs from ordinary JSON. Array position is the ordinal; `rows.length` is the returned-row count. Do not add unknown nullability or echo every resource setting into each response.

Rows are arrays in column order, preserving duplicate SQL column labels. Core/desktop results remain native typed values. The CLI serializer supports the types exercised by real telemetry and ordinary analysis first:

| Logical value | JSON encoding |
| --- | --- |
| Small integer types and bounded control counts | JSON number. |
| BIGINT/UBIGINT/HUGEINT and exact decimal | Decimal string for the entire typed column, with precision/scale where applicable; no value-dependent rounding. Snapshot identifiers are strings too. |
| Boolean/string/UUID/null | Ordinary JSON boolean/string/null. Null differs from an empty string/list. |
| Finite floating point | Round-trip JSON number for the declared type. |
| NaN and infinity | Defined string tokens in a float-typed column; no per-cell wrapper object. Never silently replace them with null. |
| Binary | Base64 string with a binary encoding descriptor. |
| Arrays of supported values | JSON arrays using the same element-type rules. |

Do not design a universal recursive wire format for every DuckDB struct/map/temporal type before a fixture needs it. Unsupported output types return a clear error, with an explicit SQL cast available when appropriate; the raw stored data stays typed and intact. Add exact encodings with the relevant feature, not by arbitrary stringification. Negative-zero preservation and other special float details belong to the chosen serializer's conformance test, not a new wrapper on every ordinary value.

Bound output rows/bytes and execution resources using the platform/workload budget; do not inherit the prototype's numerical limits. Truncated output returns `complete: false` and `limit_reason` with the effective limiting value, retaining complete rows only. If metadata alone cannot fit, return an error. Detect an extra row within the same execution rather than rerunning a count query. Timeout/cancellation/resource exhaustion are errors, not empty success. Callers can narrow their SQL or request a different supported limit. A new query uses a new snapshot; no hidden pagination re-execution or silent query rewrite is allowed. Full limit configuration can be documented or inspected separately instead of repeated in every result.

## CLI operations and outcomes

Proposed shape: `hawk-scope [--library PATH] <command>`. Library selection is a storage location, not a hidden robot/source filter. `--json` requests the versioned envelope; stdout contains exactly that envelope and stderr contains diagnostics/progress. Human output can format the same core result. Query input accepts exactly one of `--sql TEXT`, `--file PATH` or stdin; SQL file reading belongs to the CLI adapter, not SQL filesystem privileges.

| Operation family | Core behavior |
| --- | --- |
| `catalog robots/sessions/recordings/sources` | Discover stable IDs, available relations and provenance; any discovery filters are explicit in the request. |
| `schema --robot ID` | Return exact relation/column identifiers and typed field bindings for SQL composition. This does not set later query scope. |
| `query` | Execute one read-only query with the shared typed result and cancellation contract. |
| `robot create` | Validate name/season/optional team metadata and commit through shared mutation rules. |
| `import` | Accept explicit paths, destination robot and required grouping/duplicate choices; support a nonmutating preview. Missing choices return structured details and no silent reassignment. |
| Later lifecycle/metadata commands | Use the same operation/error/identity envelope; their syntax belongs to their owning story. |

CLI preview and desktop review use the same grouping model. Import applies shared rules to each file and revalidates against committed state. A pending choice must not hold a publication lock. Do not add a recording-status monitor or require a clean recorder shutdown. Completed imports mean supplied bytes were successfully processed and published under the format's rules.

An error envelope has `api_version`, `ok: false`, and `error` with stable `code`, human `message` and optional structured `details`. Retry guidance appears only where it is meaningful. Query failures include the same run ID and starting snapshot when already established. Error codes distinguish invalid arguments/SQL, read-only violation, required choice, missing library/entity, revision conflict, busy, unsupported format/version/result type, I/O/disk exhaustion, timeout, cancellation and indeterminate commit. Messages are not API identifiers; do not expose only engine exception strings.

Import idempotency comes from robot identity plus full content identity checked under the writer lock. The source row commits with its data and serves as the durable success marker. The CLI can retry an import and skip committed successes without a caller-generated request ID or a persistent batch/child operation hierarchy. A changed destination or unresolved cross-robot match still requires the accepted explicit choice. Concurrent attempts use separate staging locations; under the writer lock only one can publish the same robot/content pair.

For non-idempotent operations introduced by later stories, define revision checks and an internal operation token at that boundary if needed. Do not require a general public operation-inspection API in the tracer. A token stored on the source describes its current publication only; a superseded token cannot prove a historical operation outcome.

Imports return per-file results on both complete and partial outcomes: input/destination, source ID when known, and `imported`, `duplicate_skipped`, `failed`, `cancelled`, `not_processed` or `indeterminate`, with reason/required-choice details. All duplicates skipped is successful. Failure, unresolved choice, cancellation or indeterminate publication produces a nonzero command result while retaining committed successes. A missing marker is not proof of rollback until the prior connection is settled; shared core recovery performs that check. Never show an uncertain commit as definitive success or failure.

Proposed exit codes: 0 for completed success, including visibly truncated query previews; 1 for operation failure/partial import; 2 for invalid command arguments; 130 for user cancellation. Typed error codes carry finer distinctions. A broken stdout pipe is nonzero and closes query resources; mutation completion is not undone by an output failure, so callers reconcile committed source state or retry the idempotent import rather than infer rollback from the process exit alone.

## Evidence and remaining verification

The current `src/data.rs` implements synthetic SQLite query checks and small output caps; it supplies test ideas only. `../bigdata/src/query.rs` supplies parser-based evaluation and source-ordering evidence, but its broader query path and historical double-execution behavior are not adopted. The generated bigdata skill's JSON discovery/query workflow is reference material, not a command compatibility promise.

Primary documentation checked 2026-11-11: [DuckLake connecting](https://ducklake.select/docs/stable/duckdb/usage/connecting) documents read-only attachment and disabled creation in that mode. [DuckDB execution controls](https://duckdb.org/docs/2.0/operations_manual/securing_duckdb/overview) describe external-access, extension and configuration restrictions; they are defense-in-depth rather than a sandbox. The proposal needs a pinned-runtime proof of the combined boundary, not merely the presence of those options.

Before story 2.1 starts, select this contract's public shapes and exact parser/function enforcement route and name executable fixtures. Story 2.1 acceptance checks normal CTE/join/window queries, no hidden selection, equal-time/repeated samples, sparse missing values, large integers beyond 2^53, duplicate result labels, supported arrays and explicit truncation. Also reject direct writes, chained statements, nested mutation functions, external writes and settings/extension bypasses while demonstrating ordinary DuckLake reads still succeed. Prove cancellation/error paths release read transactions and that validation does not execute SQL twice. Verify rejection preserves catalog data/schema and managed originals, allowing only documented transient engine/lock activity. No runtime tests have been run for this proposal.

Still open: the minimum effective enforcement controls in the pinned Rust/native integration, any additional result encodings needed by actual fixtures, resource-limit values and CLI help examples tied to real fixtures. Later analytical sampling/alignment, history persistence and agent-specific knowledge discovery remain with their owning epics. The epic stays unrefined and existing story gates remain in force.
