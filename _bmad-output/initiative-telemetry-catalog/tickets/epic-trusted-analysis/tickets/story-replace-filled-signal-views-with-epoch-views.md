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

Today's `signals` views fill every column for every recorded value, so a two-column query over ten matches takes about 80 seconds. Replace them with an `epochs` view that has one row per timestamp and an ordinary `signals` view over it that fills each signal forward and records when it was logged. DuckDB 2.0 computes only the columns a query uses. Telemetry stays as imported, with no second copy, and sampling stays in the query. The story starts with a test of both views and of DuckDB's own SQL parser in Hawk Scope's bundled DuckDB and DuckLake. Nothing else is built until that test passes. The first work after it is making the test suite faster (criteria 13 and 14), so the replacement can be checked without a 40-minute run each time.

The published shape, with metadata columns shortened:

```sql
-- one row per session, source and timestamp; null means not logged at that timestamp
CREATE VIEW epochs."148" AS
SELECT session_key, source_key, source_time_us,
       arg_max(value_double, CASE WHEN column_name = '<column>' THEN source_sequence END)
         AS "SystemStats/BatteryVoltage"
       -- one line per signal
FROM <telemetry joined to fields and to each source's placement row, which stores session_key and source_key>
GROUP BY session_key, source_key, source_time_us;
-- display names and session titles are joined afterwards, without correlated subqueries

CREATE VIEW signals."148" AS
SELECT session_key, source_key, source_time_us,
       last_value("SystemStats/BatteryVoltage" IGNORE NULLS) OVER w AS "SystemStats/BatteryVoltage",
       last_value(CASE WHEN "SystemStats/BatteryVoltage" IS NOT NULL THEN source_time_us END IGNORE NULLS)
         OVER w AS "SystemStats/BatteryVoltage_origin_time_us"
       -- two lines per signal
FROM epochs."148"
WINDOW w AS (PARTITION BY session_key, source_key ORDER BY source_time_us
             ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW);

-- what a user writes
SELECT session_key, avg("SystemStats/BatteryVoltage" * "SystemStats/BatteryCurrent") AS roborio_watts
FROM signals."148"
GROUP BY session_key;
```

## Requirements

Verify: Pass the runtime test in criterion 1 and record its output. Then compare desktop, CLI and fresh external DuckDB results with an independent expected-row manifest, and record query time and peak memory on a copy of the ten-match library under an OS memory cap.

1. **Runtime test, before anything else** (R5, R8)
   **Given** disposable libraries, starting at two tiny sources and about 10 signals and then stepping up to a copy of the ten-match library at full width, using the app's bundled DuckDB and DuckLake under an OS memory cap,
   **When** one transaction publishes both views,
   **Then** each of these passes, with its SQL, output and engine versions recorded:
   - The views persist. A fresh read-only DuckDB process can query them under two different attachment names, with no setup beyond loading extensions and attaching. With two libraries attached, each view reads its own library whichever is current.
   - They work on an application query connection with external access disabled and configuration locked.
   - A rollback leaves neither view. A held reader keeps the old definitions after a replacement commits.
   - They survive backup and restore to another directory, either stored or rebuilt by the publisher.
   - Names containing `/`, spaces, quotes and mixed case bind to the intended column.
   - At full width in the bundled engine, the plan for one requested signal computes only that signal's aggregate and the windows requested for it, session and source filters reach the scan, and criterion 11's limits hold.
   - A checker built on DuckDB's own parser accepts `IGNORE NULLS`, `ASOF JOIN` and the queries the current checker accepts, and rejects writes, multiple statements, unapproved or qualified functions and any syntax node it does not recognize.

   **And** if any of these fails, work stops and the failing SQL goes to the user. Registering anything on each connection is not a fallback, because external readers must work without registration.

