# GPUI feasibility results

Date: 2026-11-06. Recommendation: **retain GPUI conditionally; do not adopt it unconditionally yet.** The Windows prototype demonstrates a usable native workbench and headless CLI in one executable. Linux/macOS native builds and launches remain adoption gates. Keep egui/eframe as the fallback identified in the [prior research](research-gpui-desktop-framework/research-gpui-desktop-framework.md).

This is a 64-row synthetic experiment, not an ingestion implementation, production storage decision, cross-platform certification or performance forecast. No remote runners were acquired, no workflow was pushed, and no repository was initialized.

## Reproducible implementation

- Rust **1.96.0**, MSVC x86_64 on the available Windows host; Cargo 1.96.0. Toolchain and rustfmt are pinned in `rust-toolchain.toml`.
- Exact direct crates: **gpui-kit 0.9.0**, **rusqlite 0.41.1**, **serde 1.0.228**, **serde_json 1.0.145**, **ctrlc 3.5.1**. Cargo.lock pins the full graph. Kit resolves GPUI pre/platform **0.3.11** and component/base/assets **0.9.0**. Bundled SQLite reports **3.54.1** through `SELECT sqlite_version()`.
- `src/data.rs` owns fixture creation, actual SQL, read-only enforcement, cancellation and bounds. It contains no UI types. `src/chart.rs` transforms query results into numeric segments without mutating raw rows. Both desktop and CLI call this same library.
- `src/ui.rs` provides session selection, multiline SQL editing, Run/Cancel, a slow-query demonstration, bounded table, offset control, Kit numeric Plot and stock LineChart experiment and eight-entry in-memory rerunnable history. Query execution runs on GPUI's background executor.
- `src/main.rs` dispatches `catalog`, `query`, and help before calling GPUI initialization. The same default-built binary supports desktop and console use.

See the repository [README](../../README.md) for prerequisites and complete smoke commands. Use `cargo fmt --check`, `cargo test --locked`, `cargo build --locked`, then `target/debug/hawk-scope.exe` (Windows) or `target/debug/hawk-scope` (Unix).

## Initial prototype evidence

