# Story 3.17 second runtime test, 2026-11-22

**Result: the views and the checker work. Three limits failed as first written. The user settled them the same day (Decisions, at the end), so criterion 1 passes.**

Source state: `f1dc5c7` plus the uncommitted planning amendment. No product code or manifest changed.
`gate2.rs` was copied to `tests/epoch_view_gate_tmp.rs`, built, then removed:

```
cargo test --config 'profile.dev.package.libduckdb-sys.opt-level=2' --features duckdb/json --test epoch_view_gate_tmp --no-run
```

Engine: bundled DuckDB v2.0.0 with the packaged DuckLake and sqlite_scanner. Each step ran in its own process
under an OS memory cap (1.5 to 2 GiB; build 4 GiB, peak 3,036 MiB in 22.5 minutes). `GATE_STEP` selects the step.
Full-width steps used a copy of the ten-match library whose catalog paths were rewritten and checked to reference
only the copy.

## Criterion 1

| Check | Result |
| --- | --- |
| Both views publish in one transaction, persist, and roll back together | Pass |
| External readers under two names without `USE`; each view reads its own library | Pass |
| Locked application connection and application query path | Pass |
| Held reader across replacement | Pass |
| Backup and restore | Pass when the publisher rebuilds |
| Awkward names, misspelling error | Pass |
| Seven-row manifest, reset with repeated timestamps, mapping and alias | Pass |
| Full width: only requested columns computed | Pass, after the view fix below |
| Full width: session filter reaches the scan | Pass, after the view fix below (1 of 61 files for the smallest match) |
| Checker: accepts what the current one does, plus `IGNORE NULLS` and `ASOF JOIN` | Pass on all four corpora, excluding SQL DuckDB itself cannot parse |
| Checker: rejects hostile SQL | Pass on every case tried |
| Criterion 11, 2 s and 500 MiB | Pass at the engine. **Fail through the application query path** |

The small and checker steps executed 118 checks with 0 failures.

## Required view fixes

1. Store the immutable session and source keys with the segment bounds and group on them. Joining names after
   grouping stopped session filters reaching the scan (61 files read instead of 1).
2. Get the practice-session title from a join. The correlated subquery made `count(*)` compute every column.

`gate2-shapes.log` compares the four shapes tried.

## Full width, 622 signals plus origin times

| Query | Scope | Engine time | Peak commit | Application path |
| --- | --- | --- | --- | --- |
| Three-signal summary | all ten | 1.04 s | 192 MiB | **2.62 s**, 214 MiB |
| Signal with origin time | all ten | 0.94 s | 189 MiB | |
| `count(*)` | all ten | 0.97 s | 180 MiB | |
| Three-signal summary | qualification_87 (most epochs) | 1.00 s | 421 MiB | 2.53 s, 475 MiB |
| Three-signal summary | qualification_42 | 0.81 s | 295 MiB | 2.35 s, 317 MiB |
| Three-signal summary | smallest | 0.54 s | 177 MiB | |
| 20 ms sampling | qualification_42 | 1.76 s | 302 MiB | |
| `SELECT *` with `LIMIT 100` | smallest | 2.07 s | 557 MiB | |

- The independent observations query matched value and origin time on all 104,905 epochs for the signal checked.
- Publishing both views took 1.4 s at 622 signals.
- At 10 columns the application path still took 1.55 s for a query the engine runs in 0.14 s, so about 1.5 s is
  opening, attaching and validating the library before the query.

## Open limits

1. **Application path over 2 seconds**, from that 1.5 s of fixed work.
2. **Queries naming many signals.** On qualification_87, `SELECT * ... LIMIT 100` took 486 MiB at 10 signals,
   1,017 MiB at 50 and 303 MiB at 100. `LIMIT` stops at varying points, so this does not scale predictably and
   stepping stopped there. The desktop's whole-session SQL names all 622 signals with `ORDER BY`, so `LIMIT`
   cannot stop it early. That query was not run.
3. **SQL length.** DuckDB's syntax tree was 224 times operator-dense SQL: 272 MiB peak to serialize 64 KiB, so
   about 4 GiB estimated at today's 1 MiB limit (not run). An `IN` list of 256 KiB took 3 s and 169 MiB.
   Whole-session SQL is about 28 KB at 622 signals. The longest recorded query is 27.8 KB.

## Checker requirements found

- `json_serialize_sql` serializes `WITH a AS (DELETE ... RETURNING *) SELECT ...` as one SELECT, so every node,
  class and function must be allowlisted and unknown ones rejected.
- A write inside `WITH` succeeds on a writable catalog on the same connection (`gate2-limits.log`). Read-only
  attachment does not replace the checker.
- The tree nests about three levels per operator, so it must be walked without recursion.
- It needs DuckDB's `json` feature. Validation took 1.2 ms per query, after 31 ms to open the parser connection.

## Debug engine

The identical 10-column query took 4.17 s in the unoptimized bundled engine and 0.49 s in optimized DuckDB
(`gate2-debug.log`, `gate2-shapes.log`). The small gate fell from 95 to 39 seconds with `opt-level = 2`.

## Not tested

- Planning at 1,244 and 2,488 signals, the real publisher, and a real Hoot and WPILog pair.
- The checker wired into the application, or the test suite run against it.
- More than one segment per source at full width.

## Decisions, 2026-11-22

1. The 2 seconds apply to the query. Opening and validating the library is measured separately, again after the
   old views are removed.
2. The desktop's whole-session analytical action is removed. Analytical samples are for chosen signals.
3. The 1 MiB SQL limit stays. The user accepts a worst case near 4 GiB, since such queries are infrequent.

A follow-up stepped the dense case toward 1 MiB under a 4 GiB OS cap (`gate2-limits.log`). 128 KiB validated at
468 MiB. 256 KiB failed with a normal DuckDB out-of-memory error at 866 MiB, from the parser connection's own
256 MB `memory_limit`. Stepping stopped there, so the 4 GiB figure is still an extrapolation, and no larger
parser limit was tested. No resource-exhaustion or application-crash events were logged.
