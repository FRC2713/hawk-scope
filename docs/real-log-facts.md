# Real log facts

What real robot logs and real measurements showed, for checking designs against. Each
entry gives its date and source logs. Scripts named here are in the repo unless marked
as not kept. Measurements go stale when the library format or the hardware changes;
rerun them rather than trusting old numbers.

## Log behavior

- **WPILogs never step back in time.** Q5, both Q48 WPILogs and the 2024-W38 practice log
  have no backwards adjacent timestamps and no unknown-entry records. Many values share
  a timestamp, so equal times are normal. (2026-11-11)
- **Hoot logs store frames late.** The full Q48 roboRIO log has 27,467 late values, up to
  1.66 s. The CANivore log has 55,731 of 1,489,413 frames out of order, up to 8 s late.
  (2026-11-22)
- **roboRIO and CANivore Hoot logs of one match share a clock.** Every match checked got
  the same offset for both. (2026-11-22)
- **WPILog clock anchors run late only during startup.** Anchors are wall clock minus
  loop time. Large values appear only in the first 1–8 windows of 10 s; afterwards the
  smallest delay drifts 3–6 ms. No wall-clock step was seen after startup. (2026-11-22)

  | Match | Anchors | Median above minimum | Largest above minimum |
  | --- | --- | --- | --- |
  | Q48 | 9,853 | 8.1 ms | 1,263 ms |
  | Q5 | 10,140 | 12.2 ms | 362 ms |
  | Q58 | 13,100 | 7.3 ms | 1,486 ms |
  | E3 | 11,868 | 7.8 ms | 1,415 ms |
  | E8 | 15,964 | 7.8 ms | 2,654 ms |
  | E11 | 22,442 | 7.2 ms | 1,275 ms |

- **Enable signals.** The bus-level `RobotEnable` boolean is clean. Per-device
  `device_N_robot_enable` strings flip up to 8 times for 4 real events on the roboRIO bus.
  In E11, all 14,617 roboRIO bus `RobotEnable` samples share a microsecond with an equal
  CANivore sample; the CANivore log has 14,708. (2026-11-22, 2026-11-23)
- **Decoder gaps.** All six real Q5 and Q48 Hoot files report recovered incomplete tails
  and unsupported record categories. The short Q48 roboRIO log (80 KB) has only booleans
  and text, so it can't be aligned by hand from numbers. One Q48 header start time
  (1772296966) disagrees with its March filename date. (2026-11-11)
- **Q5 metadata arrives late.** Event and match fields start empty, and MAREA match 5 is
  recorded later; the last EventName is at 113,848,016 µs. The practice log has match 0
  and an empty event name throughout. (2026-11-11)

## Sizes

| Log | Values | Signals |
| --- | --- | --- |
| Q5 WPILog | 1,228,819 | 606 entries |
| Q48 full WPILog | 1,268,204 | 621 entries |
| Q48 short WPILog | 27,643 | 581 entries |
| 2024-W38 practice WPILog | 7,529,124 | 403 entries |
| Q5 CANivore Hoot | 34,470,490 | 1,797 |
| Q5 roboRIO Hoot | 1,271,010 | 229 |
| Q48 00-12-10 CANivore Hoot | 37,127,859 | 1,797 |
| Q48 00-12-10 roboRIO Hoot | 544,234 | 229 |
| Q48 00-19-51 CANivore Hoot | 7,740,243 | 1,797 |
| Q48 00-19-51 roboRIO Hoot | 6,551 | 5 |

Hoot counts are from `hoot-polars info --json --semantic-stats`. (2026-11-11)

## Alignment

Hoot offsets placed by enable transitions, as library format 15 computes them
(2026-11-22). All match the offline analysis to the microsecond.

| Match | Offset (µs) | Largest miss (µs) | Events matched |
| --- | --- | --- | --- |
| Q5 | 33,942,416 | 33,116 | 3 (no final disable in the WPILog) |
| Q58 | 15,166,162 | 29,147 | 4 |
| E3 | 15,122,744 | 33,553 | 4 |
| E8 | 19,517,951 | 29,089 | 4 |
| E11 | 15,826,263 | 18,168 | 4 |

- Q48, by hand: 15.843–15.899 s from 4 events, largest miss about 28 ms.
- Tolerance: identical results at 200 ms. At 50 ms, E8 matched only 3 of 4 events and its
  offset moved 17 ms.
- Cross-source query on E11 (WPILog target): 22,435 of 22,443 epochs get a value. The 8
  empty ones lie outside the Hoot range (1 before, 7 after). It differs from the WPILog's
  own Enabled at 2 epochs, one loop at each disable. 14–18 s, peak 1.2 GiB. (2026-11-23)

The alignment analysis script was not kept; the evidence export took enable and anchor
values with `hawk-scope query`.

## Memory and time

- **DuckDB can exceed its `memory_limit` badly.** Generated SQL with 622 aggregates and
  windows over 11.6 million rows reached 60 GiB committed with `memory_limit` at 3–8 GB,
  hit the 90 GiB commit limit and crashed the machine, leaving 36 GiB of spill files.
  Hence the memory-cap rules in AGENTS.md. (2026-11-21)
- **Filtering `epochs` by session name doesn't narrow the scan;** filter by session or
  source key. A query filtered by name that referenced the view three times failed at a
  2 GiB cap; the key-filtered version peaked at 1.1 GiB. (2026-11-23)
- **Import, format 15, five matches** (one process per log): WPILogs 13–27 s, up to
  576 MiB; roboRIO Hoot 12–19 s, about 205 MiB; CANivore Hoot 166–348 s, up to 683 MiB.
  (2026-11-22)