| Check | Outcome | Evidence / command |
|---|---|---|
| Rust 1.90 dependency attempt | **Failed**, then resolved by toolchain upgrade | `cargo check`; GPUI pre-util 0.3.11 `src/lib.rs:575` used `.as_array()`: E0658 unstable `slice_as_array`. [Original log](evidence/build-check.log). Rust 1.96 compiled it without dependency patches. |
| Final Windows build | **Passed**, no compiler warnings | `cargo build --locked`; [final log](evidence/build-final.log). Final incremental build 1.61 s; not a clean-build benchmark. |
| Formatting | **Passed** | `cargo fmt --check`, after final changes. |
| Automated behavior tests | **Passed: 7 tests** | `cargo test --locked`: five library tests, two CLI integration tests. [Post-review verification](evidence/review-verification.log). Covers catalog, read-only/error recovery, empty metadata, row/byte caps, cancellation and recovery, exact chart segments/offset/raw preservation, subprocess JSON/pipes/exit status and CLI/shared-service equality. |
| Windows GUI launch | **Observed successful rendering** | Native application launched via desktop automation. [Workbench screenshot](evidence/workbench.png). No browser or JS UI. |
| Session selection | **Observed** | Selected beta-1; SQL predicate, table context and labeled plotted recordings changed. Sixteen returned rows, 0.89 ms displayed. |
| SQL editing/error/recovery | **Observed** | Edited to `invalid SQL`, Run displayed syntax error; clicked an earlier beta-1 query in history and received sixteen rows, 1.05 ms. [Error screenshot](evidence/sql-error.png). |
| Empty results | **Observed** | `SELECT * FROM telemetry WHERE 0` retained seven column headers, showed “No rows match this query” and “No samples to plot”; 0 rows / 1.38 ms. |
| GUI cancellation/responsiveness | **Observed** | Slow recursive query displayed running state; Cancel remained clickable and produced `cancelled: Query cancelled`; later query/history succeeded. [Cancelled screenshot](evidence/cancelled.png). Visual interaction proves this case was operable; no frame-time/latency benchmark was taken. |
| Visible result cap | **Observed** | `SELECT a.* FROM telemetry a, telemetry b` returned exactly 500 rows, displayed TRUNCATED, 7.82 ms. [Screenshot](evidence/truncated.png). |
| Offset and numeric chart | **Observed + exact unit assertions** | Changed B from +2 s to 0 s and applied. Range changed from 0–5.2 to 0–3.2 s; raw table values remained 0, 0.1, 1.7, etc. [Zero-offset screenshot](evidence/offset-zero.png). |
| CLI catalog and redirection | **Passed** | `./target/debug/hawk-scope.exe catalog > catalog.json`; valid JSON with four robot/session groups of 16 samples. [Captured JSON](evidence/catalog.json). Integration tests compare these rows with the desktop's shared query service. |
| CLI invalid SQL/arguments | **Passed** | Integration subprocesses assert exit 1 for invalid SQL, JSON error on stderr and empty stdout; exit 2 for unknown command. Help and empty query output also pass. |
| Windows Ctrl-C | **Passed** | `python tests/windows_interrupt.py` created an isolated hidden Windows console and sent the real `CTRL_C_EVENT`. Exit **130**, stderr JSON kind `cancelled`, no stdout, then catalog recovery. Two measured runs: **5.75 ms** and **5.25 ms** from signal to process completion. [Additional captured run](evidence/windows-interrupt.json). This is a console event test, not a physical keypress test. |
| Linux x86_64 | **Configured, unrun** | Ubuntu 24.04 native target `x86_64-unknown-linux-gnu` in `.github/workflows/build.yml`; no local Linux runner/build/launch evidence. |
| macOS ARM64 | **Configured, unrun** | macOS 14 native target `aarch64-apple-darwin` in workflow; no local macOS runner/build/launch evidence. |

The workflow also configures Windows 2022 x86_64. All jobs install/select Rust 1.96.0, run formatting, tests, native build and CLI catalog. Linux native packages are explicit in the workflow. These are proposed native runner/CPU paths, not release minimum OS commitments. Hosted macOS runner architecture/availability and package sufficiency must be verified when the workflow is first run.

## Initial review and verification

A fresh-context quick review found two issues, both fixed: REAL-valued SQL gap markers now preserve breaks (unsupported markers produce an error), and the main heading no longer mislabels history results with the catalog selection. A SQL-cast regression test was added. Independent `cargo fmt --check`, `cargo test --locked` (7 tests), `cargo build --locked`, and `python tests/windows_interrupt.py` passed after the patches; final signal-to-exit sample was 4.68 ms. No review findings were deferred.

Screenshots and process-size measurements above were captured before the heading simplification and gap-marker patch; they document the observed workflow rather than an exact final-pixel baseline.

## Fixture and chart correctness

The synthetic table has two robots × two sessions × two recordings × eight samples = **64 rows**. Acquisition sequence times within each recording are `0, 0.1, 1.7, 2, 3, 3.2, 0, 0.4` seconds. The value at 2 s is null; 3.2 s has `gap=1`; the following timestamp resets. A and B have separate series labels including robot and session. B values are 0.5 higher to make overlays distinguishable; the manual B time offset defaults to +2 seconds.

The unit test asserts these A segments exactly:

```text
[(0, 1), (0.1, 2), (1.7, 3)]
[(3, 2)]
[(3.2, 4)]
[(0, 1.5), (0.4, 2.5)]
```

With +2 s offset, B's first segment is exactly `[(2, 1.5), (2.1, 2.5), (3.7, 3.5)]`. The test compares all raw rows before/after plotting. The chart maps x proportionally to numeric time, so the 0.1→1.7 interval is sixteen times wider than 0→0.1. Nulls, explicit gaps and backwards time start new segments. Singleton segments have visible point markers. Visual screenshots confirm separated line segments and displaced/overlaid recordings.