2. **One row per epoch** (R4, R6)
   **Given** the two interpretation fixtures,
   **When** `signals` is queried for x and y,
   **Then** it returns exactly these seven rows:

   | Source | Time (us) | x | y | x origin time | y origin time |
   | --- | --- | --- | --- | --- | --- |
   | A | 2 | null | 9 | null | 2 |
   | A | 3 | 5 | 9 | 3 | 2 |
   | A | 10 | 42 | 9 | 10 | 2 |
   | A | 15 | 42 | 7 | 10 | 15 |
   | A | 20 | 42 | 8 | 10 | 20 |
   | B | 10 | null | 11 | null | 10 |
   | B | 12 | 6 | 11 | 12 | 10 |

   **And** the last value by source sequence wins within a timestamp, while `observations` still returns all eight values.
   **And** a timestamp where none of the requested signals changed still has a row, without needing a `/Timestamp` field.

3. **Late values in one clock** (R4, R6)
   **Given** a source whose values are not stored in time order, as Hoot logs store frames late,
   **When** either relation is queried,
   **Then** each value takes its place by source time, filling follows source time, and at equal times the value later in the file wins.
   **And** each source file has one clock and one placement row, never split by file order. The row records the immutable session and source keys, so a session filter reaches the telemetry scan and `count(*)` computes no signal.
   _(Replaced 2026-11-22. The original criterion split a source at every backwards timestamp; see Notes.)_

4. **Filters after filling** (R1, R6)
   **Given** a signal last logged before a requested time range,
   **When** the query filters `signals` by that range,
   **Then** every row in the range has the carried value.
   **And** filling never crosses a session or source.

5. **Column selection** (R1, R7)
   **Given** a query naming some columns of `signals`,
   **When** it runs,
   **Then** only those columns are computed, and an unknown or misspelled name is an error naming it.
   **And** the desktop offers analytical samples only for signals the user picks. The whole-session analytical action is removed, and whole-session raw samples stay.
   **And** generated SQL and examples name only the chosen signals, and the guidance says that cost grows with each signal named, so `SELECT *` or a long column list can exhaust memory even with `LIMIT`.

6. **Names, mappings and robots** (R2, R3, R7)
   **Given** renamed, aliased, mapped and same-named incompatible fields on two robots,
   **When** their definitions publish,
   **Then** every published name works in both relations with its recorded spelling and type, mapped fields form one signal with the latest value winning by source sequence, and robots and incompatible fields stay separate.

7. **Age and provenance** (R4, R6)
   **Given** any filled value, including one from a mapped field,
   **When** `signals` is queried,
   **Then** `<name>_origin_time_us` is the source time of the observation that supplied it, on the same source clock, and is null exactly when the value is null. A repeated identical value that was logged again moves it forward.
   **And** age is `source_time_us` minus that time, and origin session time is that time plus the source's offset, or null when alignment is unknown.
   **And** the documented provenance query on `observations` or `raw` returns the contributing field and sequence. The contributing source is the row's own source.

8. **Sampling and other sources** (R4, R6)
   **Given** the documented query patterns,
   **When** a user samples at a chosen interval or joins two aligned sources,
   **Then** the interval can change without republishing. A cross-source value comes only from a strictly earlier time inside the established overlap. Unknown alignment, or different values from several sources at the same time, gives null; equal values at the same time give that value.
   **And** the cross-source pattern is tested on a real Hoot and WPILog pair as well as the fixtures. If no pair is available, that is reported as untested.

9. **One publication** (R5, R8)
   **Given** an import, name edit, mapping edit, alignment change, regeneration, restore or repair,
   **When** it commits, fails or is cancelled,
   **Then** both views and discovery are all old or all new, and a held query keeps its starting definitions.
   **And** a missing or damaged view fails with repair guidance.

10. **Every consumer** (R1, R7, R8)
    **Given** the four readable SQL tasks,
    **When** desktop, CLI, both agent skills and the external-reader guide produce SQL,
    **Then** they name columns from `signals` and explain that averages are per epoch, not per recorded value or per second.
    **And** the query checker uses DuckDB's own parser, accepts `IGNORE NULLS` and `ASOF JOIN`, and still rejects writes, unapproved functions and table functions, and anything it does not recognize.
    **And** it allowlists every syntax node, class and function, including inside `WITH`, and walks the syntax tree without recursion.
    **And** the 1 MiB SQL limit stays. The parser's connection has a memory limit, and SQL that exceeds it fails with a normal error.

