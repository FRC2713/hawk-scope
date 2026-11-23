# Roadmap

What comes next, in order. Update this page when work finishes or the order changes;
record the reasons in [decisions](decisions.md). Earlier plans are in git history under
`_bmad-output/initiative-telemetry-catalog/delivery-plan/` (removed 2026-11-23).

## Done

- **Offline catalog:** WPILog and Hoot import, concurrent publication, practice search,
  regeneration, backup and restore, maintenance.
- **Interpreted comparisons:** field mappings, clock alignment, alignment corrections
  with an HTML preview, consistent snapshots during changes.
- **Agent queries and reports:** both agent skills, self-contained HTML reports, sourced
  knowledge, query history.
- **Readable SQL:** persistent names, `observations`, `epochs` and `signals` views,
  direct DuckDB access, external-reader protection, view repair.

## Now: finish readable SQL

1. **Epoch views (story 3.17).** Implementation and real-data checks are done. Remaining:
   - Compare desktop, CLI and a separate DuckDB process with an independently built
     list of expected rows, and record query time and peak memory.
   - Have someone who did not write the SQL check that list, and compare one real match
     with an independent decoder.
2. **Installed acceptance on Windows (story 3.12),** performed by a person:
   - Run the four query tasks in desktop and CLI and check the results against known
     answers.
   - A reviewer unfamiliar with the IDs confirms the SQL is readable.
   - Fresh Claude Code and Codex conversations complete the same tasks with the
     packaged skills.
   - A plain DuckDB process attaches and gets the same results, also after restoring a
     backup to a new location.
   - Settle the earlier pending acceptance of interpreted comparisons (story 3.7) here.

## Next: shared analysis

Required, but not yet split into stories. Settle the open questions first.

1. **Shared cloud data.** A small analyst team shares published sessions; queries still
   run on each analyst's machine, and offline work keeps working. Settle: workload,
   who may publish, authentication, concurrency and how offline edits merge. Candidate:
   DuckLake with a PostgreSQL or Quack catalog. Target: about 10 GB uploaded across
   several seasons.
2. **Browser sharing.** A teammate opens a link to an analysis, reads its context,
   interacts with it, and copies or extends it. Settle: access, hosting, provenance,
   retention and rerun guarantees. Candidate: marimo opened in the system browser.

## Deferred

No slot planned:

- Native charts and a saved SQL or chart workspace.
- REV log support.
- Clock drift correction (offsets are constant today).
- Linux and Apple Silicon macOS checks, done when preparing a release that claims them.

## Watch

- Query planning cost grows with each robot's published signals; revisit near 1,200
  signals per robot.
- File hashes for the Q58, E3, E8 and E11 evidence logs were not recorded.