**Correction: a hand-drawn canvas was not required.** The initial prototype chose one without exercising Kit's plotting layer. It has now been removed. The telemetry implementation composes Kit `Plot`/`PlotElement`, `ScaleLinear<f64>`, per-segment `Line`, `PlotAxis`, `AxisText`, `Grid`, and styled `Tooltip`/`Dot`. Separate Line marks preserve breaks because a single Kit Line filters missing coordinates and reconnects the remaining points. A GPUI content mask clips marks at viewport edges without filtering crossing-segment endpoints.

### Kit chart experiment (2026-11-06)

Observed Windows interactions in the new implementation:

| Interaction | Result / evidence |
|---|---|
| Numeric A/B hover | A value 3 at raw/aligned 1.7 s; B value 3.5 at raw 1.7 / aligned 3.7 s. [A](evidence/kit-hover-a.png), [B](evidence/kit-hover-b.png). Both use actual visible samples, not interpolation. |
| Numeric crosshair | Both directions, dot and tooltip visibly coincide with B. [Final crosshair](evidence/kit-crosshair-b.png). Kit styled CrossLine was configured but its hairlines were visually indistinct on this Windows theme. The clearly observed crosshair is application-composed Kit Grid driven by `Plot::hover`; it is not proof that the styled hairline was visible. |
| Zoom, pan, reset | App domain changed 0 to 5.2 to 1.3 to 3.9, then 1.95 to 4.55 s; Reset restored 0 to 5.2. Axis ticks and marks moved together. [Zoom](evidence/kit-zoom.png), [pan](evidence/kit-pan.png), [hover after pan](evidence/kit-pan-hover.png). |
| Offset | B offset +2 to 0 changed range to 0 to 3.2 s; raw table values stayed unchanged. B tooltip changed to raw/aligned 1.7 s. [Offset](evidence/kit-offset-zero.png), [hover](evidence/kit-offset-hover.png). |
| Stock LineChart | Actual component renders axes, dots, sample-index labels, grid and 2.5 reference. Hover sample #6 reported 3.00 units. [Stock hover](evidence/kit-stock-hover.png). |
| Stock presentation controls | Grid toggled off, linear changed to natural curve, reference toggled off, all visibly changed. [Toggles](evidence/kit-stock-toggles.png). Moving outside numeric plot cleared its tooltip/crosshair. |
| Gaps and singleton points | Separate lines and isolated points visible throughout numeric screenshots; unit assertions retain exact null/reset/gap segmentation and raw rows. |

Kit owns mark rendering, axes/grid drawing, hover tracking and tooltip overlay placement. The application supplies numeric domains, nearest-visible-sample hit selection, segmentation, recording styles, raw/aligned labels, the contrasting Grid crosshair and Zoom/Pan/Reset buttons. The stock chart uses `ScalePoint` internally and equally spaced x labels, so it is explicitly sample-index data, never flattened telemetry. Its `y_domain(0,5)` retains default pixel padding; the top labeled tick can therefore exceed 5. No native zoom/pan method was found in the installed 0.9.0 source APIs and the exercised components do not provide those gestures here. This is an installed-version observation, not a claim about every future Kit release.

Verification now includes 9 library tests, 2 numeric Plot tests, and 2 CLI integration tests (13 total). Tests cover empty/constant domains, extreme constant finite bounds, 2,000 repeated zoom operations, explicit rejection of overflowing spans, nearest visible samples and gap-distance rejection, retained outside endpoints for crossing-line clipping, and existing SQL/CLI/segmentation behavior. `cargo fmt --check`, `cargo test --locked`, `cargo build --locked` and Windows interrupt recovery pass; see the [initial component verification log](evidence/kit-verification.log) and [post-review verification](evidence/kit-review-verification.md). Crossing-endpoint test checks projection/data retention, not GPU rasterization. GUI screenshots demonstrate ordinary edge clipping, not exhaustive extreme-number rendering.