11. **Cost** (R1, R6)
    **Given** a copy of the ten-match library (11.6 million values, 622 columns),
    **When** a three-signal summary runs over all ten matches,
    **Then** the query takes under 2 seconds, excluding process startup and opening and validating the library, and under 500 MiB peak commit.
    **And** the time to open and validate the library is recorded separately, again after the old views are removed.
    **And** planning is recorded at 622, 1,244 and 2,488 columns, publication time is compared with today's, and `SELECT *` on both views is stepped up only while the projected peak fits the cap.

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

15. **Shared fixtures** (R5) — dropped on 2026-11-22. See Notes.

## Boundaries

- Must not change: stored telemetry values, `observations` results, name allocation, alignment evidence rules, read-only validation, limits, cancellation and history.
- The default test thread count stays at 4, and one build job runs at a time.
- No materialized epoch table, default resampling or table macros.
- Plain WPILib and Hoot logs get one row per distinct timestamp. Choosing a grid for them is query logic.

## References

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/epic-trusted-analysis.md, Requirements.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, Samples, ordering and continuity; Value origin and staleness; Bounded verification fixtures.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, Published interface; Four task acceptance matrix.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md, Scope; Public interface and dependencies; Publication and update lifecycle.
- rules — AGENTS.md, Heavy commands.

## Notes

- Decision: 2026-11-22 - The user chose import as is, an epoch view for easier queries, a macro that fills selected columns, and a story that begins with a runtime test of that macro.
- Source conflict: interpretation contract, Samples - It requires a row for every recorded value and forbids timestamp-only deduplication. Epochs give one row per timestamp within a source.
- Source conflict: interpretation contract, Value origin; external DuckLake contract, Acceptance - They keep six per-value origin fields and cross-source carry in the analytical view. This story keeps origin time in the `signals` view and moves the rest to documented queries.
- Decision: 2026-11-22 - Averages are per epoch. The old average repeated a value once for every value logged in that loop, so loops with more changes counted more. On the ten matches, mean roboRIO input current (`SystemStats/BatteryCurrent`) is 0.1–1.8% lower per epoch, and weighting epochs by values logged reproduces the old averages within 0.002%.
- Decision: 2026-11-22 - Cross-source carry leaves the default relation and becomes a documented query. A helper may follow if that query is needed often; it is not part of this story.
- Decision: 2026-11-22 - Keep `_origin_time_us` for each signal. The other four origin columns leave the analytical relation.
- Decision: 2026-11-22 - Store first and last source sequence on each segment. This changes the library format and requires re-importing. Resetting the user's library still needs their confirmation when it happens.
- Decision: 2026-11-22 - Criterion 11's limits are 2 seconds and 500 MiB.
- Decision: 2026-11-22 - 3.12's human acceptance waits for this story. These decisions settle both source conflicts above. The contracts are amended under criterion 12.
- Decision: 2026-11-22 - The user added three test-speed changes to this story: optimized DuckDB in dev builds, combined integration test programs and shared fixtures. Raising the thread count was not added.
- Evidence: 2026-11-22 baseline from a full debug run under a 4 GiB cap: about 40 minutes and 562 MiB peak for 291 tests, after a 5-minute build peaking at 3.4 GiB. 27 tests ran over a minute each. The gain from criteria 13–15 has not been measured.
- Evidence: 2026-11-22 criteria 13 and 14: the suite took 1,051 s with optimized DuckDB and 894 s (about 15 minutes) with two test programs, with the same 291 tests passing and 2 ignored. Peak memory was 565 and 636 MiB.
- Decision: 2026-11-22 - The user dropped criterion 15. Few tests write nothing, an empty library with a robot takes about 1 s to set up, and copies of template libraries would save an estimated 30–60 s of 894 s while needing every absolute DuckLake path rewritten, or a test could write into the template.
- Decision: 2026-11-22 - After the first runtime test failed, the user replaced the table macro with an ordinary filled `signals` view, and asked for DuckDB's own parser to be tested as the query checker. Macros bind to the caller's current library, so one could silently return another library's values, and external readers needed `USE`.
- Evidence: 2026-11-22 first runtime test, _bmad-output/verification/story-3.17/results.md. DuckDB 2.0 removes unused windows. The earlier prototypes used DuckDB CLI 1.4.0, which does not, and their macro design followed from that.
  - A filled view with 622 signals and origin times took 0.58 s and 163 MiB for a three-signal summary over ten matches, in Python DuckDB 2.0 and DuckLake.
  - `SELECT *` took 481 MiB for the smallest match. The largest was estimated at 1.6 GiB and not run.
  - Finding segments with a window at query time took 0.69 s and 789 MiB for the largest match alone (DuckDB CLI 1.4.0), so bounds are stored.
