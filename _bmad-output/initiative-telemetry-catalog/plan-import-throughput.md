---
title: Fast, bounded telemetry ingestion
type: feature
status: built
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 1
route: full
route_source: auto
created: 2026-11-13
baseline_revision: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
risk: high
context:
  - AGENTS.md
  - _bmad-output/initiative-telemetry-catalog/research-import-throughput/research-import-throughput.md
  - _bmad-output/initiative-telemetry-catalog/research-import-throughput/implementation-evidence.md
---

# Fast, bounded telemetry ingestion

## Approval and execution

The user approved implementation on 2026-11-13 and delegated selection of the three-log benchmark corpus. Existing working-tree usability and diagnostics changes are retained. Phase 1 remains a mandatory measured decision gate before production format changes; benchmark work uses disposable libraries.

Selected WPILog corpus: MAREA Q48 (1,507,328 bytes), MAREA Q5 (39,403,520 bytes), and MABOS Q69 (42,762,240 bytes). The small adjacent Q48 rio Hoot file (81,920 bytes) is a screening case. Paths, SHA-256 hashes, and selection limits are recorded in [the corpus manifest](research-import-throughput/corpus-manifest.json). This is a selected comparison corpus, not the unidentified original three logs behind the reported 1,200 seconds.

## Code map

- `src/core/import.rs`: `prepare_fields`, `write_telemetry`, `flush_field`; retain decoder/control sequencing and publication checks.
- `src/core/import/regenerate.rs`: existing durable field binding and source replacement transaction; adapt only after the writer decision.
- `src/core/storage.rs`: schema validation/initialization and discovery; schema-2 discovery cannot rely on physical `f_*` columns.
- `src/core/query.rs`: `Library::snapshot` currently creates every robot view; lazy compatibility setup belongs in `Snapshot::execute` after SQL validation, including held-reader calls.
- `examples/import_benchmark.rs` and `examples/import_benchmark/`: isolated writer and compatibility prototypes, not application performance claims.
- `examples/import_application_benchmark.rs`: actual core import and desktop-shared review/execution timings, without GUI rendering.
- `tests/common/throughput_fixture.rs`: small mixed-type, lifecycle and schema-growth fixture.
- `scripts/benchmark-import.ps1`: sequential isolated processes with runtime/input fingerprints and peak working set.

## Recommendation

Selected after phase-1 evidence: replace per-field sparse writes with **bounded Arrow batches into one constant-width typed-payload observation table per robot**. Keep robot/source/field/lifecycle identities in data and metadata, rather than allocating a new physical column for every source field. Preserve every observation, original timestamp and sequence. Do not coalesce timestamps, infer equivalent fields, convert all values to doubles, or remove durability checks to achieve a faster number.

The proposed row is:

```text
source_id | field_id | source_sequence | source_time_us | eleven nullable typed value columns
```

The 15-column table has four identity/order columns and eleven typed value columns: BOOLEAN, BIGINT, FLOAT, DOUBLE, VARCHAR, BLOB, and the five currently supported LIST types. Exactly one value column is populated per observation. JSON remains its current string representation; custom types remain original BLOB bytes. Fields and their lifecycles remain independent catalog rows. The number of physical columns no longer grows with log count. Use the prototype's explicit type mapping, not an untyped universal value.

Use the pinned Rust Arrow Appender API, allowing DuckLake to manage output files. Five-run same-layout measurements favored Arrow over direct durable Parquet, so do not add a second production Parquet path. Bigdata's transferable lesson is whole-source columnar publication. [Research](research-import-throughput/research-import-throughput.md) and [implementation evidence](research-import-throughput/implementation-evidence.md).

The phase-1 actual-raw-query gate passed all ten cases for Q48 and Hoot using complete compatibility views with the application's source/recording joins. Worst median ratios were 1.086 and 1.042. Earlier failures compared unjoined physical tables to compatibility views and remain recorded as microbenchmark limitations. Do not implement query-specific column pruning, an AST field-retention engine, or a small/large threshold: they are unnecessary for the measured application contract. Keep the original 25% acceptance target; no user-approved relaxation is required.

## Why both changes are necessary

Batching removes repeated per-field engine work and tiny files. A fixed physical schema removes the second multiplier: tables becoming wider on every import. A single wide Arrow appender is a useful schema-1 baseline/possible short-term bridge, but it is not the finished solution. Simply increasing the 8,192-row threshold, changing `append_row` to `append_rows`, raising inlining, running more import writers, or compacting afterward does not address both causes.

