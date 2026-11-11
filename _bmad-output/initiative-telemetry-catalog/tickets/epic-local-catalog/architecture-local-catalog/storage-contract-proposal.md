---
title: Local storage contract proposal
status: proposal
created: 2026-11-10
updated: 2026-11-11
scope: Shared persistence seed for stories 2.1 onward
---

# Local storage contract proposal

This is the concrete engineering proposal for the remaining storage gate, under adopted LC-1 through LC-10. It is not production code, a completed validation, or a finalized architecture. Query/CLI presentation and platform version pins remain separate gates. The existing GPUI application is an experiment; its synthetic SQLite schema is not the production seed.

## Schema seed

User direction, 2026-11-11: use the latest stable compatible dependencies when establishing the production build, record exact resolved versions/hashes, and proceed without another version-selection exercise. Compatibility, offline extension packaging and the actual SQLite-WAL implementation remain build checks. Existing prototype dependencies are not production pins. Current upstream references identify [DuckDB 2.0.0](https://github.com/duckdb/duckdb/releases/tag/v2.0.0) and [SQLite 3.54.1](https://www.sqlite.org/chronology.html); these are selection references, not a claim that the DuckDB SQLite extension embeds that SQLite version. Resolve DuckLake and its SQLite extension against the selected DuckDB build and capture their actual versions during setup.

User direction, 2026-11-11: a missing schema for a custom WPILog value is acceptable. Preserve its original payload bytes and declared type, plus any supplied schema; decode supported types normally. Do not invent a schema or discard the observation. Opaque values remain queryable as bytes with an explicit undecoded type; no generic custom-schema editor is required.

Use one DuckLake catalog with two application namespaces: `catalog` for durable library records and `telemetry` for raw data. Keep DuckLake's internal SQLite metadata private to DuckLake. Use one sparse, typed raw table per stable robot identity, with a generated name such as `telemetry.robot_<id>`; never derive physical names from editable robot names. Cross-robot comparison remains explicit SQL over compatible fields. A global union table would create type collisions and unnecessarily couple robot schemas; separate catalogs would break the selected common transaction boundary.

| Application entity | Required identity and relationships |
| --- | --- |
| Library | Stable library ID, application schema version and compatibility information. |
| Robot | Stable robot ID, display name, season, optional team number and creation ordering. |
| Session | Stable session ID, robot ID, match/practice classification, event/match metadata or practice name/tags. |
| Recording | Stable recording ID, session ID, native run/replay identity and clock/continuity provenance; a session can contain several recordings. |
| Source file | Stable source ID, robot and recording IDs, content SHA-256 and byte length, retained relative path, format/version, original filename/folder provenance and decoder version. Multiple files can belong to a Hoot recording. |
| Field | Stable robot-scoped field ID, original source bindings and declared type, unit/known meaning and generated physical column name. Bindings include source and decoder entry identity where needed. Read the current physical column type from DuckLake rather than maintaining a second authoritative type cache. |
| Source publication state | Revision, decoder version and last publication token on the source record, committed with its raw rows; no separate generation on every sample. |
| Mutable entity bookkeeping | Integer revision/local modified sequence and deletion marker where needed; no universal change-event table. |

Use stable application-generated IDs for robots, sessions, recordings, sources and fields; names, paths and team numbers are mutable metadata. Library identity and schema version are library-level metadata. Do not require UUIDs for revisions, sequences or every internal action. Choose the internal ID representation during DDL refinement; public IDs remain opaque strings.

Use full SHA-256 plus byte length and robot identity for import duplicate checking. A committed source record is the authoritative import marker: commit it with the telemetry, then a retry can safely discover that the content already exists. Confirmed cross-robot reuse creates a distinct imported-source identity; it does not move an existing source. Do not infer unchanged signal meaning from matching names/types alone.

Core operations enforce uniqueness and relationships under the writer protocol below; DuckLake does not enforce those constraints. Mutable records carry a revision checked before editing. Use a local monotonic modification sequence, advanced in the same serialized transaction, and retain deletion markers for entities that will need later reconciliation. This meets the accepted internal change-tracking direction without a UUID event graph or replayable sync log. Revision conflicts are local concurrency controls, not a completed offline-merge algorithm. Later cloud design may add a log if its actual protocol needs one.

Each raw row carries only `source_id`, `source_sequence` and `source_time_us` as universal metadata, plus typed field-value columns. Preserve decoder-proven clock/reset boundaries at source/sequence-range level where possible; add row-level segment information only when a decoder requires it. Resolve robot/session/recording through the source registry in the same snapshot. Source sequence is the stable decoder observation order within that source, not an invented total order across recordings. Preserve equal-time observations and repeated samples; never aggregate, resample, forward-fill or deduplicate them during import. Keep timestamps and sequence numbers as exact integers, with checked conversion to signed microseconds and original clock metadata retained when normalization requires it. Do not claim alignment from a shared timestamp alone.

Use generated field column names and a registry so reserved words, punctuation, case collisions and source renames cannot silently change identity. A different type, unit or known meaning gets a distinct field identity/column; no automatic widening into floating point or strings to force compatibility. Same-name ambiguity is exposed for later interpretation rather than guessed. For the WPILog tracer, a null cell in the sparse table means no observation of that field in that row. Standard WPILog values have no null sample representation, so no mandatory per-row observed-field list is needed. Nested nulls inside a custom payload are not absent top-level samples. If a later supported decoder emits explicit null observations, specify the smallest format-appropriate presence encoding before ingesting those values; never collapse them silently. Preserve native scalar/list/structured types where supported and specify any unsupported-type handling in the query/decoder contract. Later mappings and alignment live in this catalog without rewriting source observations. Their full schemas, as well as knowledge/history/saved-analysis schemas, remain owned by their respective epics. Partition keys, row-group/file sizes and sorting require measured selection; do not adopt the experiments' per-source partitioning as a default.

Regeneration atomically checks the expected source revision, deletes its current raw rows, inserts the complete replacement and updates source bindings/decoder version/publication token in one DuckLake transaction. Current queries see only replacement rows; already-running queries retain old rows through the engine snapshot. There is no per-row generation ID or hidden generation filter. Preserve semantic IDs and interpretation associations, rejecting incompatible replacement rather than guessing. An operation token describes the current source publication only; after another publication supersedes it, never claim to reconstruct a historical operation outcome from that token.

The [query/CLI proposal](query-cli-contract-proposal.md) exposes convenient provenance columns through views. These columns need not be repeated physically in every sample. Experimental per-source partitioning, file sizes and sort choices are not production defaults.

## Library files and ownership

The proposed local library root contains the SQLite DuckLake catalog and its sidecars, DuckLake-owned derived data, immutable managed originals, operation staging, and fixed coordination files. Store application paths relative to that root; construct the configured DuckLake data path consistently from the selected root, independent of process working directory. Use a per-source original path initially; physical sharing of originals is unnecessary for the tracer. Never register an external original or shared evidence file as a DuckLake-owned data file.

All supported desktop/CLI access uses the shared core and the same root identity. The first implementation targets local filesystems with verified locking/durability semantics. Network filesystems and direct third-party writers are not covered by this local coordination proposal; future remote access remains epic 6. Do not silently add a service or IPC broker.

## Process coordination

Use two fixed OS-backed lock files per library, with in-process coordination implementing the same rules. Lock-file existence is not ownership. Keep the files in place; do not unlink/replace them while the library is in use. Verify the exact lock implementation on Windows for development acceptance. Verify Linux/macOS locking before release on those platforms; missing Linux/macOS evidence does not block stories or epic handoffs.

| Operation | Lifecycle lock | Writer lock |
| --- | --- | --- |
| Query, catalog inspection, import preparation, regeneration preparation | Shared for the full period managed inputs/staging are used | None during reads/preparation |
| Publish import, edit metadata, apply interpretation, save/history/knowledge mutation | Shared | Exclusive, acquired before opening a fresh transaction and held through commit/rollback/reconciliation |
| Backup reading a protected snapshot | Shared | Only if the chosen backup method needs a quiescent catalog |
| Snapshot expiration, physical cleanup, incompatible schema upgrade or destructive root operation | Exclusive | Exclusive after lifecycle lock |

Acquire lifecycle before writer everywhere; never upgrade a shared lifecycle lock while holding writer. Release ordinary operation locks before attempting exclusive maintenance, then recheck state. Keep query execution out of the writer critical section. All core mutations use the writer lock, not only imports, so uniqueness, revision checks and relationship validation share one serialization point. This extends the accepted import policy into a proposed common implementation.

Destructive maintenance tries for exclusive lifecycle access and defers if the library is busy. This deliberately trades prompt space reclamation for a simpler reader guarantee: no active query/import/backup is evicted and no heartbeat/lease registry is needed. A crashed process releases OS locks; recovery inspects durable operation state, not a PID or elapsed-time guess. A leaked live handle may delay cleanup but must never justify unsafe deletion. Writer waits are bounded and cancellable with an actionable busy outcome; exact timeout/retry values belong to the executable acceptance budget.

DuckLake `CHECKPOINT` can include expiration and file deletion: route it through exclusive maintenance, not a generic writer helper. Disabling compaction alone is not a cleanup barrier. SQLite WAL checkpointing is a different operation and must retain WAL semantics without treating DuckLake data files as disposable. Do not change catalog options inside business transactions as if those settings rolled back with data.

## Backup simplification

For story 2.8, start with a complete, quiescent backup: coordinate writer exclusion, establish a consistent catalog backup using the engine-supported method, and copy its referenced data plus managed originals while lifecycle protection prevents cleanup. Do not copy a live SQLite main file while ignoring its WAL. Publish the backup only after all required files are present, and verify restoration into a separate library. Exact format and platform mechanics remain refinement work. LC-8 permits omitting derived telemetry but does not require that optimization; defer a regeneration-only archive format until its space benefit justifies another recovery path.

## Publication and recovery

1. Hold shared lifecycle access. Copy the supplied original into an attempt-specific staging location, compute its content digest and decode that retained copy. No recording monitor or stability wait is added. A small manifest is justified only for information recovery actually needs; no persistent batch/child request tree is required.
2. Flush the staged original using the platform durability protocol. Acquire writer access and open a fresh transaction. Check same-robot content duplicates, cross-robot matches, relationship validity and expected revisions. A duplicate returns skipped; an unresolved cross-robot match returns for choice without holding the writer lock during interaction.
3. Promote the complete original to its managed path and make it durable before committing references. Insert telemetry and source/session/recording/field records together, including a publication token on the source record. Each completed file commits individually; no unfinished source is declared imported.
4. Commit, then acknowledge success. On an uncertain acknowledgement, end the prior connection/transaction, reacquire writer access and inspect committed source content/revision/publication state before retrying. If the catalog is unreadable, report indeterminate and preserve evidence instead of guessing.

A normal import retry can rescan the requested files: robot-scoped content duplicate checks skip committed successes. There is no mandatory caller-supplied operation ID, durable batch manifest or public operation-inspection service. For regeneration or a later non-idempotent edit, use that operation's expected revision and an internal token where needed; do not generalize a distributed request ledger across every command. A superseded token yields current-state/conflict information rather than an invented historical success result.

A crash before commit may leave staging or an unreferenced promoted original. Such files are unpublished remnants, not successfully retained sources; recovery may discard/reprocess them once no active operation owns them. Resume-in-place of a half-decoded file is not required. Exclusive maintenance can reclaim known uncommitted remnants, but must never delete an original referenced by committed state. A crash after commit is recognized by the committed source marker, preventing duplicate append. This is simpler than bigdata's experimental two-store repair journal because telemetry and application records now share one transaction.

Catalog commit references only durable retained originals. Decoder output staging becomes DuckLake-owned only through the agreed ingestion path; failed/uncommitted derived files are reconciled through DuckLake's catalog and supported maintenance APIs. Never infer current membership by globbing Parquet files. Explicit byte deletion and restore must honor the same lifetime protocol. Native power-loss durability remains a platform acceptance obligation, not a claim established by prior process-kill experiments.

## Query lifetime

Acquire shared lifecycle access before opening the catalog. Begin a query transaction, establish its DuckLake snapshot with a catalog read, and bind schema/field/source/interpretation metadata inside that same transaction. Record the snapshot visible to this transaction, not an attachment-wide last-commit value. Build any connection-local bindings from this snapshot; caches must be keyed by compatible snapshot/schema state. Execute the user read-only query and retain the transaction and lifecycle lock until results are fully materialized or the stream is closed/cancelled. An abandoned iterator must close the transaction and release resources.

Publication uses its independent writer transaction, allowing new imports while the old query retains its view. A subsequent query starts a new transaction. Later execution-history writes use a separate core mutation; they do not turn user SQL into a write-capable connection or extend the read transaction into a history commit. Historical snapshot identifiers describe runs but are not promises to retain those snapshots forever.

## Evidence and acceptance gate

The [bigdata handoff](../../../../../../bigdata/docs/parquet-ducklake-agent-handoff.txt) supports one catalog with per-robot tables, exact integer clocks, WAL readers and atomic source markers in bounded Windows experiments. Its native dev host/release-library success is not a full native release or three-platform validation. [Schema evidence](reviews/schema-evidence.md) maps the proposal to implementation/tests without adopting old schema limitations.

Current primary documentation checked 2026-11-10: [catalog choices](https://ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database) supports SQLite for multiple local clients; [transactions](https://ducklake.select/docs/stable/duckdb/advanced_features/transactions) describes atomic schema/data snapshots; [constraints](https://ducklake.select/docs/stable/duckdb/advanced_features/constraints) leaves uniqueness/relationships to the application. [Cleanup](https://ducklake.select/docs/stable/duckdb/maintenance/cleanup_of_files), [expiration](https://ducklake.select/docs/stable/duckdb/maintenance/expire_snapshots), [checkpoint](https://ducklake.select/docs/stable/duckdb/maintenance/checkpoint) and [snapshot inspection](https://ducklake.select/docs/stable/duckdb/usage/snapshots) inform the lifetime protocol. These documents describe capabilities; they do not pin a compatible native build.

Before the tracer starts, review/select the shared protocol and specify named fixtures, expected outcomes and platform primitives for its executable checks. The tracer must prove baseline process-lock exclusion, safe publication/rollback, held-reader consistency, exact raw observations and types, WAL/packaging and clean shutdown before acceptance. Story 2.2 extends this with concurrent duplicate races and interrupted/lost-acknowledgement recovery; stories 2.7-2.9 verify identity-preserving regeneration, restore and physical cleanup with active work. Platform acceptance must distinguish process termination from power-loss durability and verify the original-promotion/catalog durability guarantees. These are implementation completion checks, not a requirement to implement later stories before the tracer starts. Use isolated disposable fixtures, not live telemetry or historical experiment artifacts. No new experiment was run to produce this proposal.

Remaining choices for the next refinement: finalize raw field/type encoding and any decoder-demonstrated presence needs and SQL-facing names, query enforcement and result/error shapes, compatible dependency/OS pins, filesystem primitive and bounded-wait values, and named fixtures/budgets. Backup representation, explicit deletion controls and later entity schemas remain with their owning stories. This proposal does not remove their existing `unknown` gates or mark story 2.1 ready to build.
