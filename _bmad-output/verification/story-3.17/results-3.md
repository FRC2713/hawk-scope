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

The first check used the short Q48 recording that started after a code restart at 00:19, kept by an earlier import
benchmark: the 1.5 MB AdvantageKit WPILog (27,643 values, 294 epochs) and the 80 KB roboRIO Hoot log (6,551 values, 5
Driver Station signals). An earlier version of this section called them truncated copies; they are complete files. Both
were copied to the scratchpad and imported into one session of a disposable library.

- Automatic alignment refused the Hoot log: the WPILog reference has 293 clock anchors that disagree, and the truncated
  Hoot log has no enable transitions. Its warning is "Conflicting clock anchors".
- The documented cross-source query, with the WPILog as target and the Hoot enable signal, returned 294 rows and no
  values: unknown alignment gives null, as specified. It took 0.98 s.
- A manual alignment could not be applied: candidates need numeric fields in both logs, and this Hoot copy has only
  booleans and text.

So the query ran on real data only on its unknown-alignment path. Values from an aligned real pair, ties between real
devices, and cost on a full Hoot log remain untested.

### Full Q48 recording (2026-11-22, later)

The user supplied the full match: `akit_26-03-15_00-12-14_marea_q48.wpilog` (49.5 MB), the roboRIO Hoot log (1.6 MB) and
the CANivore Hoot log (31.3 MB, 1,489,413 raw frames), all from 00:12. Copies were imported into one session of a new
disposable library, one CLI process per batch under a 4 GiB cap.

- WPILog: 1,268,204 values in 21.9 s, peak 970 MiB, one segment.
- Both Hoot logs in one batch: stopped at the cap (peak 4,098 MiB after 254 s). The roboRIO log was published (544,234
  values); the CANivore log was not. Per AGENTS.md this was not retried.
- The roboRIO log was split into **2,341 segments** (10 to 22,056 values, median 169). `alignment::segments` starts a new
  segment whenever a value's time is earlier than the previous value's in source order. Hoot logs are not stored in
  time order (the CANivore log has 55,731 out-of-order frames, up to 8 s late), so every late frame is treated as a clock
  reset. In the epoch views this restarts last-value filling at every one of those boundaries.
- Which import phase used the memory was not measured. Candidates: decoding, the segment query (which sorts every value
  in the session by source and sequence) and the per-segment alignment work.

## One clock per source file (format 14)

Source state: `1757d02` plus the uncommitted segment removal. Library format 14, SQL contract and generator 4.

| Check | Result |
| --- | --- |
| `cargo test --lib -- --test-threads=4` | 138 passed, 5 failed (old version numbers hard-coded in tests, one consumer oracle); the 5 passed after fixes |
| `cargo test --test integration --no-fail-fast -- --test-threads=4` | 115 passed, 9 failed, 2 ignored (schema 13 hard-coded in the external reader scripts, one late-value oracle); the 9 passed after fixes |
| `cargo test --test isolated --bins -- --test-threads=4` | 23 and 3 passed |
| `python -B -m unittest discover -s tests -p "test_*.py"` | 53 passed |
| `verify-comparisons.ps1`, `verify_reports.py`, `verify_agent_skills.py` on a packaged debug build | all passed |

Peak commit for the Rust suites was 3,472 MiB under the 4 GiB cap. Only `rustfmt` ran after these results.
`verify_readable_delivery.py` needs build provenance and was not run.

The full Q48 match, imported one log per capped process into a new disposable library:

| Log | Values | Import | Peak commit | Before (segments) |
| --- | --- | --- | --- | --- |
| AdvantageKit WPILog | 1,268,204 | 16.0 s | 264 MiB | 21.9 s, 970 MiB |
| roboRIO Hoot | 544,234 | 8.7 s | 200 MiB | with the CANivore log: stopped at 4,098 MiB |
| CANivore Hoot | 37,127,859 | 191.6 s | 532 MiB | (as above) |