- **Planning cost** on a synthetic WPILog with 50 epochs (2026-11-22):

  | Published signals | Publish | Three-signal query | Peak |
  | --- | --- | --- | --- |
  | 622 | 1.73 s | 0.74 s | 188 MiB |
  | 1,244 | 2.93 s | 1.35 s | 292 MiB |
  | 2,488 | 5.55 s | 2.85 s | 524 MiB |

- **Ten-match library** (11,600,277 values, 622 signals): opening 0.85 s. Three-signal
  summary over all matches 1.19 s, 207 MiB; over one match (21,520 epochs) 1.21 s,
  464 MiB. 20 ms grid: 1.33 s for the one-pass shape, 3.72 s with `range` and
  `ASOF JOIN`. (2026-11-22)
- **Same library at format 15, three paths against an independent oracle** (2026-11-23).
  Query: per match, epochs, average battery watts and peak drive module 0 velocity from
  `signals`, plus the first 200 `signals` and `epochs` rows of the smallest match.

  | Path | Open | Summary | Peak |
  | --- | --- | --- | --- |
  | App query path (desktop) | 0.76–0.81 s | 1.09–1.19 s | 206 MiB |
  | CLI process | — | 3.6 s whole process | 214 MiB |
  | Separate DuckDB 2.0.0 process, read-only attach | — | 0.86 s | 373 MiB |

  A separately written Python WPILog decoder and oracle, built from the format spec
  without reading the view SQL, matched all three: the 400 rows exactly, epoch counts,
  peaks and null counts exactly, and averages within 1.3e-14 relative (summation
  order). App and CLI averages are bit-identical; the separate process differs in the
  last digits. Weak spot: battery voltage and current are logged at every match's first
  epoch, so null filling is tested only by the velocity, which starts later.
- **SQL parsing costs about 224 times the SQL's size** for operator-dense SQL: 64 KiB took
  272 MiB, 128 KiB 468 MiB, and 256 KiB failed at 866 MiB. Validation costs about 1.2 ms
  per query plus 31 ms to open the parser connection. (2026-11-22)
- **Builds and tests.** Unoptimized DuckDB ran a gate in 95 s against 39 s at opt-level 2.
  The full suite takes about 15 minutes with 4 test threads and peaks around 3.0–3.3 GiB.
  (2026-11-22)
- **Import baseline.** The typed-payload writer imported the Q48 short WPILog in 0.83 s.
  Reproduce with `scripts/benchmark-import.ps1` and
  `examples/import_application_benchmark.rs`. (2026-11-13)

## Fixtures

Private logs that tests and scripts read. Paths are under
`Downloads/2713_logs/Competition/MAREA` unless noted.

| Used by | File | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `HAWK_SCOPE_Q5` | `Q5/akit_26-03-14_16-24-15_marea_q5.wpilog` | 39,403,520 | `9eff30091ad4cdd82b72418699fc4de95541a1dc8dd6e37f9ae81b0a4e08ab10` |
| `HAWK_SCOPE_PRACTICE` | `Practices/2024-W38/Log_24-09-18_14-06-58.wpilog` | 123,059,610 | `931140b63c9af01ed4023d0b5552f20ab0bd1a423e5e6dcde074fd97c33d7dcc` |
| `HAWK_SCOPE_SMALL_HOOT`, `-PrivateHoot` | `Q48/MAREA_Q48_rio_2026-03-15_00-19-51.hoot` | 81,920 | `09b8244865dd4b74f46badcf666cfe6858e4d946b67f313dd3a787e39b77e7a4` |
| `-PrivateWpilog` | `Q48/akit_26-03-15_00-20-15_marea_q48.wpilog` | 1,507,328 | `68ae2814f17eb00c2dc14a2ea0be387c1cf8c4722786fe3de7b9ccd1254f4bc2` |

Other logs used for evidence:

| File | Bytes | SHA-256 |
| --- | --- | --- |
| `Q5/MAREA_Q5_5534B49C46324B532020204A1D0B12FF_2026-03-14_16-24-12.hoot` | 27,459,584 | `a5bac1cf9cc44673ac941dc0ebc700b366ab3cd04d01e618b47f21d7cda31403` |
| `Q5/MAREA_Q5_rio_2026-03-14_16-24-12.hoot` | 3,358,720 | `3c72deafc89b43afccefd32a06c691312f22e280b116239d9952f198a326f3b1` |
| `Q48/akit_26-03-15_00-12-14_marea_q48.wpilog` | 49,512,448 | `7847e9f1ed1f5376b0291b39af5746ed9d2b66ced58cd3efb999b84e4f6b5bcc` |
| `Q48/MAREA_Q48_5534B49C46324B532020204A1D0B12FF_2026-03-15_00-12-10.hoot` | 31,309,824 | `46aa9487ee16f7ea0efa61682bd1a9da092013bbdeb031ca00675ac638d32682` |
| `Q48/MAREA_Q48_5534B49C46324B532020204A1D0B12FF_2026-03-15_00-19-51.hoot` | 4,849,664 | `70356875282a6415adc94bd0bcdd32b344b76b61f69cbcf1489b89039f2cdee6` |
| `Q48/MAREA_Q48_rio_2026-03-15_00-12-10.hoot` | 1,605,632 | `5e5ab7568333509c5952d82bb61fe5cd6eeb9e20887f7780e80f35125f575ed7` |

Q58, E3, E8 and E11 came from `Downloads/2713ReadingLogs/Blue USB`; their hashes were not
recorded.
