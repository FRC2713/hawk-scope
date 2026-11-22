# Story 3.17 runtime test, 2026-11-22

**Result: criterion 1 failed. Work stopped before any product change.**

Source state: `f1dc5c7`, clean tree. Only disposable libraries and a copy of the Parquet were used.

## Engines

| Path | Engine | Extensions | Cap | Peak commit |
| --- | --- | --- | --- | --- |
| App (Rust, `gate_bundled.rs`) | bundled DuckDB v2.0.0 | DuckLake `417a9117f5`, sqlite_scanner `e223dc0149` | 4 GiB | 3,051 MiB including the build |
| External client (`gate_native.py`) | Python DuckDB 2.0.0 | the same packaged files | 1 GiB | 74 MiB |

`gate_bundled.rs` was copied to `tests/epoch_runtime_gate_tmp.rs`, run with
`cargo test --test epoch_runtime_gate_tmp -- --test-threads=1 --nocapture` (1 test executed), then removed.
It reports failures without failing the test, so read the `GATE` lines, not the exit code.

## Criterion 1

| Check | Result |
| --- | --- |
| View and macro publish in one transaction and persist | Pass |
| External call under two attachment names without further setup | **Fail**: needs `USE` |
| The macro reads its own library | **Fail**: silently reads the caller's current library |
| Locked application connection | Pass at the engine. The query checker rejects the macro by name |
| Rollback, held reader, replacement | Pass |
| Backup and restore | Pass when the publisher rebuilds. The archive stores neither object |
| Awkward names | Pass, 10 of 10 |
| Only the requested signal is computed | Pass |
| Source filters reach the scan | Pass: the smallest log read 1 data file, checked on the filled view |
| Parser reads the list argument | Pass to parse, then rejected by the function allowlist |
| Parser reads `ASOF JOIN` | **Fail**: sqlparser 0.62 rejects all four forms tried |

## Failing SQL

With libraries `one` (values from 1) and `two` (values from 5000) attached:

```sql
-- Catalog Error: Table with name "epochs.148" does not exist
SELECT min("/Drive/Speed") FROM two.gate.fill(['/Drive/Speed']);

-- returns 1, which is library one's value, with no error
USE one;
SELECT min("/Drive/Speed") FROM two.gate.fill(['/Drive/Speed']);

-- sql parser error: Expected: MATCH_CONDITION, found: ON
SELECT * FROM g ASOF JOIN signals."148" f ON g.t >= f.source_time_us;
```

The macro body is bound in the caller's catalog. Plain DuckDB does the same without DuckLake
(`gate_native.py`, section 7). A catalog-qualified body works only under that one attachment name.
Views bind in their own catalog in every case tried.

## Finding: the macro may be unnecessary

DuckDB 2.0 removes unused windows. The design assumed it did not, based on DuckDB CLI 1.4.0.
A plain filled view computed 1 of 10 windows for one column and none for `count(*)` in both engines.

`filled_view.py` then tested a plain filled view with value and origin time per signal (1,244 windows
at 622 signals), with segment bounds, through DuckLake on a copy of the ten-match Parquet.
Python DuckDB 2.0.0, 1.5 GiB cap, median of three runs:

| Query at 622 signals | Scope | Time | Peak commit |
| --- | --- | --- | --- |
| Three-signal summary | all ten | 0.579 s | 163 MiB |
| Signal with origin time | all ten | 0.508 s | 160 MiB |
| `count(*)` | all ten | 0.422 s | 157 MiB |
| Three-signal summary | largest | 0.468 s | 304 MiB |
| 50 signals | largest | 1.416 s | 466 MiB |
| One signal sampled at 20 ms | largest | 1.402 s | 300 MiB |
| Three-signal summary | smallest | 0.220 s | 156 MiB |
| `SELECT *` with `LIMIT 100` | smallest | 1.995 s | 481 MiB |
| `SELECT *` with `LIMIT 100`, 200 signals only | largest | 5.283 s | 670 MiB |

- Per-match watts and peaks matched the earlier epoch prototype to at least 13 significant digits.
- A time window on a rarely logged signal returned the carried value on 40 of 40 rows.
- `SELECT *` at 622 signals on the largest log was not run: the estimate, about 1.6 GiB, was over the cap.
- Publishing the two views took 0.43 s at 622 signals.

## Not tested

- The filled view at full width in the app's bundled engine, or through the app's publication and name joins.
- More than one segment per source, mapped signals, and real Hoot and WPILog pairs.
- DuckDB's own parser as a replacement checker. The bundled engine lacks the `json` extension that
  `json_serialize_sql` needs, so those `engine parser` lines in the log are not parser results.
