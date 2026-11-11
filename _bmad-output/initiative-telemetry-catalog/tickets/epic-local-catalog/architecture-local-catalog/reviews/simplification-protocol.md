# Protocol simplification review

Reviewed 2026-11-11. Scope: proposal complexity against accepted LC-4/5/8/9/10 and parent AD-8/12, current primary documentation, and the relevant `../bigdata` experiment implementation. No runtime tests or production artifacts changed.

The transaction, source identity, staging and reader protections are justified. The generic operation framework and event-shaped metadata are not yet justified for this local application. Keep failure safety while reducing the number of independently persisted states.

## Keep

| Mechanism | Why it earns its cost |
| --- | --- |
| One atomic DuckLake transaction for source record, telemetry and related metadata | It removes a real split-publication failure. DuckLake already supplies atomic data/DDL changes and snapshot isolation; do not build a second application transaction log for the same database changes. [Transactions](https://ducklake.select/docs/stable/duckdb/advanced_features/transactions). |
| Serialized final check-and-publish | DuckLake lacks enforced unique/foreign keys. Source-content uniqueness and relationship validation must be checked under one application writer boundary, not merely checked before decoding. [Constraints](https://ducklake.select/docs/stable/duckdb/advanced_features/constraints). |
| Immutable managed original made durable before its catalog reference commits | Original bytes are outside the DuckLake transaction. A crash can safely leave an unreferenced object; a successful catalog commit must not reference a partially copied original. Platform flush semantics need verification. |
| Writer lock plus lifecycle shared/exclusive lock | A single exclusive lock for every query would break useful concurrent readers/imports. These two locks have distinct jobs. The shared lifecycle lock lets normal work coexist; exclusive lifecycle access permits safe cleanup without a reader registry, heartbeat or lease service. |
| Query transaction spanning schema binding and result consumption | It is the existing starting-view requirement, not extra durable metadata. Close it on cancellation/iterator abandonment. |
| Explicit uncertain outcome while the catalog cannot be reconciled | A failed process/output operation is not proof that publication rolled back. Preserve the distinction without demanding a generic operation service. |

The lifecycle lock is especially justified by the current cleanup API: orphan cleanup excludes open-transaction files only within the same DuckDB instance. Desktop and CLI are different processes. The docs also explicitly defer obsolete-file removal because active queries may still need them. Application-wide exclusion is a simple way to meet the accepted lifetime guarantee. [DuckLake cleanup](https://ducklake.select/docs/stable/duckdb/maintenance/cleanup_of_files).

SQLite WAL already permits readers alongside its single writer; the application writer lock is for logical invariants, not a replacement WAL implementation. Keep bounded busy handling and avoid manually checkpointing on every operation. Same-host local-filesystem scope is warranted by WAL's shared-memory requirement. [SQLite WAL](https://sqlite.org/wal.html).

## Simplify or remove from the opening contract

| Current proposal | Smaller sufficient form | Consequence |
| --- | --- | --- |
| Publication table with operation ID, source ID, generation ID, request fingerprint and outcome, separate from source record | Make the committed source record the import publication marker: stable source ID, robot/content identity, retained path, decoder version and metadata revision. Add a last-operation token only where exact retry of a specific update requires it. | One catalog fact answers whether a file is imported. Do not retain a second complete ledger without a consumer. |
| Persistent batch request, child-operation IDs, request fingerprints and `operation inspect` for every import | Retry the supplied files using accepted robot+content duplicate semantics under the writer lock. Return committed source ID in per-file results. Keep the pending batch in the current interaction; persist it only if crash-resuming that exact batch is actually required. | A repeated import may report `duplicate_skipped` instead of reproducing the original `imported` response. Both mean the complete source is available. That is sufficient for the accepted retry behavior. |
| Durable operation manifest with decoder/schema fingerprint and expected staged outputs | Use an isolated attempt directory and minimum ownership/path information needed to clean abandoned work. If preparation is interrupted, restart decoding. Do not promise resumable partial decoding. | Some CPU work repeats after a crash; there is no extra recoverable job state machine. Keep a small sidecar only if the chosen filesystem protocol cannot safely classify unreferenced managed objects without it. |
| Per-row generation UUID plus source-generation/publication entities | Keep current source metadata revision and atomically replace all rows for that source. DuckLake snapshots retain old versions for existing readers. | Regeneration needs an expected source revision, not a generation field on every raw sample. A generation can remain internal if required by the physical implementation, but need not become public SQL/API provenance. |
| UUID for every revision and change plus previous/new revision and operation graph | Stable UUID entity IDs; integer entity revision; local monotonic modified sequence; retained deletion marker on deleted entities. | Meets local stale-edit rejection and internal change tracking without implementing event sourcing. Do not use timestamps alone for ordering or promise that local counters already solve remote conflict resolution. |
| General per-mutation request fingerprint | Validate explicit operation fields and expected revision. If an operation token is exposed, bind that token to a narrow canonical request; do not require fingerprint infrastructure for every command. | Prevents token misuse where needed without forcing imports, practice edits and future knowledge saves into an identical job protocol. |

Removing operation fingerprints is safe only together with removing the promise to replay exact historical command outcomes. If a stored last-operation token has been superseded, report/reconcile current source state or reject a stale expected revision; never claim to know an old operation's result from the newest record. A generic externally retryable non-idempotent command may later justify a durable idempotency ledger. There is no such requirement for ordinary content-deduplicated import today.

Stable entity identities and internal change tracking are approved first-release requirements. Do not remove those outright. The simplification is their representation: current entity version plus change sequence/tombstone, rather than a universal event log with UUIDs for every relationship. Full merge histories, remote operation replay and transport IDs belong to epic 6 refinement.

## What bigdata actually proves

The [handoff](../../../../../../../bigdata/docs/parquet-ducklake-agent-handoff.txt) reports held-reader success with WAL and deterministic crash/retry experiments. Its journaled experiment used two durable stores: a DuckLake `ingest_commits` marker and a separate application SQLite `journal`/`captures` database. On retry it repaired application metadata after finding the DuckLake marker.

Inspect [the actual harness](../../../../../../../bigdata/bench/experiments/storage_concurrency_recovery.py), especially lines 92-135: the durable intent precedes a DuckLake transaction; `ingest_commits` is inserted with data; the separate SQLite metadata commits afterward. This explains why a journal was useful there. Hawk Scope has since selected related application records in the same DuckLake transaction, eliminating that second commit/repair leg. Reusing the lesson—atomic source marker and reconciliation—is justified; reproducing the dual-store journal machinery is not.

The experiments do not establish power-loss-safe flush ordering or production multi-platform behavior. That qualification should remain, but it need not grow into a distributed recovery service.

## Minimal backup path

Choose a quiescent, manually invoked backup first: take the lifecycle exclusive lock, stop all writes/compaction/cleanup, and capture the catalog, retained originals and all data files needed by that catalog. A validated SQLite backup/copy mechanism must include committed WAL contents; copying only the live main database file is insufficient. Restore separately and check it before switching libraries. This is simpler than an online backup protocol with protected snapshot leases.

DuckLake explicitly advises pausing writes, compaction and cleanup for manual backups and retaining the referenced files with the catalog. It notes that inlined data may live only in the catalog. [DuckLake backups](https://ducklake.select/docs/stable/duckdb/guides/backups_and_recovery). SQLite offers a supported online backup API, but that only snapshots the SQLite database; it does not by itself coordinate external DuckLake files and originals. [SQLite backup API](https://sqlite.org/backup.html).

The user allowed derived telemetry to be regenerated; they did not require the first backup implementation to omit it. Keep a complete backup initially. A compact logical backup that omits derived files requires export/reconstruction/version-compatibility semantics and should be a later optimization, not an opening-tracer gate. Never omit referenced data files from an otherwise physical catalog backup.

## Recommended minimum protocol

1. Prepare each file in an isolated managed attempt directory: copy, hash and decode. A crash can restart this work.
2. Acquire the writer lock and begin a fresh DuckLake transaction. Check committed source records for robot/content duplicates and validate explicit choices/relationships.
3. Make the immutable retained original durable, then commit its source record and complete telemetry together. No generic batch ledger is required.
4. If acknowledgement is uncertain, close/reconcile the old transaction, then look up the committed robot/content source under writer coordination. An unreadable catalog yields an uncertain outcome, not guessed failure or blind append.
5. Regeneration checks source revision and atomically replaces source rows and revision metadata. Readers use DuckLake snapshots.
6. Run destructive maintenance and the initial backup only with exclusive lifecycle access. Defer them if active work prevents it.

This preserves accepted behavior with roughly one authoritative source record per imported file, one small mutable revision on editable records, and two local locks. All additional durable job/event data needs a named first-release consumer before inclusion.
