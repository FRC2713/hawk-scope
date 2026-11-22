---
id: 17
type: story
title: "Replace filled signal views with epoch views"
parent: epic-trusted-analysis
covers: [R1, R2, R3, R4, R5, R6, R7, R8]
after: [11]
refined: true
hitl: false
risk: high
---

# Replace filled signal views with epoch views

## Description

Today's `signals` views fill every column for every recorded value, so a two-column query over ten matches takes about 80 seconds. Replace them with an `epochs` view that has one row per timestamp and a `signals` table macro that fills forward only the named columns, each with the time it was logged. Telemetry stays as imported, with no second copy, and sampling stays in the query. The story starts with a small test of the macro in Hawk Scope's own DuckDB and DuckLake. Nothing else is built until that test passes. The first work after it is making the test suite faster (criteria 13–15), so the replacement can be checked without a 40-minute run each time.

The published shape, with metadata columns shortened:

```sql
-- one row per session, source, segment and timestamp; null means not logged at that timestamp
CREATE VIEW epochs."148" AS
SELECT session_key, source_key, segment_id, source_time_us,
       arg_max(value_double, CASE WHEN column_name = '<column>' THEN source_sequence END)
         AS "SystemStats/BatteryVoltage"
       -- one line per signal
FROM <telemetry joined to names and segments>
GROUP BY session_key, source_key, segment_id, source_time_us;

CREATE MACRO signals."148"(wanted) AS TABLE
SELECT session_key, source_key, segment_id, source_time_us,
       last_value(COLUMNS(wanted) IGNORE NULLS) OVER w,
       last_value(CASE WHEN COLUMNS(wanted) IS NOT NULL THEN source_time_us END IGNORE NULLS)
         OVER w AS "\0_origin_time_us"
FROM epochs."148"
WINDOW w AS (PARTITION BY session_key, source_key, segment_id ORDER BY source_time_us
             ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW);

-- what a user writes
SELECT session_key, avg("SystemStats/BatteryVoltage" * "SystemStats/BatteryCurrent") AS roborio_watts
FROM signals."148"(['SystemStats/BatteryVoltage', 'SystemStats/BatteryCurrent'])
GROUP BY session_key;
```

## Requirements

Verify: Pass the runtime test in criterion 1 and record its output. Then compare desktop, CLI and fresh external DuckDB results with an independent expected-row manifest, and record query time and peak memory on a copy of the ten-match library under an OS memory cap.

1. **Runtime test, before anything else** (R5, R8)
   **Given** a disposable DuckLake library with two tiny sources and about 10 signals, using the app's bundled DuckDB and DuckLake under an OS memory cap,
   **When** one transaction publishes the view and the macro,
   **Then** each of these passes, with its SQL, output and engine versions recorded:
   - The macro persists. A fresh read-only DuckDB process can call it under two different attachment names, with no setup beyond loading extensions and attaching.
   - It works on an application query connection with external access disabled and configuration locked.
   - A rollback leaves neither object. A held reader keeps the old definitions after a replacement commits.
   - It survives backup and restore to another directory, either stored or rebuilt by the publisher.
   - Names containing `/`, spaces, quotes, mixed case or the parameter's own name bind to the intended column.
   - The plan for one requested signal computes only that signal's aggregate, value window and origin-time window, and session and source filters reach the scan.
   - The application's SQL parser can read the list argument and an `ASOF JOIN` over the macro.

   **And** if any of these fails, work stops and the failing SQL goes to the user. Creating the macro on each connection is not a fallback, because external readers must work without registration.

2. **One row per epoch** (R4, R6)
   **Given** the two interpretation fixtures,
   **When** `signals` is queried for x and y,
   **Then** it returns exactly these seven rows:

   | Source | Segment | Time (us) | x | y | x origin time | y origin time |
   | --- | --- | --- | --- | --- | --- | --- |
   | A | 0 | 10 | 42 | null | 10 | null |
   | A | 0 | 15 | 42 | 7 | 10 | 15 |
   | A | 0 | 20 | 42 | 8 | 10 | 20 |
   | A | 1 | 2 | null | 9 | null | 2 |
   | A | 1 | 3 | 5 | 9 | 3 | 2 |
   | B | 0 | 10 | null | 11 | null | 10 |
   | B | 0 | 12 | 6 | 11 | 12 | 10 |

   **And** the last value by source sequence wins within a timestamp, while `observations` still returns all eight values.
   **And** a timestamp where none of the requested signals changed still has a row, without needing a `/Timestamp` field.

