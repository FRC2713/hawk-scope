# Storage and multiplayer review synthesis

2026-11-09. Three delegated reviews completed. This is a recommendation for the next storage decision, not backend adoption or a change to the architecture invariants. No performance benchmarks were rerun; the Hoot reviewer inspected existing Parquet footers read-only.

## Subsequent executed experiments

The user subsequently authorized execution. [Source-selection results](experiments/source-selection/report.md) now supersede the untested physical-layout recommendation below: all 27 within-scope result comparisons passed, and filtered mixed DuckLake tables read the same selected files as separate tables. Explicit source selection is supported; mandatory separate format tables are not justified by this performance evidence. Small union, independent-recording, predecessor and reset fixtures also passed.

The [multiplayer experiment](experiments/multiplayer/report.md) uses actual separate DuckDB clients, a disposable PostgreSQL catalog and S3 emulation on one host. Snapshot/publication and coordinated lifecycle checks passed. A deliberate counterexample showed two concurrent clients could both see a source as absent and commit duplicate source rows; application publication authority/idempotency remains necessary. Offline merge checks are an in-memory application model, not DuckLake replication. These results do not certify real-cloud latency, IAM, two-host behavior or native release packaging. Original review recommendations below remain historical decision inputs where not superseded.

## Recommendation

Keep DuckLake as the leading conditional candidate, using one catalog with separate robot/source-format tables as the starting layout to evaluate. Keep recordings grouped logically into sessions, with explicit alignment, while making source inclusion in analytical queries deliberate. Plain Parquet with a durable application catalog remains a credible fallback. Separate format tables are a proposed cost boundary, not a demonstrated performance win over properly pruned mixed tables.

The immediate decision is the query sampling contract: adding Hoot data to a session should not silently alter a WPILog-only analysis's sample count or weighting. Decide that before weighing the old mixed-source performance results as the default workload.

## Findings that affect the decision

| Finding | Evidence and limit |
| --- | --- |
| DuckLake materially helps broad analysis and startup | Audited native experiment reports setup plus first broad query of 5,913 ms for Parquet versus 1,380 ms for DuckLake. Focused, safely pruned Parquet still wins query materialization. These are bounded local results, not universal backend rankings. |
| One catalog avoids cross-catalog transaction coordination | The shared-catalog test atomically committed changes to two robot tables; the separate-catalog attempt rejected its second database write. This does not require one mixed telemetry table. |
| Hoot dominates the paired fixture | Six Parquet footers show 2,041,661 Hoot rows / 231,638,814 bytes versus 22,443 WPILog rows / 15,277,987 bytes: about 91 times the rows and 15.16 times the bytes in this session. These are derived Parquet sizes, not original log sizes or universal ratios. |
| Automatic combination changes analytical meaning | Existing forward-fill windows use the combined timeline. Repeating a WPILog value at Hoot timestamps changes sample-weighted averages and other row-based calculations. This is a semantic consequence, not just a storage penalty. |
| Multiplayer has two different problems | Shared online publication/catalog access and reconciliation of independently edited offline data need different mechanisms. The existing local tests establish neither remote performance nor offline merge correctness. |

Detailed evidence and source references: [experiment audit](reviews/ducklake-experiment-audit.md), [multiplayer review](reviews/ducklake-multiplayer-review.md), and [Hoot separation review](reviews/hoot-table-separation-review.md).

## Proposed boundaries

- Keep the shared session catalog and independent recording identities. A Hoot-only session remains valid.
- Default source-scoped queries exclude unselected recordings. Explicit combined analysis may use a union timeline or a chosen driving timeline with aligned as-of lookups; these produce different sample counts and must be distinguishable.
- All views preserve exact clocks/IDs, predecessor samples needed for forward-fill, alignment uncertainty and continuity boundaries. Table separation does not establish synchronization.
- Start the small-team cloud comparison with one publisher and read-mostly immutable releases. Use a remote shared catalog as the reference if multiple machines must commit directly. This is a proposed operational choice, not a requirement already chosen by the user.
- Bind interpretation metadata and telemetry to one query snapshot. Keeping them in separate databases requires an explicit publication protocol. Offline merges and browser analysis handoff remain application responsibilities.

## Smallest next work

1. Test the existing six-file paired fixture as WPILog-only, Hoot-only and explicitly combined analysis, comparing separate relations with source-pruned mixed tables under identical semantics. Add a tiny unequal-rate/reset correctness fixture. This establishes whether table separation adds value beyond source-scoped defaults.
2. Validate the chosen native release packaging offline on Windows, Linux and macOS, plus a tiny two-process data-and-interpretation publication/recovery/retention fixture. Existing dev-host success is not release certification.
3. Validate one small two-machine cloud publication design, then compatible/conflicting offline metadata edits and interrupted retries. Reuse existing timing evidence rather than repeat the full experiment suite.

Open choices: the user's intended meaning of "epoch"; default driving samples for cross-format queries; read-mostly publication versus direct shared writers; supported analyst/workload budgets. Marimo remains a separate integration candidate. No production code or storage decision was changed by these reviews.
