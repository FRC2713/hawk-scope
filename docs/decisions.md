# Decisions

Decisions that the code and the other docs don't explain, with the reason for each.
Add new entries at the top of their section. When a decision changes, mark the old
entry superseded and say what replaced it; don't rewrite it. Rules the code enforces
belong in tests, not here.

## Data and alignment

- **2026-11-23: Equal values meet in the cross-source query.** When several sources log
  a signal at the same session time, equal values give that value and different values
  give null. Why: two Hoot logs written on one clock share bus fields; in E11 all 14,617
  roboRIO `RobotEnable` samples share a microsecond with an equal CANivore sample, so a
  signal mapped to both was null at all but 172 of 22,443 WPILog epochs. Replaces:
  every equal-time pair gave null.
- **2026-11-22: Measured alignment.** Anchors take the smallest wall-clock delay; drift
  above 100 ms refuses them. Enable transitions match within 100 ms at a unique offset,
  using the bus `RobotEnable` before per-device enable strings. Why: real anchors run
  late by up to 2.65 s in startup loops but drift only 3–6 ms afterwards; exact equality
  never accepted a real log. Per-device enables flip up to 8 times for 4 real events.
  Rules: README and `docs/catalog-handoff.md`.
- **2026-11-22: One clock per source file.** Replaces continuity segments, which started
  a new segment at any earlier timestamp. Why: Hoot logs store frames late, so the full
  Q48 roboRIO log split into 2,341 segments and the CANivore import ran out of memory.
  Neither format restarts its clock inside a file.
- **2026-11-11: Decoder correctness belongs to wpilog-polars and hoot-polars.** Hawk
  Scope tests that it keeps their output intact. bigdata and official-tool exports are
  not oracles. Replaces: requiring official-tool baselines.
- **2026-11-05: Constant offsets only.** `session_time_us = source_time_us + offset_us`.
  Drift is measured as uncertainty, never corrected.
- **2026-11-05: Schema evolution is renames only.** A change in meaning, unit or type is a
  new field, not a mapping. No automatic unit or type conversion, and no general schema
  versioning.

## Query and views

- **2026-11-22: Planning cost accepted; revisit near 1,200 signals per robot.** Planning
  grows about 1.1 ms per published signal even when a query names three (2.85 s at
  2,488). Option then: narrower published views, for example one per subsystem.
- **2026-11-22: Cost target: 2 s and 500 MiB** for a three-signal summary over ten
  matches. The 2 s covers the query, not opening the library.
- **2026-11-22: Analytical views are ordinary views.** No table macros or per-query
  generation; DuckDB's own parser checks queries. Why: a table macro binds to the
  caller's current library and could return another library's values; external readers
  would need `USE`; sqlparser can't parse `ASOF JOIN`.
- **2026-11-22: Cross-source values are a documented query**, not part of `signals`. A
  helper can come later if the query is needed often. Why: carrying inside the old view
  took about 80 s over ten matches.
- **2026-11-22: The whole-session analytical action was removed**, because it was too
  costly at full width.
- **2026-11-22: The 1 MiB SQL input limit stays.** Parser validation of operator-dense SQL
  costs about 224 times its size (128 KiB validated, 256 KiB failed under a 256 MB limit),
  so the worst case is near 4 GiB. Accepted because such queries are rare.
- **2026-11-16: Readable names are plain DuckDB views over a name registry.** Keys never
  change on rename, and retired names are never reused. Rejected: a custom SQL parser or
  rewriting layer (unnecessary), and one wide view across robots (it would coerce types
  silently).

## Storage

- **2026-11-19: DuckLake stays over native DuckDB.** Native scored slightly higher
  overall (4.00 against 3.90) but fails a hard requirement: an ordinary DuckDB client
  must attach to the live library and keep reading while the desktop imports. In the Q72
  test both were slow, so storage was not the cause.
- **2026-11-13: One fixed 15-column table per robot**, with typed value columns and the
  field as data. Why: the old per-field columns made the short Q48 WPILog import take 14.1 s against
  0.83 s, and a three-log import run past 190 s at 2.2 GB against 8.8 s at 232 MiB.
  Rejected: wide per-field columns (1,024 unused columns slowed writes to 18–30 s) and ten
  narrow per-type tables (queries 1.4–4.5 times slower).
