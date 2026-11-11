---
title: 'Exercise GPUI Kit chart components and advanced interactions'
type: 'feature'
ticket: ''
created: '2026-11-06'
status: 'built'
baseline_revision: 'NO_VCS'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The first prototype used a hand-drawn canvas and did not test GPUI Kit's chart components. It therefore did not establish their advanced capabilities or limitations.

**Approach:** Replace the canvas with actual Kit Plot primitives, demonstrate the stock LineChart component, and exercise hover, axes, grids, references, multiple recordings, and viewport controls. Record observed behavior and unsupported features. The user requested implementation, so continue without another kickoff approval.

## Boundaries & Constraints

**Always:** Use installed pinned 0.9.0 APIs; preserve irregular numeric time, gaps/resets, source identity and raw values. Clearly label any stock sample-index demo. Distinguish built-in Kit features from application-owned state or controls. Keep existing SQL/CLI/history/cancellation working.

**Never:** Present index spacing as elapsed time, remove gaps silently, claim missing features from documentation alone, or replace this work with another custom canvas. No production ingestion, JS, framework replacement, publishing or git initialization. Do not claim Linux/macOS execution.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Behavior | Error Handling |
|---|---|---|---|
| Irregular series | Existing two-recording fixture with null/reset/gap | Kit lines preserve numeric spacing and separated segments | Bad columns/markers stay explicit |
| Hover | Pointer near A or B data | Built-in overlay shows correct recording, time and value; crosshair/dot matches projection | Outside plot clears hover |
| Viewport | Zoom/pan/reset controls | Valid domains update marks, axes and hit testing together | Degenerate/empty domains handled |
| Offset | Change B offset | B moves consistently, raw rows unchanged | Existing invalid-offset rejection |
| Stock demo | Regular synthetic sample-index data | Actual LineChart axes/grid/reference/tooltip work and index semantics are labeled | Never flatten raw telemetry into demo |

</frozen-after-approval>

## Code Map

- `src/ui.rs`: current Workbench contains custom canvas block; replace it with Kit plotting integration. SQL worker/actions/history and offset input already work.
- `src/chart.rs`: tested `Series {label, segments}` and `series()` preserve gaps, resets and REAL gap flags. Reuse this segmentation; extend pure projection/viewport helpers as needed.
- `src/data.rs`, `src/main.rs`, `tests/cli.rs`: existing query/CLI behavior; preserve it.
- Cargo registry root is `C:/Users/wtoth/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`. `gpui-component-0.9.0/src/chart/line_chart.rs` implements a single-series `ScalePoint<X>` chart; `.x` labels remain equally spaced. `.interactive`, `.tooltip_title/value/content`, `.y_domain`, `.x_tick_count`, `.y_tick_count/format`, `.grid_columns`, `.grid_dashed`, `.reference_line`, `.linear`, `.dot` exist.
- `gpui-base-0.9.0/src/plot/` exports `Plot`, `PlotElement`, `PlotAxis`, `AxisText`, `Grid`, `scale::{Scale,ScaleLinear}`, `shape::Line`. `gpui_kit::component::plot` reexports these plus `IntoPlot` derive and styled `tooltip::{Tooltip,CrossLine,Dot}`. Facade derive example: `gpui-kit-0.9.0/tests/integration/exports.rs`.
- Implement `Plot::paint`, `id`, `tooltip_state`, `tooltip`; PlotElement owns hover lifecycle. Paint one Kit `Line` per segment: Line filters missing coordinates and reconnects remaining points, so None cannot express a gap. Use f64 ScaleLinear for elapsed time. PlotAxis/Grid supply axes/ticks/grid/reference; tooltip supports both crosshair directions and row/dot labels.
- No native zoom/pan API found in installed chart/PlotElement. Application-owned domain controls are permitted, but must be labeled as such in evidence. Share projections and clip marks to the plot rectangle.

## Tasks & Acceptance

