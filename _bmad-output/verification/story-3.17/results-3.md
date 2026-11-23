# Story 3.17 implementation check, 2026-11-22

Source state: `c2aac39` plus the uncommitted story 3.17 implementation. Every build, suite and query ran under a Windows
Job Object memory cap (4 GiB for builds and suites, 2 GiB for queries).

## Tests

```
cargo test --all-targets --no-fail-fast -- --test-threads=4
```

| Program | Result |
| --- | --- |
| Library unit tests | 143 passed |
| Integration program | 123 passed, 1 failed, 2 ignored |
| Isolated program | 23 passed |
| CLI parser tests | 3 passed |

Wall time 933 s, peak commit 3,296 MiB. The one failure was `Access is denied (os error 5)` in the backup step of
`alignment::overlap_reset_equal_times_and_competing_mapped_origins`, after all of its view assertions passed. The test
passed twice alone (31.9 s and 29.6 s), so it is recorded as a transient file lock, not a fix.

`python -B -m unittest discover -s tests -p test_readable_consumers.py`: 5 passed.

## Criterion 11 on a disposable ten-match library

The ten logs retained in the user's library were copied to the scratchpad and imported into a new library through the
debug CLI, one log per capped process: 11,600,277 values, 622 signals (`epochs` has 630 columns, `signals` 1,252).
Imports took 3.5–21.5 s each and peaked at 1,564 MiB. The live library was only read, to copy the logs.

The measurement program opened the library through `Library::snapshot`, then ran the query through the application path
(`Snapshot::execute`, including the parser checker). Peak commit is the whole process.

| Query | Open and validate | Query | Peak commit |
| --- | --- | --- | --- |
| Three-signal summary, all ten matches | 0.85 s | **1.19 s** | **207 MiB** |
| `count(*)`, all ten | 0.85 s | 1.03 s | 185 MiB |
| One signal's age from its origin time, all ten | 0.86 s | 1.12 s | 206 MiB |
| Three-signal summary, Qualification 87 (21,520 epochs, the most) | 0.84 s | **1.21 s** | **464 MiB** |
| 20 ms grid with `ASOF JOIN`, Qualification 87 | 0.83 s | 5.29 s | 478 MiB |

Each was run twice; the table shows the first run, and the second was within 0.07 s. The summary meets the 2 s and 500 MiB
limits. Opening and validating the library takes about 0.85 s after the old views were removed, against about 1.5 s with
them (results-2.md).

The 20 ms sampling query was 1.76 s in the runtime test with a different grid query. It is not under a limit; see
"20 ms sampling" below for the faster shape.

## Width, 622 to 2,488 signals

A temporary example wrote a synthetic WPILog with N int64 signals, each logged in every one of 50 loops, and imported it
into a new library per width (each in its own process under a 2 GiB cap). With 50 epochs the query time is almost all
binding and planning. Publication time is the app's own `raw_publication_generated` measurement.

| Signals | Publish four views | Three-signal query, 50 epochs | `count(*)`, 50 epochs | Peak commit |
| --- | --- | --- | --- | --- |
| 622 | 1.73 s | 0.74 s | 0.69 s | 188 MiB |
| 1,244 | 2.93 s | 1.35 s | 1.34 s | 292 MiB |
| 2,488 | 5.55 s | 2.85 s | 2.81 s | 524 MiB |

Both grow linearly with the robot's total signal count, about 1.1 ms of planning per signal, even for a query that
names three. At 2,488 signals the planning alone exceeds the 2 s query limit that applies at 622. The old publisher's
time was not measured: its logs had rotated away, and comparing would need a build of the old code.

## 20 ms sampling

On Qualification 87, each reference to `signals` fills it once (about 1.2 s). The earlier grid query read it twice and
took 5.3 s. The guide now gives two shapes:

| Shape | Rows | Query | Peak commit |
| --- | --- | --- | --- |
| Last value per 20 ms bucket that has an epoch, one pass | 21,499 | 1.33 s | 458 MiB |
| `range` grid with `ASOF JOIN`, every grid point | 34,919 | 3.72 s | 459 MiB |

The counts differ because the log has long stretches without epochs; the grid fills them and the buckets skip them.

## Criterion 8 on a real WPILog and Hoot pair

No complete pair exists any more. The team 2713 Qualification 48 logs listed in earlier notes are gone from
Downloads, and the Desktop holds only WPILogs. The only surviving pair is the truncated copy an earlier import benchmark
kept: the first 1.5 MB of the AdvantageKit WPILog (27,643 values, 294 epochs) and the first 80 KB of the roboRIO Hoot log
(6,551 values, 5 Driver Station signals). Both were copied to the scratchpad and imported into one session of a
disposable library.

- Automatic alignment refused the Hoot log: the WPILog reference has 293 clock anchors that disagree, and the truncated
  Hoot log has no enable transitions. Its warning is "Conflicting clock anchors".
- The documented cross-source query, with the WPILog as target and the Hoot enable signal, returned 294 rows and no
  values: unknown alignment gives null, as specified. It took 0.98 s.
- A manual alignment could not be applied: candidates need numeric fields in both logs, and this Hoot copy has only
  booleans and text.

So the query ran on real data only on its unknown-alignment path. Values from an aligned real pair, ties between real
devices, and cost on a full Hoot log remain untested.

## Fixes found by the suite

- Five checks of the old format version (12) outside the constants, in restore, regeneration and repair.
- `overlaps` is a reserved word in DuckDB; the documented cross-source query's step is now `pairs`.
- Writing one segment row per query made a Hoot fixture with 2,734 segments take 97 s to import. Segment rows are now
  appended in one batch after one key lookup.

## Not done

- Publication time against the old publisher, and stepping `SELECT *` (criterion 11). The user chose to skip `SELECT *`.
- An aligned real Hoot and WPILog pair for the cross-source query (criterion 8); see the section above.
- The parser connection's memory-limit error is evidenced by results-2.md, not by a suite test.
- Resolved after this check: `verify-interpretation.ps1` was removed, the handoff docs updated, and the three release
  checkers rewritten; all three pass against a packaged debug build (commit `febc2e4`).
