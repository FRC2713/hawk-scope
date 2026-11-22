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

The 20 ms sampling query was 1.76 s in the runtime test with a different grid query; it is not under a limit and was not
tuned.

## Fixes found by the suite

- Five checks of the old format version (12) outside the constants, in restore, regeneration and repair.
- `overlaps` is a reserved word in DuckDB; the documented cross-source query's step is now `pairs`.
- Writing one segment row per query made a Hoot fixture with 2,734 segments take 97 s to import. Segment rows are now
  appended in one batch after one key lookup.

## Not done

- Planning at 1,244 and 2,488 columns, publication time against the old publisher, and stepping `SELECT *` (criterion 11).
- A real Hoot and WPILog pair for the cross-source query (criterion 8). The fixtures pass; no real pair was run.
- The parser connection's memory-limit error is evidenced by results-2.md, not by a suite test.
- These earlier verification scripts and handoff docs still use the removed columns: `scripts/verify-comparisons.ps1`,
  `scripts/verify-interpretation.ps1`, `scripts/verify_agent_skills.py`, `scripts/verify_reports.py`,
  `docs/catalog-handoff.md`, `docs/external-raw-development.md`, `docs/interpretation-handoff.md`.
