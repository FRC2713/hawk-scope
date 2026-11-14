# Implementation evidence

Status: implementation, review and production release checks complete. Optimized local desktop/CLI builds use bounded Arrow batches into one fixed 15-column typed-payload table per robot. No commit, deployment or live-library migration was performed.

The user approved the throughput plan and delegated real-log selection on 2026-11-13. The [corpus manifest](corpus-manifest.json) records three selected WPILogs (83,673,088 bytes total) and the small Hoot screening file. These are not claimed to be the original three logs behind the reported 1,200-second import.

## Final application results

Measurements use the optimized application core, sequential processes and warm input caches. Small-log medians use five timed runs after one warmup. The three-log comparison imports all files into the same library; the old run was stopped before completion, so its speedup is a lower bound. [Machine-readable summary](runs/production-summary.json).

| Check | Old application | New application | Result |
|---|---:|---:|---|
| Q48 full import median | 14.1069 s | 0.8313 s | 16.97x faster; below 5 s |
| Q48 writer plus flush median | 11.4024 s | 0.0442 s | About 258x faster; above 10x target |
| Three-log full process | Exceeded 190.377 s | 8.8454 s | More than 21.5x faster |
| Three-log import intervals only | Incomplete | 7.0386 s | All 2,994,074 observations published |
| Three-log peak process memory | 2,216,251,392 bytes before termination | 243,462,144 bytes (232.2 MiB) | Below 1 GiB |
| Import 1 versus import 50 | — | 0.8498 / 0.9952 s median | 17.1% growth, below 25% target |
| Physical telemetry schema through 50 sources | Growing sparse columns | One table, 15 columns | Constant width |

The first source includes initial table creation; the growth process warmup is excluded. Q48 creates one telemetry Parquet file (306,326 bytes), plus three separate catalog Parquet files for controls, fields and ordering (93,300 bytes combined). SQLite and retained originals are separate. A real Q48 regeneration diagnostic recorded four writer batches, 6,458,210 reserved bytes, 1,515,033 Arrow bytes and no oversized observations; allocation-bound unit tests cover the general byte budget and oversized exception.

Application evidence: [screening](runs/2e0d560cdd2f46adb0b008161df4c0ab/results.jsonl), [three-log corpus](runs/d9975f394b684e768b475169b9cfd1f0/results.jsonl), [50-source growth](runs/1f82a29f2a954f7c965525a2c126478d/results.jsonl), [desktop-shared review/execution](runs/6f792df9033741e59df0003cdb3de64d/results.jsonl). The review backend took 1.7413 s total for Q48, including its 0.3083 s initial review; this excludes GUI rendering.

Identical SQL through the application core passed exact row/column comparisons against migrated libraries. Five timed executions after warmup, alternating library order: Q48 projected-query median ratios were 0.291–0.504; two-source ratios were 0.900–1.036. The all-row two-field scans were 201.2→78.4 ms and 25.8→24.7 ms, respectively. These are projected scans, not full-width exports. The default wide `SELECT * ... LIMIT 100` preview improved from 1,491.1→339.8 ms for Q48 and 47.4→37.1 ms for the small two-source fixture. All measured cases passed the original 25% regression limit. Snapshot and first-query timings are recorded separately, including lazy-view creation. [Q48 queries](runs/production-migration-query/q48-queries.json), [two-source queries](runs/production-migration-query/two-source-queries.json), [Q48 wide preview](runs/production-migration-query/q48-wide-preview.json), [two-source wide preview](runs/production-migration-query/two-source-wide-preview.json).

The user subsequently confirmed that import throughput takes priority and small queries under 100 ms are acceptable. No relaxation was needed for these results. The 581-field Q48 wide preview is a larger operation and remains above 100 ms despite its substantial improvement.

The real Q48 schema-1 library migrated into a new directory in 39.024 s, with all fields/observations verified and identities preserved. Archive restore and regeneration then retained its 27,643 observations. The preserved old executable rejected schema 2 with `unsupported_schema`. All four original input SHA-256 hashes remained unchanged. [Migration](runs/production-migration-query/migration.json), [regeneration](runs/production-migration-query/q48-regenerate.json), [old reader refusal](runs/production-migration-query/old-reader-rejection.json), [original hashes](runs/production-integrity.json).

### Remaining limitations

- The tiny five-field Hoot full import increased from 0.7777 to 1.1040 s, although its writer-plus-flush interval fell from 0.0268 to 0.0135 s. The desktop-shared Hoot review/execution sample was 1.7157 s versus the earlier 1.4669 s sample. Fixed import/catalog work remains worth reducing; this is not a claim that every file became faster.
- Migration performs exact per-field verification and can take considerably longer than fresh imports. It is explicit, resumable and does not alter or automatically replace the origin.
- The selected three-file corpus is not the unidentified original 1,200-second corpus. Direct wpilog-polars conversion below produces different output and is not a like-for-like import comparison.
- Name-based analytical SQL remains future epic-3 work. GUI rendering and manual visual acceptance were not part of these throughput measurements.