- **2026-11-10: The DuckLake catalog is SQLite in WAL mode.** No background service, and
  desktop and CLI processes can both use it. Rejected: an embedded DuckDB catalog (a
  read-only CLI still conflicts with a writer process) and Quack (adds a service; its
  DuckLake support is experimental). With SQLite's default journal, commits blocked
  behind readers; WAL kept the old snapshot through six commits.
- **2026-11-10: One catalog for all robots and seasons.** One catalog committed changes
  to two robots atomically; with separate catalogs the second write was rolled back.
- **2026-11-10: The app enforces source uniqueness itself**, by serializing final
  publication. With PostgreSQL and Quack catalogs, two concurrent clients both saw a
  source as absent and both committed it.
- **2026-11-10: DuckLake for storage, DuckDB for queries.** Snapshot isolation across
  processes, without app-owned publication, reader protection or garbage collection.
  Rejected: Parquet with an app-owned SQLite manifest (custom lifecycle code), native
  DuckDB (one read-write process), Iceberg, Delta and ORC (no interoperability need),
  ClickHouse or chDB (WSL on Windows, experimental Rust bindings, no app-wide snapshot).
- **2026-11-09: WPILog and Hoot share one table per robot.** Filtering by source before
  filling read the same files as separate tables would. Selecting sources before
  filling is what matters: mixing in Hoot timestamps moved a WPILog battery mean from
  11.7456 to 11.6820.

## Import

- **2026-11-11: REV support is deferred indefinitely.** The team works from paired Hoot
  and WPILog recordings. Requirement IDs R16 and local R9 are kept in case it returns.
- **2026-11-10: No handling for files still being recorded.** Logs are copied after
  recording, and both formats survive sudden power loss, so a missing clean shutdown is
  not an import failure.

## Desktop and scope

- **2026-11-14: Native charts and a saved SQL or chart workspace are deferred.** Analysis
  goes through agent-written self-contained HTML reports. Replaces: basic native charts
  in the first release.
- **2026-11-11: Two fixed views, Catalog and SQL.** Replaces an IDE-style shell, which
  repeated navigation across explorer, cards, tabs and drafts and lost session context
  when inspecting fields.
- **2026-11-10: The desktop has no alignment editor.** Corrections go through the CLI or
  an agent, with an HTML preview and an explicit apply.
- **2026-11-10: Single-match viewing belongs in AdvantageScope.** Hawk Scope is for
  analysis across sessions and robots.
- **2026-11-10: Platforms: Windows x64, Linux x64 and Apple Silicon macOS.** Intel macOS
  and Windows ARM are out of scope.
- **2026-11-06: egui/eframe for the desktop.** A GPUI prototype worked but would have
  needed custom viewport navigation and plotting; egui_plot provides them. Rerun was
  rejected from earlier experience: poor results, hard to operate, very long builds.
  This was a judgment of fit, not a benchmark. The prototype is in `historical/gpui`.
- **2026-11-05: Out of scope:** in-app agent chat and model providers (Claude Code and
  Codex run outside the app), and autonomous anomaly detection.

## Process

- **2026-11-22: Test speed.** libduckdb-sys builds at opt-level 2 in dev, and integration
  tests run as two programs: the suite went from about 40 to 15 minutes. Shared template
  fixtures were rejected: about 30–60 s saved, but every absolute DuckLake path would need
  rewriting, and a test could write into the template.
- **2026-11-11: Use the latest dependencies** and record the exact resolved builds,
  rather than spending time choosing versions.

## Open direction

Not built, and still candidates:

- Shared cloud data for a small analyst team, with queries still running on each
  analyst's machine, and analyses shared by browser link. Offline work stays required.
  Planning target: about 10 GB of uploaded storage across several seasons, to fit a free
  tier. Candidates: DuckLake with a PostgreSQL or Quack catalog; marimo in the system
  browser for shared analysis.