Phase 1 selected the layout. Production allocation, migration/lifecycle, query, growth and application end-to-end checks subsequently passed; see the final verification below and implementation evidence. Prototype timings remain separately labelled.

## 1. Establish the benchmark and prove the candidate

Measured refinement (2026-11-13): the initial ten-populated-type-table Q48 prototype passed exactness and wrote in 0.2173 s including DDL/commit, but its compact compatibility view failed the query gate (filtered projection 1.36x, source projection 2.91x, count-all 4.48x versus the current per-field layout). Before selecting a production format, also test one constant 15-column typed-payload table: four identity/order columns plus eleven nullable typed value columns. Each observation populates exactly its declared type column; field identity remains data. This removes cross-table UNION work while retaining constant physical width. Compare Arrow and durable Parquet for that same layout. No acceptance threshold is relaxed; subsequent writer/schema/migration tasks must follow the measured winning layout, if any.

**Files:** add `examples/import_benchmark.rs`, `scripts/benchmark-import.ps1`, and focused synthetic fixtures under `tests/common/`; preserve the exploratory scripts/results under `research-import-throughput/` as historical evidence.

Build once in release mode. Run sequentially, with explicit temporary libraries and fixed runtime hashes. Capture process wall time and peak working set, phase time, observations/s, bytes, field count, physical schema width, file count/size, catalog size, snapshot/open latency and projected-query latency. Time both core import and desktop review-to-completion. Do not include compilation or verification in timed ingestion.

Compare identical decoded observations through: current writer; one source-wide Arrow appender; type-grouped narrow Arrow appenders; and narrow typed Parquet with one bulk registration call per populated type table, all in one source transaction. Arrow-versus-Parquet comparisons must use identical layouts; the exploratory wide-Parquet case remains a separately labelled comparator. Enable `duckdb/appender-arrow` without changing the pinned engine version. Use a 2,048/8,192-row and 16/64 MiB batch sweep, not an unbounded search. Direct C FFI is reserved for a measured Arrow-conversion bottleneck.

Fixtures: exact integers above 2^53, both floating widths including NaN/infinities/signed zero, strings, all supported arrays including empty arrays, BLOB/schema bytes, reused entry IDs, renamed fields, repeated/equal timestamps and Hoot collisions. Add many low-frequency fields, one hot field, and large variable-length values. Real screening uses the existing small Q48 WPILog and small Hoot fixture. Repeated-import tests must use distinct contents so duplicate skipping cannot masquerade as throughput. Exercise fresh and prepopulated catalogs at 1, 10 and 50 source schemas; start with small synthetic logs.

One warm-up and five timed runs per selected case, alternating candidate order. Report median and worst observed time; distinguish warm-cache from separately measured cold-start behavior. Only then run the identified three-match-log corpus once as a bounded smoke comparison and retain its manifest/hash/byte counts. The user's approximate 1,200-second observation is context, not the controlled baseline.

**Decision gate:** select the bounded Arrow layout if exactness passes and it meets the targets below without materially regressing projected queries. Prefer direct Parquet registration only if it improves end-to-end median or peak memory by at least 20% over Arrow on the same typed corpus and passes ownership/type/rollback tests. The selected fixed-payload Arrow layout passed the prototype gate on the application raw-query contract. Continue to production integration; do not treat prototype results as completion of the release gates.

## 2. Implement one bounded observation writer

**Files:** new `src/core/import/observations.rs`; update `src/core/import.rs`, `src/core/import/regenerate.rs`, `Cargo.toml` and `src/diagnostics.rs`.

Introduce bounded observation batches shared by WPILog, Hoot and regeneration. Preserve decoder order explicitly in source sequence; controls retain their original separate record sequence/payload. Each batch fills the matching typed payload column and leaves the other ten NULL. Limit application-owned writer memory to 64 MiB, accounting for allocated builder capacities, offsets/validity, finished batches and queued values—not just populated payload bytes. Reserve up to one additional 64 MiB conversion batch while Arrow and DuckDB chunks coexist. Flush before admitting an oversized observation; permit at most two temporary copies of that one observation and record this exception. Release owned decoded values after Arrow construction and before native conversion where possible. Validate array/binary ownership and actual allocation accounting. Do not maintain one buffer or appender per field. Test budget/oversize behavior using smaller injectable test limits rather than repeatedly allocating huge logs.