- Decision: 2026-11-22 - After the second runtime test, the user applied the 2 seconds to the query rather than to opening the library, removed the whole-session analytical action, and kept the 1 MiB SQL limit, accepting a worst case near 4 GiB for validation because such queries are infrequent. These decisions pass criterion 1.
- Evidence: 2026-11-22 second runtime test, _bmad-output/verification/story-3.17/results-2.md. In the optimized bundled engine at 622 signals, a three-signal summary over ten matches took 1.04 s and 192 MiB, and 2.62 s through the application.
  - Joining names after grouping kept session filters from the scan, and a correlated title subquery kept `count(*)` from pruning. Criterion 3 and the SQL above carry both fixes.
  - With the parser's connection limited to 256 MB, operator-dense SQL validated at 128 KiB and failed with a normal out-of-memory error at 256 KiB. A larger parser limit has not been tested.
- Risk: high, because wrong grouping or filling silently changes conclusions. Beyond the criteria, have someone who did not write the SQL check the expected-row manifest and compare a real match with an independent decoder such as bigdata.
- Decision: 2026-11-22 - Accepted for now and to revisit: planning grows with a robot's total signal count, about 1.1 ms per signal even when a query names three (2.85 s at 2,488 signals; results-3.md). Revisit when a robot nears 1,200 signals. Options then include narrower published views, for example one per subsystem.
- Evidence: 2026-11-22 criterion 8 first ran on the short Q48 recording made after a code restart (complete files, earlier misdescribed as truncated). Automatic alignment was refused and manual alignment needs numeric fields, so only the unknown-alignment path was exercised; it returned null as specified. An aligned real pair remains untested.
- Decision: 2026-11-22 - The user replaced criterion 3 and removed segments: each source file has one continuous clock. Neither WPILog nor Hoot restarts its clock inside a file. Hoot logs store frames late (27,467 late values in the full Q48 roboRIO log, up to 1.66 s; 55,731 frames in its CANivore log, up to 8 s), so splitting at every backwards timestamp cut the roboRIO log into 2,341 segments and restarted filling at each. A threshold could not separate lateness from a restart. The reset rule came from story 3.1's test plan, not from real logs. Library format 14, SQL contract and generator 4; `catalog.source_segments` and `catalog.alignment_settings` are removed and `catalog.alignments` has one row per source. The earlier decision to store sequence bounds per segment is superseded.
- Evidence: 2026-11-22 full Q48 import (WPILog, roboRIO and CANivore Hoot) stopped at the 4 GiB cap on the CANivore log before this change; not retried. The memory cause is not yet measured. See results-3.md.
- Open: 2026-11-22 - WPILog clock anchors on real logs differ by up to about 1.2 s, so the exact-equality rule never accepts them ("Conflicting clock anchors"). A tolerance is a separate decision, deferred by the user until after the segment removal.
- Decision: 2026-11-22 - The user approved measured alignment after a check on five more real matches (results-3.md). Anchors: smallest delay, uncertainty from the drift of 10-second minima after startup, refused above 100 ms of drift. Transitions: the WPILog's `/DriverStation/Enabled` or the Hoot logger's bus-level `RobotEnable` (per-device strings as fallback), merged and de-glitched within 100 ms, at least three events paired at a unique offset within 100 ms. Anchor conflicts no longer block transitions. Measured placements store residual and uncertainty. Library format 15. This settles the open anchor item above.
- Decision: 2026-11-23 - The user approved letting equal values meet at one time in the cross-source query. In E11 every roboRIO bus `RobotEnable` sample (14,617) shares its microsecond with an equal CANivore sample, so a signal mapped to both buses was null almost everywhere. Different values at one time still give null, and earlier values are not used instead (results-3.md).