## Reproducible harness

- `examples/import_benchmark.rs` compares the existing per-field write pattern, a source-wide Arrow appender, typed narrow Arrow appenders, and typed narrow Parquet registration using identical decoded observations.
- `examples/import_application_benchmark.rs` measures the actual application core import and desktop-shared review/execution APIs. Rendering is excluded.
- `examples/query_application_benchmark.rs` compares identical queries through the application core against schema 1 and a migrated schema 2 library, with exact column/row checks and cold preparation reported separately.
- `scripts/benchmark-import.ps1` captures sequential process timings, peak working set, input/runtime fingerprints, failures, and retained outputs in new temporary libraries.
- `tests/common/throughput_fixture.rs` covers every supported physical type, integers above 2^53, nonfinite/signed-zero floats, empty arrays, binary/schema bytes, entry reuse, exact repeated observations and equal timestamps, hot/cold fields, and a larger string.

Writer prototype timings exclude decode, retained-original handling, setup, and verification. Application import timings include the actual import work; initialization and post-import query checks are separate. Input hashing warms the OS cache before timing. Finished Arrow allocation counters do not include the decoded corpus, index lists, native engine, or Parquet writer; process memory is measured separately.

Synthetic growth cases use different values in separate generated logs. Real-input repetition is explicitly labelled decoded-corpus replication and does not exercise duplicate detection.

## Review corrections before measurement

- Use 32-character VARCHAR identities in the narrow prototype, matching the proposed format.
- Keep the old per-field flush threshold at 8,192 for its baseline.
- Capture file/schema and reopen metrics before compatibility comparator tables are created.
- Treat a compatibility view compared with its own materialization as insufficient proof; require an independent sparse-value oracle.
- Compare median per-sample preparation-plus-execution totals, not a sum of separately computed medians.
- Preserve failed-process JSON and allow a short grace period for application timeout reporting.

## Production verification

The first production integration passed 162 tests across targeted runs: 79 library tests (including desktop), three CLI unit tests, 77 existing integration tests, two recovery tests and one explicitly enabled private Q48 Hoot oracle. Coverage includes bounded allocations, native float bit patterns and signed-zero lists, mixed-type exact observations, held readers, source-wide rollback, schema-1 read-only behavior, migration resume/corruption refusal, archives and regeneration. Five forced-process-termination boundaries passed exactly-once retry checks. `rustfmt --check` and `git diff --check` passed at that checkpoint.

Fresh review found and corrected a positional `SELECT *` compatibility issue: sorting schema-2 fields by random source IDs changed the old physical column order. A durable ordering map now preserves migration and append order. Focused regressions passed for deliberately reversed source IDs and legacy physical order, regeneration/archive stability, malformed maps and altered migration checkpoints. The updated backup, mixed-type oracle and all five process-kill windows passed again. Across the coordinated runs, 165 unique tests passed. A second fresh Quick review found only an incomplete test fixture, corrected and rerun successfully. Both optimized application benchmark targets and desktop/CLI built successfully; final formatting and whitespace checks passed. Production measurements above supersede the historical pending-gate notes below; prototype results remain separately labelled.

## Selected writer

Select fixed-payload Arrow. The actual application raw-query comparison includes identical source/recording joins on both layouts and passes all ten Q48 and Hoot query cases under the original 25% limit. Unjoined microbenchmark regressions remain documented, but do not describe the complete raw-query contract. Do not add query-scoped field pruning or a size threshold to production. Migration, bounded streaming memory accounting, lifecycle and application end-to-end release gates remain outstanding.

Actual raw evidence: [run 3401666fe9ce4cad8c3ec17d4034f651](runs/3401666fe9ce4cad8c3ec17d4034f651/results.jsonl). Q48 ratios 0.500–1.086; worst filtered projection 132.52 ms versus 122.04 ms, count 124.14 ms versus 150.32 ms. Hoot ratios 0.932–1.042. Exact decoded data and attribution checks passed. Cold Q48 view creation was 56.2 ms versus 10.8 ms, which must be included in final application cold-query measurements.

Five-run fixed-payload Q48 writer median: Arrow 0.13638 s DDL/write/commit, Parquet 0.14700 s. Arrow peak process working set 101,052,416 bytes; Parquet 102,617,088 bytes. Hoot medians 0.09646 s Arrow and 0.11189 s Parquet. Direct Parquet does not meet the 20% improvement criterion.

Growth at 1/10/50 distinct synthetic sources retained one physical table and 15 columns. Last-source write medians were 0.00676/0.00621/0.00613 s; reopen medians 0.0822/0.0793/0.0802 s. Peak process working sets approximately 96/100/111 MB. Initial DDL makes source-1 total higher; do not call that a steady-state throughput speedup.