**Execution:**
- [x] `src/chart.rs` — add testable viewport/projection/nearest-point logic as needed; retain segment correctness tests.
- [x] `src/telemetry_plot.rs`, `src/main.rs` — implement Kit Plot with numeric scales, per-segment Line marks, PlotAxis/Grid, reference line, tooltip/crosshair and multi-recording styling; wire module.
- [x] `src/ui.rs` — replace canvas; add actual stock LineChart sample-index demo and controls to exercise built-in features, plus application-owned zoom/pan/reset for numeric plot.
- [x] `README.md`, `_bmad-output/initiative-telemetry-catalog/gpui-feasibility-results.md` — correct previous custom-plotting necessity claim; document exact features used, observed interactions, API limits and controls provenance.
- [x] `_bmad-output/initiative-telemetry-catalog/evidence/` — save new screenshots/logs demonstrating components, hover, viewport and gaps.

**Acceptance Criteria:**
- Given the running workbench, when inspecting and interacting with charts, then stock LineChart and lower-level Kit Plot/Line/Axis/Grid are actually rendered, with no old hand-drawn canvas fallback.
- Given irregular fixture data, when viewing and offsetting recordings, then time spacing, gaps and reset boundaries remain correct and no raw rows change.
- Given the numeric plot, when hovering both recordings and changing viewport, then visible tooltips/crosshair, axes and marks stay consistent; multiple series, reference/grid and domain controls are exercised.
- Given the stock demo, when toggling available presentation controls and hovering, then built-in features are observed with explicit sample-index labeling.
- Given the report, when reviewing the evidence, then built-in capabilities, application additions, untested platforms and missing native zoom/pan are distinguished without claiming custom drawing was required.

## Implementation Notes

- Existing tree saved to `C:/Users/wtoth/AppData/Local/Temp/tmphhvfgepi-gpui-chart-baseline.json` for review diff because VCS is unavailable.
- Source investigation complete; risk medium because incorrect chart claims or time projection could mislead the framework decision. Keep scope one component experiment.

- 2026-11-06: Replaced canvas with Kit Plot/Line/Axis/Grid and stock LineChart demo. Windows runtime checks observed hover, controls, offset and crosshair; screenshots retained. Matrix audit: segmentation/offset and raw identity covered by chart tests; viewport/empty/constant/extreme domains by viewport tests; visible-sample selection by nearest_visible; crossing projections by Plot test. Actual hover/stock-demo behavior exercised in running GUI. Independent final checks: fmt, 13 tests, build, Windows Ctrl-C/recovery pass. No VCS; no commit.

## Plan Change Log

## Review Triage Log

- 2026-11-06 quick review: 0 high, 2 medium, 0 low, 0 false, 0 maybe-false.
- Medium / patch — `src/telemetry_plot.rs`: verified valid [0, 1e308] spans overflow tick generation because multiplication precedes division. Use fraction-first arithmetic and cover generated tick finiteness.
- Medium / patch — `src/telemetry_plot.rs`: verified tooltip reconstructs raw time from a label suffix while offsets depend on exact recording identity. SQL can return recording `sensor / B`, incorrectly subtracting B's offset. Carry exact identity/raw-time metadata internally and test the collision; no user-facing interface change is needed.

- Resolution: Both quick-review findings fixed with targeted regressions and full verification. No review findings deferred. Kit CrossLine visibility limitation and Linux/macOS execution remain explicitly documented experimental limitations.

## Design Notes

Keep the readable existing workbench. Put telemetry plot and clearly labeled stock sample-index demo in distinct sections or tabs. Use component primitives for chart rendering and overlay lifecycle; application domain state is a thin extension rather than a claimed Kit feature. Preserve singleton segment markers and use shared scale math for hover. Clip crossing lines at viewport edges even when both endpoints are outside; do not discard them by filtering endpoints. Hover selects nearby visible samples, never fabricated interpolation through gaps or resets. Offset changes update raw/aligned tooltip labels consistently. Test degenerate/empty domains and all-hidden state if series toggles are added.

## Verification

- `cargo fmt --check`, `cargo test --locked`, `cargo build --locked`: pass including existing SQL/CLI and new chart behavior tests.
- `python tests/windows_interrupt.py`: existing headless cancellation still passes.
- Observe Windows GUI: actual stock component hover/axes/reference/grid controls; numeric A/B hover crosshair/dots/values, zoom/pan/reset and offset; gaps and singleton points remain correct. Save screenshots. Report unobservable interactions honestly.
- Inspect diff against saved baseline; run quick review and fix concrete findings before completing.