The final quick review found tick arithmetic overflow on large valid domains and raw-time reconstruction based on a display-label suffix. Both were fixed with regression tests; all 13 tests and the build/format/Windows interruption checks pass. No review findings were deferred.

Implementation checks also fixed collapsed table layout from flex shrinking and invalid extreme viewport domains. Domain operations retain the last valid domain when a change would become nonfinite or collapse at floating-point precision. Empty data has a neutral domain; unsupported overflowing spans show an error. Source diff reviewed against the saved non-VCS baseline; ingestion, CLI and query worker implementation remain unchanged. Linux/macOS remain unrun. Decimation, linked charts, many-series performance, native gesture navigation and broader accessibility remain untested or unimplemented.

## Bounds and measurements

Query transfer stops at **500 rows** or **1,048,576 serialized row bytes**, whichever comes first; one extra row determines truncation at the row boundary. SQLite caps individual value length and SQL length at 65,536 bytes and result columns at 32. Cancellation is checked via a SQLite progress callback every 1,000 VM operations and while materializing rows. A cancelled operation yields a distinct error; each subsequent request has a fresh token and connection. Only one desktop query runs at once.

Bounds constrain returned data, not all SQLite working memory. Sorting, recursion or joins can allocate intermediate memory; this is explicitly not a production memory sandbox. Rendering uses a simple scrollable bounded table. Large SQL history entries and long cells require further UX work; cells clip text while CLI JSON retains it. SQL is read-only; writes and multiple statements are rejected. Blob values are represented as a size summary in JSON, not a binary export format.

Measured Windows debug executable size: **53,072,384 bytes** (50.61 MiB), with development debug symbols disabled. After the GUI interaction sequence, `Get-Process hawk-scope` reported working set **109,096,960 bytes** (104.04 MiB), peak working set **120,352,768 bytes** (114.78 MiB), and private memory **89,059,328 bytes** (84.93 MiB). This is one process snapshot including the renderer, not query-only memory or a clean-start benchmark. Initial GUI fixture query took 2.13 ms; CLI catalog took 1.46 ms on one run. No production scale, comparative egui benchmark, cold-start time, GPU memory measurement or frame latency claim follows from these values.

## Recommendation and remaining adoption gates

The Windows evidence strengthens GPUI's case: the component APIs supported SQL input and actions, real background queries did not freeze the observed interaction, Windows console mode worked, and numeric telemetry could be drawn natively. The exact dependency set works after a toolchain upgrade. Source/package API drift remains a maintenance cost: the original 1.90 toolchain failed and some recent component/SQLite APIs differ from older examples.

The prior egui research rates egui/eframe as the lower-uncertainty documented baseline, especially for mature plotting interactions. We did not build or benchmark a second UI. Retain GPUI conditionally because this prototype clears the tested Windows workflow gate; keep egui ready if cross-platform packaging/rendering or custom chart maintenance outweighs the component benefit.

Before unconditional adoption:

1. Run the native Linux and macOS jobs, resolve any SDK/system package failures, and observe actual desktop launches. Check Linux X11/Wayland, GPU behavior, text, resizing and display scaling on all three OSes.
2. Exercise keyboard navigation, clipboard, screen-reader semantics, high-DPI/multi-monitor behavior and packaging. Basic accessibility elements were discoverable for automation, but that is not an accessibility audit.
3. Validate charts on representative real mixed recordings after ingestion exists: ordering, clock resets, missing samples, many series, units and alignment. Evaluate application-owned domain controls, hit selection and decimation versus egui_plot; Kit supplies axes and tooltip primitives.
4. Measure responsiveness, cancellation latency and memory on realistic datasets; add actual query working-memory safeguards and a production result grid if needed.
5. Record the resulting framework decision through architecture work. This spike does not close the initiative's production requirements.