Each source has one placement row. Filling now runs across the whole CANivore log: 840,343 epochs, of which 840,334 have
`canivore_RobotEnable` (9 precede its first value). Alignment is still refused: the WPILog reference's 9,853 anchors
differ by up to about 1.2 s, so it is marked "Conflicting clock anchors", which also blocks transition alignment of
the Hoot logs. The documented cross-source query (WPILog target, `canivore_RobotEnable`) returned null for all 9,855
epochs in 11.2 s and 11.8 s whole-process, peak 622 MiB under a 2 GiB cap. An aligned real pair still waits on the
anchor tolerance decision.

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

## Alignment tolerance check on five more matches (2026-11-22)

Q5, Q58, E3, E8 and E11 (WPILog, roboRIO Hoot and CANivore Hoot each) were imported into a disposable library at
`458efc5`, one log per capped process: WPILogs 13–29 s and up to 574 MiB, roboRIO Hoot logs 12–19 s and about 205 MiB,
CANivore Hoot logs 166–352 s and up to 683 MiB. Clock and enable values were exported with one capped query (peak
1,383 MiB under 2 GiB) and analysed offline (`scratchpad/tol/tools/analyze.py`); nothing in the application changed.

WPILog anchors (wall clock minus loop time) only ever run late. With the minimum as the offset:

| Match | Anchors | Median above minimum | Largest above minimum | Drift of 10 s minima after startup |
| --- | --- | --- | --- | --- |
| Q48 | 9,853 | 8.1 ms | 1,263 ms | about 3 ms |
| Q5 | 10,140 | 12.2 ms | 362 ms | 3.9 ms |
| Q58 | 13,100 | 7.3 ms | 1,486 ms | 5.3 ms |
| E3 | 11,868 | 7.8 ms | 1,415 ms | 6.0 ms |
| E8 | 15,964 | 7.8 ms | 2,654 ms | 4.3 ms |
| E11 | 22,442 | 7.2 ms | 1,275 ms | 5.4 ms |

The large values are startup loops (1–8 windows of 10 s). No wall clock step was seen after startup.

Enable events, with same-direction edges merged and reversals dropped within 100 ms, matched against the WPILog's
`/DriverStation/Enabled` within 100 ms:

| Match | Offset (Hoot to WPILog) | Events matched | Largest miss |
| --- | --- | --- | --- |
| Q48 (CANivore, by hand) | 15.843–15.899 s | 4 | about 28 ms |
| Q5 | 33.942 s | 3 (the WPILog has no final disable) | 33 ms |
| Q58 | 15.166 s | 4 | 29 ms |
| E3 | 15.123 s | 4 | 34 ms |
| E8 | 19.518 s | 4 | 29 ms |
| E11 | 15.826 s | 4 | 18 ms |

Each match had exactly one candidate offset. The logger's bus-level `RobotEnable` boolean (source `custom`) gave the
same four events in the roboRIO and CANivore logs to the millisecond, so both Hoot logs share one clock. The per-device
`device_N_robot_enable` strings, which the app reads today, carry extra flips on the roboRIO bus (up to 8 events for 4
real ones); matching still found the right offset, within 1–15 ms of the bus signal. Results were identical at 200 ms;
at 50 ms, E8 matched only 3 of 4 events and its offset moved 17 ms.

## Measured alignment (format 15)

Source state: `458efc5` plus the uncommitted measured-alignment change.

| Check | Result |
| --- | --- |
| `cargo test --lib --no-fail-fast -- --test-threads=4` | 146 passed (includes three new rule tests) |
| `cargo test --test integration --no-fail-fast -- --test-threads=4` | 124 passed, 2 ignored |
| `cargo test --test isolated --bins --no-fail-fast -- --test-threads=4` | 23 and 3 passed |
| `python -B -m unittest discover -s tests -p "test_*.py"` | passed |
| `verify-comparisons.ps1`, `verify_reports.py`, `verify_agent_skills.py` on a packaged debug build | all passed |