Keep one telemetry appender on the connection's owning thread, plus the existing separate controls appender. Check cancellation between decode/batch operations; explicitly check final flush errors before commit. One source remains one transaction regardless of batch count. Emit real decoding/writing/publication counts and buffered-byte/file metrics without per-record logging.

Retain existing raw-reader validation and initial preparation until profiling shows it matters. Whole-file decoder buffers and native appender/engine allocations are outside the application-owned writer budget; measure them separately and include them in peak process working set. If they prevent the whole-process target, implement a bounded reader/mapping strategy as part of this phase rather than calling the writer cap a total-memory guarantee. Batch field-registry metadata insertion; avoid per-field telemetry DDL.

## 3. Add schema 2 and preserve query behavior

**Files:** `src/core/storage.rs`, `src/core/query.rs`, `src/core/import/observations.rs`, `src/desktop/model.rs`; update schema/discovery tests.

Create one payload table per robot with the constant 15-column layout. Preserve existing catalog field IDs and logical `f_<id>` aliases; add an explicit storage-layout discriminator/version so readers never infer layout from table accidents. Missing/unsupported type mappings fail before publication.

Provide a schema-aware raw-query adapter. Existing `memory.raw.robot_<id>` projections, `_hs_*` attribution, values, row multiplicity and ordering-by-source-sequence must continue to work. Generate CASE expressions over field identity and the appropriate typed payload column, with the existing source/recording attribution joins; never aggregate timestamps or forward-fill. `SELECT f_x` must still return NULL rows for observations of other fields; only a user predicate such as `WHERE f_x IS NOT NULL` permits that pruning. Do not construct wide views eagerly for catalog-only snapshots. Create only requested robot compatibility views; this avoids unrelated startup work but does not eliminate that robot view's binding cost. Keep a direct typed-observation API distinct from compatibility SQL. Do not add a general SQL-rewriting engine.

The scoped-view and threshold experiments remain benchmark evidence only. The fair raw-attribution comparison passed without them. Measure field-catalog lookup and view creation in production cold-query latency; the complete Q48 payload view cost 56.2 ms to create versus 10.8 ms for the prototype old view.

Benchmark binding as well as execution. A compatibility view that reconstructs every known field for every catalog refresh would recreate the problem. Test `SELECT f_x`, `WHERE f_x IS NOT NULL`, `count(*)`, `count(f_x)`, NULL predicates, mixed-type projections and windows, alongside direct source/field/time scans. Raw compatibility, direct narrow access, cross-session queries and full raw scans have separate acceptance measurements. Friendly user-facing names remain the epic-3 query-design task; storage improvement does not depend on finishing it.

## 4. Migration, regeneration and lifecycle integration

Implementation audit: do not invoke public `initialize()` or `regenerate()` unchanged for migration: the former creates a new library ID/schema 1, and the latter increments source revisions, publication tokens and library sequence. Extract internal binding/rebuild helpers instead. Capture the origin transaction while holding lifecycle then writer locks; release only the writer after the read snapshot is established. On resume, revalidate both the origin manifest and checkpointed destination tuples. Existing backup staging deletes itself on failure and is unsuitable for resumable migration. Prefer the final destination with an incomplete marker rejected by ordinary readers/writers; otherwise account for absolute current/historical DuckLake paths when relocating.

**Files:** new `src/core/migration.rs`; `src/core/mod.rs`, `src/cli.rs`, `src/core/import/regenerate.rs`, `src/core/backup.rs`, `src/core/maintenance.rs`, `src/core/storage.rs`; focused migration/lifecycle tests.

Support schema-1 libraries read-only during transition and expose an explicit CLI migration to a **new destination library**. Do not silently upgrade the user's live catalog. Keep the old library and originals unchanged. Preserve library/robot/session/recording/source/field identities, metadata, provenance, controls and recorded revisions. Capture a coherent origin snapshot under the existing lifecycle/writer coordination, and retain that read snapshot plus lifecycle protection throughout migration. Persist a migration manifest containing library ID, modified sequence, source revisions/publication tokens, original hashes, field bindings and runtime fingerprints. The result represents this captured snapshot, not concurrent later edits.

Copy retained originals safely and rebuild derived rows using the pinned decoders bound to durable field identities, comparing with that old logical observation stream before publishing each source. Resume only verified destination sources when the origin still matches the manifest; otherwise refuse resume and require a fresh destination rather than combining snapshots. Incomplete destinations are not advertised as finished libraries.