3. **Clock resets** (R4, R6)
   **Given** a source whose clock goes backward and repeats timestamps from its earlier segment,
   **When** either relation is queried,
   **Then** the segments never share a row and no value carries across the reset.
   **And** segment membership comes from sequence bounds recorded at publication, not from a window over every value at query time.

4. **Filters after filling** (R1, R6)
   **Given** a signal last logged before a requested time range,
   **When** the query filters `signals` by that range,
   **Then** every row in the range has the carried value.
   **And** filling never crosses a session, source or segment.

5. **Column selection** (R1, R7)
   **Given** a list of column names,
   **When** it is passed to `signals`,
   **Then** only those columns and their origin times are filled, and an unknown or misspelled name is an error naming it.
   **And** the application rejects an argument that is not a non-empty list of string literals, because DuckDB treats a plain string such as `'.*'` as a pattern and would fill every column.

6. **Names, mappings and robots** (R2, R3, R7)
   **Given** renamed, aliased, mapped and same-named incompatible fields on two robots,
   **When** their definitions publish,
   **Then** every published name works in both relations with its recorded spelling and type, mapped fields form one signal with the latest value winning by source sequence, and robots and incompatible fields stay separate.

7. **Age and provenance** (R4, R6)
   **Given** any filled value, including one from a mapped field,
   **When** `signals` is queried,
   **Then** `<name>_origin_time_us` is the source time of the observation that supplied it, on the same source clock and segment, and is null exactly when the value is null. A repeated identical value that was logged again moves it forward.
   **And** age is `source_time_us` minus that time, and origin session time is that time plus the segment's offset, or null when alignment is unknown.
   **And** the documented provenance query on `observations` or `raw` returns the contributing field and sequence. The contributing source is the row's own source.

8. **Sampling and other sources** (R4, R6)
   **Given** the documented query patterns,
   **When** a user samples at a chosen interval or joins two aligned sources,
   **Then** the interval can change without republishing. A cross-source value comes only from a strictly earlier time inside the established overlap, and unknown alignment or an equal-time tie gives null.
   **And** the cross-source pattern is tested on a real Hoot and WPILog pair as well as the fixtures. If no pair is available, that is reported as untested.

9. **One publication** (R5, R8)
   **Given** an import, name edit, mapping edit, alignment change, regeneration, restore or repair,
   **When** it commits, fails or is cancelled,
   **Then** the view, macro and discovery are all old or all new, and a held query keeps its starting definitions.
   **And** a missing or damaged macro fails with repair guidance.

10. **Every consumer** (R1, R7, R8)
    **Given** the four readable SQL tasks,
    **When** desktop, CLI, both agent skills and the external-reader guide produce SQL,
    **Then** they use the macro with a column list and explain that averages are per epoch, not per recorded value or per second.
    **And** the query checker accepts published `signals` macros and `ASOF JOIN`, and still rejects every other table function and all writes.

11. **Cost** (R1, R6)
    **Given** a copy of the ten-match library (11.6 million values, 622 columns),
    **When** a three-signal summary runs over all ten matches,
    **Then** it takes under 2 seconds, excluding process startup, and under 500 MiB peak commit.
    **And** planning is recorded at 622, 1,244 and 2,488 columns, publication time is compared with today's, and `SELECT *` on `epochs` is stepped up under the cap until it succeeds or fails with a normal resource error.

12. **Removal and contracts** (R6, R7)
    **Given** the passing replacement,
    **When** the story finishes,
    **Then** the old filled views, the other four per-value origin columns and the compatibility wrappers are gone, with no migration path.
    **And** the interpretation, readable SQL and external DuckLake contracts and the epic's R6, R7 and R8 describe the new behavior.

13. **Optimized DuckDB in development builds** (R5)
    **Given** the passing runtime test and a recorded baseline of suite time, build time and peak memory,
    **When** only the bundled DuckDB package is built with `opt-level = 2` in the dev profile,
    **Then** Hawk Scope's own code still builds unoptimized, DuckDB's assertion setting is unchanged, and one slow test file and then the full suite are timed against the baseline, with the same tests passing.
    **And** the build stays under a 4 GiB OS cap. If it doesn't fit, work stops and the user is asked before the cap changes.