Peak commit 3,225 MiB under the 4 GiB cap. Only `rustfmt` ran after the Rust suites.

The five matches were imported again into a new format-15 library through the CLI (WPILogs 13–27 s, up to 576 MiB;
CANivore logs 166–348 s, up to 683 MiB). The application placed all ten Hoot logs by state transitions, with the same
offsets and largest misses as the offline analysis:

| Match | Offset | Residual and uncertainty |
| --- | --- | --- |
| Q5 | 33,942,416 us | 33,116 us |
| Q58 | 15,166,162 us | 29,147 us |
| E3 | 15,122,744 us | 33,553 us |
| E8 | 19,517,951 us | 29,089 us |
| E11 | 15,826,263 us | 18,168 us |

The roboRIO and CANivore logs of each match got the same placement.

Criterion 8 on a real aligned pair: the documented cross-source query on E11 (WPILog target, `canivore_RobotEnable`)
returned a value for 22,435 of 22,443 WPILog epochs (1 precedes the Hoot log's first value and 7 follow its last; corrected 2026-11-23) in 13.9 s and 13.8 s
whole-process, peak 1,247 MiB under a 2 GiB cap. Compared with the WPILog's own `/DriverStation/Enabled` at the same
epoch, the borrowed value differed at 2 epochs, one WPILog loop at each disable, where the CANivore edge lands 18–34 ms
later in session time, inside the measured uncertainty. Ties between real devices were not exercised.

## Equal-time values from two Hoot logs (2026-11-23)

The roboRIO and CANivore Hoot logs are written on one clock and get the same offset.
Unmapped, their shared bus fields (`RobotEnable`, `RobotMode`, `AllianceStation`,
`DS:IsDSAttached`, `DS:IsFMSAttached`) publish under bus-prefixed names, so they never
meet in one column. A signal mapped to both buses does.

E11 in `scratchpad/tol/lib15`, one pass filtered by session and source keys, 2 GiB cap,
peak 1,126 MiB: roboRIO `RobotEnable` at 14,617 session times, CANivore at 14,708; all
14,617 roboRIO times coincide with a CANivore sample and none disagree. Under the old
rule every such time was a tie, so a WPILog row got a value only after one of the 91
CANivore-only times. An earlier attempt filtered by session name, which does not narrow
the telemetry scan, and referenced the result three times; it stopped at the 2 GiB cap
("Out of Memory Error: Allocation failure") and was not retried in that form.

Rule change approved by the user: equal values from several sources at one session time
give that value; different values still give null, without falling back to an earlier
time. `one_clock_sources_agree_or_conflict_at_one_time` covers agreement, a conflict and
a lone later update; the competing-origin tests now use different values.

Checks: `cargo test --test integration -- --test-threads 4` under the 4 GiB cap, 125
passed, 2 ignored, peak 3,084 MiB; `python -m unittest discover -s tests -p "test_*.py"`,
53 passed. The mapped query was not rerun on E11.

Mapped signal on E11 (after commit 0584d79): signal "E11 enabled" in `lib15`, mapped to
the roboRIO and CANivore bus `RobotEnable` fields, queried with the committed
cross-source text for the WPILog target and joined to its own `/DriverStation/Enabled`.
2 GiB cap, 17.9 s, peak 1,211 MiB.

| Rule | WPILog epochs | Filled | Disagree with own Enabled | Empty |
| --- | --- | --- | --- | --- |
| Equal values meet (committed) | 22,443 | 22,435 | 2 (407.084 s, 551.482 s) | 8 |
| Old: any equal-time pair is null | 22,443 | 172 | 0 | 22,271 |

The 8 empty epochs lie outside the Hoot range: 1 before its first value, 7 after its last.
The 2 disagreements are the single loops at each disable, as many as with the CANivore
field alone, inside the 18 ms uncertainty. The old-rule run replaced only the count
condition (18.3 s, peak 1,202 MiB).