Migrate with exact canonical tuples `(source, field/lifecycle, sequence, time, typed value)` and multiplicity, not just row counts/XOR hashes. Unsupported old decoder versions, corrupt originals, ambiguous old rows or mismatched values stop with the original library intact. At completion, validate all inventories and write the destination completion marker atomically. Switching the configured library is a separate explicit action. Older apps must reject schema 2 clearly.

Regeneration deletes/replaces the source's payload rows in the existing transaction and preserves held-reader snapshots. Backup/restore must round-trip schema 2 and stable identities; restoration of schema-1 archives must use the explicit migration path when requested, not silently reinterpret tables. Maintenance continues to protect active work and retained originals. DuckLake owns Parquet output lifecycle; direct registration was not selected.

## 5. Release gates

These are proposed acceptance targets, not claims already achieved:

| Check | Required result on the recorded test machine |
|---|---|
| Exactness | Every small fixture tuple/type/multiplicity matches the decoder and old logical results; original byte hashes unchanged |
| Write throughput | At least 10x faster median telemetry-write phase than current per-field writer on the representative wide fixtures |
| Small real log | Q48 full release import median at most 5 seconds, including retain/hash/catalog/commit; desktop checking measured separately and included in UI total |
| Reported three-log problem | At least 10x improvement against a newly measured identical-corpus baseline; target at most 120 seconds total if the original corpus is available |
| Schema growth | Physical columns and type-table count remain constant as repeated source schemas are imported; warmed import-50 median at most 25% slower than import-1 for equal-sized synthetic sources |
| Memory | Application-owned writer plus conversion reserves stay within 128 MiB, except at most two copies of one oversized observation; selected real smoke corpus peak process working set below 1 GiB including decoder/native allocations |
| Query responsiveness | Projected single/cross-source query medians at most 25% above baseline; catalog-only snapshot/startup does not build giant raw views; report full-scan costs separately |
| Files | Telemetry output file count scales with batch/file-size policy, not field count; Q48 small-case telemetry has at most one data file unless an engine threshold is documented; report catalog metadata files separately |
| Recovery | Cancel/kill before write, mid-batch, after flush, before commit and after commit/before acknowledgement; retry publishes each source exactly once, preserves existing reader snapshots and handles disk-full safely |
| Compatibility | Raw query, regeneration, backup/restore, migration resume and maintenance acceptance pass for schema1/2 boundaries |

Use focused short tests first: existing catalog, Hoot, concurrency, regeneration, batch-review and progress suites plus new typed-batch and migration tests. Enable the private small-log oracles deliberately; do not repeatedly run huge private recordings while iterating. Record benchmark regressions as failed release gates, not accepted limitations in a completed performance story. No fixed end-to-end speed claim is made until the real implementation passes.

## Deliverables and sequencing

Completed review-loop refinement: durable raw-column ordering was added without reverting the verified writer or unrelated working-tree changes. Native builds, tests and measurements ran sequentially. The final release gates passed and artifacts are retained in the evidence directory.

Add `catalog.raw_columns(field_id VARCHAR, robot_id VARCHAR, ordinal BIGINT)`, leaving the existing nine-column fields registry and fifteen-column telemetry schema unchanged. In each fresh source transaction, append ordering rows using one per-robot maximum query and a batched appender in field lifecycle order. Regeneration preserves the map. Lazy raw views order by this map and reject missing/duplicate bindings. Migration derives the map from schema-1 `information_schema.columns.ordinal_position` matched to field column names, preserving existing physical field order; compare the destination map to that derived expectation on resume rather than repairing changes. Exclude this derived schema-2-only table from the generic source metadata equality check. Backup/restore round-trips it and schema-2 validation requires exactly one matching entry per field, correct robot bindings, nonnegative unique per-robot ordinals and no extras. Schema-1 restore must not require the new table. Verify multi-source reverse-ID-order imports, append-only star columns, regeneration stability, migration star columns/rows, archive round trip and tampered resume. All native tests and release builds must be coordinated with the existing implementation lead and root.