14. **Fewer test programs** (R5)
    **Given** the 23 integration test files, each linked as its own program,
    **When** they are combined into one or two programs,
    **Then** every earlier test is still discovered, can be selected by name and passes, compared by a before-and-after list of test names.
    **And** tests that change process-wide state, or are timing-sensitive cancellation tests, still run in isolation.
    **And** build time, suite time and peak memory are recorded against the previous step.

15. **Shared fixtures** (R5)
    **Given** tests that build identical libraries,
    **When** their setup is shared,
    **Then** only tests that write nothing, including query history, share a live library. A test that writes gets its own copy or its own library.
    **And** tests pass alone, together and in any order, with no assertion removed or weakened, and suite time is recorded against the previous step.

## Boundaries

- Must not change: stored telemetry values, `observations` results, name allocation, alignment evidence rules, read-only validation, limits, cancellation and history.
- The default test thread count stays at 4, and one build job runs at a time.
- No materialized epoch table, default resampling or filled view of every column.
- Plain WPILib and Hoot logs get one row per distinct timestamp. Choosing a grid for them is query logic.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md, Requirements.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, Samples, ordering and continuity; Value origin and staleness; Bounded verification fixtures.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, Published interface; Four task acceptance matrix.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md, Scope; Public interface and dependencies; Publication and update lifecycle.
- rules — AGENTS.md, Heavy commands.

## Notes

- Decision: 2026-11-22 - The user chose import as is, an epoch view for easier queries, a macro that fills selected columns, and a story that begins with a runtime test of that macro.
- Source conflict: interpretation contract, Samples - It requires a row for every recorded value and forbids timestamp-only deduplication. Epochs give one row per timestamp within a segment.
- Source conflict: interpretation contract, Value origin; external DuckLake contract, Acceptance - They keep six per-value origin fields and cross-source carry in the analytical view. This story keeps origin time in the macro and moves the rest to documented queries.
- Decision: 2026-11-22 - Averages are per epoch. The old average repeated a value once for every value logged in that loop, so loops with more changes counted more. On the ten matches, mean roboRIO input current (`SystemStats/BatteryCurrent`) is 0.1–1.8% lower per epoch, and weighting epochs by values logged reproduces the old averages within 0.002%.
- Decision: 2026-11-22 - Cross-source carry leaves the default relation and becomes a documented query. An `aligned` macro may follow if that query is needed often; it is not part of this story.
- Decision: 2026-11-22 - Keep `_origin_time_us` for each requested signal, calculated by the macro. The other four origin columns leave the analytical relation.
- Decision: 2026-11-22 - Store first and last source sequence on each segment. This changes the library format and requires re-importing. Resetting the user's library still needs their confirmation when it happens.
- Decision: 2026-11-22 - Criterion 11's limits are 2 seconds and 500 MiB. They have not yet been measured in the app.
- Decision: 2026-11-22 - 3.12's human acceptance waits for this story. These decisions settle both source conflicts above. The contracts are amended under criterion 12.
- Decision: 2026-11-22 - The user added three test-speed changes to this story: optimized DuckDB in dev builds, combined integration test programs and shared fixtures. Raising the thread count was not added.
- Evidence: 2026-11-22 baseline from a full debug run under a 4 GiB cap: about 40 minutes and 562 MiB peak for 291 tests, after a 5-minute build peaking at 3.4 GiB. 27 tests ran over a minute each. The gain from criteria 13–15 has not been measured.
- Evidence: 2026-11-21/22 prototypes used DuckDB CLI 1.4.0 on a Parquet copy under a 1.5 GiB cap, not the app's DuckDB 2.0 or DuckLake.
  - Three filled signals over ten matches took 0.43 s and 118 MiB without segments, and 0.60 s and 126 MiB with a sequence-bounds join. That join was measured with one segment per source.
  - Adding origin time for two requested signals cost nothing measurable (0.41 s and 119 MiB either way, without segments). It matched the observations on all 104,905 epochs for the signal checked.
  - Finding segments with a window at query time took 0.69 s and 789 MiB for the largest match alone.
  - Planning took 0.07, 0.11 and 0.20 s at 622, 1,244 and 2,488 columns.
  - `SELECT *` on `epochs` took 626 MiB for the largest match. Over all matches it was stopped at 100 columns (538 MiB).
  - The bundled DuckLake extension contains table-macro catalog types. That suggests support but does not prove it.
- Risk: high, because wrong grouping or filling silently changes conclusions. Beyond the criteria, have someone who did not write the SQL check the expected-row manifest and compare a real match with an independent decoder such as bigdata.