The four bounded row/byte batch combinations passed (five timed samples each); the small fixture did not pressure byte limits. The three selected real logs passed exact checks in separate fresh prototype libraries: Q48 27,643 observations, Q5 1,228,819, Q69 1,737,612. Total DDL/write/commit was 4.96479 s, plus 0.31520 s decode; largest process peak approximately 420 MB. These are not cumulative application-import timings. Corpus artifact: `hawk-import-benchmark-3240feabb17746bab660ff68d78d135c`.

The preserved old application was then run against all three logs in one library. It reached the 180-second limit plus 10-second shutdown grace (190.377 seconds process wall), with peak working set 2,216,251,392 bytes. Read-only catalog inspection after termination found Q48 and Q5 published and Q69 incomplete. This is a censored lower bound, not a measured three-log completion time. [Retained baseline](runs/9d09e1f2ee75440795e39750377e2e70/results.jsonl). Preserved application benchmark SHA-256: `015e913db6aff8c04ea9007463d00c1a4ee0ba780d62bbce1d99cf2342918d69`.

The existing optimized `../wpilog-polars` CLI converted the same three files directly with ZSTD in 0.815/1.368/1.483 seconds (3.666 seconds total, individual runs). Its timestamp-shaped output is different from exact observation storage, so this is a decoder/export comparison, not a like-for-like catalog import speedup. [CLI measurements and binary hash](runs/wpilog-polars-corpus.json). No datalogtool GUI was launched.

## Initial measured checks

The optimized examples built successfully. A one-run mixed-type smoke passed exact tuple verification for all four candidates (570 observations, 39 fields). Its process peaks were approximately 97–110 MB. These tiny runs are fixed-cost checks, not representative throughput medians.

Actual application core import screening, one warm-input-cache run each:

| Input | Import interval | Telemetry callback intervals | Field creation | Process peak working set |
|---|---:|---:|---:|---:|
| Q48 WPILog, 27,643 observations | 13.5789 s | 10.8012 s | 1.6599 s | 366,411,776 bytes |
| Q48 rio Hoot, 6,551 observations | 1.1495 s | 0.0430 s | 0.0185 s | 62,648,320 bytes |

Q48 decoding callbacks accounted for 0.0033 s; commit accounted for 0.5552 s. Callback intervals include adjacent work and are not CPU profiles. These results reinforce the write/schema priority, but are individual baseline observations, not medians or candidate speedup claims.

Retained baseline run: `C:/Users/wtoth/AppData/Local/Temp/hawk-import-benchmark-82647705c13543b5910a868fc2c7e1d4`. Mixed-type smoke: `C:/Users/wtoth/AppData/Local/Temp/hawk-import-benchmark-c3106ef03e544310a0f041248651273f`.

The first Q48 compatibility experiment reached its 240-second process cap without a correctness error or final timing report. Its harness repeatedly rebound one query per field; this is not evidence of a normal-query latency failure. The verifier is being replaced by equally exact streamed column chunks, and partial phase/query evidence is now retained. Failed experiment: `C:/Users/wtoth/AppData/Local/Temp/hawk-import-benchmark-8634adf1070b46c8a790be75b32fd88c`.

After replacing per-field verification with typed scans and streamed field chunks, the Q48 and Hoot compatibility run completed with exactness passing. Q48 narrow Arrow took 0.0423 s DDL, 0.0770 s write, and 0.0980 s commit (0.2173 s total), producing nine Parquet files totaling 318,921 bytes including benchmark metadata. This is a decoded-observation prototype, not full application import.

The ten-table layout failed query acceptance even with the compact payload view: filtered projection 0.06049 s versus 0.04445 s (1.36x), count-all 0.08793 s versus 0.01961 s (4.48x), source projection 0.42761 s versus 0.14681 s (2.91x). Some other projections passed. The query experiment's 1.465 GB peak includes the separately constructed old-layout comparator and full-scan queries; it is not writer-only memory. Result: reject this layout for production pending the single fixed-payload-table experiment. Successful retry evidence: `C:/Users/wtoth/AppData/Local/Temp/hawk-import-benchmark-7602c2b0f6d24eda9828a6f77b6b75a3`.

Five timed application-core runs after one warmup:

| Input | Median import | Worst import | Median telemetry | Median field creation | Worst process peak |
|---|---:|---:|---:|---:|---:|
| Q48 WPILog | 14.1069 s | 14.3281 s | 11.3979 s | 1.6338 s | 369,278,976 bytes |
| Q48 rio Hoot | 0.7777 s | 0.8396 s | 0.0266 s | 0.0131 s | 64,462,848 bytes |

Baseline evidence: `C:/Users/wtoth/AppData/Local/Temp/hawk-import-benchmark-f40eaa720e064bbbbba256fa1d5951dc`. A separate one-run desktop-shared review/execution check measured Q48 14.6221 s (initial review 0.2210 s, already included) and Hoot 1.4669 s (review 0.2373 s included), in `hawk-import-benchmark-00dc5fc560b5474c9ac545eed2db7cde`. No GUI rendering is included.