Production implementation handoff: phase 1 is complete and the fixed-payload Arrow decision above overrides the historical candidate descriptions. The implementation lead may delegate separate query/schema and migration/lifecycle work, coordinating shared core APIs and file ownership. Root retains benchmark/report ownership and is collecting the bounded legacy three-log baseline from a preserved executable; coordinate all Cargo/native test runs with root so they do not overlap timed measurements. Preserve the existing unrelated and earlier usability/diagnostics edits; do not commit or push. Reuse prototype type conversion/exact-oracle lessons, but replace its whole-corpus buffering with the bounded production writer. Keep source-wide atomic publication and every existing failure/cancellation check.

1. Benchmark/prototype evidence and a recorded writer decision.
2. Reviewed narrow writer, schema2 and query compatibility together, behind an explicit format boundary.
3. Migration/lifecycle integration and regression evidence.
4. Optimized desktop/CLI build, before/after corpus report and release acceptance.

Each is reviewable separately, but production rollout waits for all four. Do not spend the main effort tuning progress repaint, changing UUID representations, parallelizing writers or compacting a pathological ingest stream. The measured priorities are batching, constant physical schema, correctness and normal query speed.

## Review Triage Log

| Finding | Verdict | Evidence and route |
|---|---|---|
| Lazy views omit `TABLE raw.robot_ID` | false | Confirmed using the preserved old release CLI: top-level `TABLE` is rejected by the parser; nested `TABLE raw.robot_ID` fails because `USE lake` has no raw schema; nested canonical `TABLE memory.raw.robot_ID` is rejected at the third identifier. This is not a new lazy-view regression. |
| Raw field columns reorder across migration/import | medium | Schema 1 exposes physical insertion order, but schema 2 sorts by random source IDs. Desktop-generated `SELECT *` exposes this change. Route: bad_plan; preserve durable raw field order, captured from the old physical schema for migration and appended for new imports. |
| Production release measurements outstanding | false | At review time, evidence correctly labelled these checks outstanding and no completed release was claimed. The final production measurements subsequently passed; see Final verification. |
| Second Quick review: backup fixture omits raw ordering entry | medium | Confirmed the supplied diff inserted a field without its required map row. Route: patch. The implementation agent added the matching ordering row; the focused native rerun passed. No other findings were reported in this review. |

## Plan Change Log

- 2026-11-13, review loop 1: preserve raw field column order. The full compatibility contract includes the column order of `SELECT *`, not only named projections. Add durable ordering metadata, preserve it through regeneration and archive recovery, derive migration order from schema-1 physical columns, and append new imported fields. KEEP bounded typed batches, constant telemetry width, lazy full views, exact source identities, migration safety checks and all verified behavior. Re-derive only the affected ordering integration; preserve unrelated working-tree edits and the tested implementation.


## Final verification

- 165 unique tests passed across coordinated targeted runs, including exact mixed values, private small Hoot, legacy/current schema boundaries, migration/resume, archives, regeneration, raw column order and five process-kill publication windows. Final affected backup/recovery/oracle reruns passed after the ordering refinement.
- Optimized desktop/CLI and application import/query benchmark executables built successfully. `cargo fmt --all -- --check` and `git diff --check` passed. Two fresh Quick reviews completed; verified findings were corrected and covered by focused reruns.
- Q48 full import median: 14.1069 to 0.8313 s. Writer-plus-flush median: 11.4024 to 0.0442 s. Three selected logs: 7.0386 s import, 8.8454 s whole process, 2,994,074 observations, 232.2 MiB peak. The identical old process exceeded 190.377 s, establishing more than 21.5x whole-process improvement.
- Fifty-source application growth retained one 15-column telemetry table; first/last medians 0.8498/0.9952 s (17.1% growth). Q48 produced one telemetry data file; catalog files are reported separately.
- All 18 application query cases (including wide previews) passed exact column/row comparisons and the original 25% median-regression limit. The later user preference prioritizes imports and permits small queries under 100 ms; no relaxation was needed.
- Real Q48 migration completed with exact verification in 39.024 s. Archive restore/regeneration retained 27,643 observations; the old reader rejected schema 2. All four original file hashes were unchanged.
- Known limits are recorded rather than hidden: tiny Hoot full import rose 0.7777 to 1.1040 s despite faster writes; migration verification is per-field; wide Q48 preview is 339.8 ms; no GUI-rendering timing or unidentified original-corpus claim. Name-based queries remain future epic-3 work.

See [implementation evidence](research-import-throughput/implementation-evidence.md) and [machine-readable production summary](research-import-throughput/runs/production-summary.json). No commit, push, deployment, live-library migration or active-library switch was performed.
