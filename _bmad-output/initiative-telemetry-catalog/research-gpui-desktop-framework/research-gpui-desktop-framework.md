---
title: 'Technical research: GPUI desktop framework'
type: technical
topic: GPUI desktop framework
decision: Choose a desktop framework for Hawk Scope
source: native web research
status: complete
claims_verified: 1
claims_unverified: 11
preset: standard
validation: normal
created: 2026-11-05
updated: 2026-11-05
---

# GPUI desktop framework

## Recommendation

**Prototype GPUI with Longbridge's component library before adopting it for Hawk Scope. Keep egui/eframe as the fallback.** GPUI has identifiable native tables, forms, SQL highlighting, and charts. Its component model merits a test for the redesign, but exact dependency compatibility and telemetry-chart behavior remain unproved. This is a recommendation, not an approved architecture decision. [1][6][8][9]

JavaScript-defined native UI is real through experimental `gpui-shell`, which embeds QuickJS. Keep this separate layer outside the first-release dependency path. GPUI core does not provide a browser DOM. [1][5]

No app was compiled, launched, benchmarked, or packaged in this research. Independent evidence corroborates documented GPUI desktop support and configured native CI, not successful Hawk Scope builds. [12]

## Scope and method

Approved requirements: Windows/Linux/macOS from the start, Rust desktop and CLI preferably in one binary, catalog/import/schema editing, SQL, basic charts/history, and external agents. Optional generated UI cannot compensate for missing first-release behavior.

Three research dimensions used at most two rounds each. Platform and component research reached their caps with runtime questions open; egui stopped on documentation coverage. A fresh-context verifier checked load-bearing platform and selected plotting claims. Publication dates were unavailable; all sources were accessed 2026-11-05. Project requirements shaped questions, not capability findings. Findings trace to the source appendix and files in `digests/`.

## Platform, build, and maintenance

Current GPUI documentation describes Windows, macOS, and Linux; Longbridge separately documents these targets and configures native CI. Its Windows rendering step is excluded, so configured tests do not demonstrate Windows visual correctness. Native OS runners are the evidenced starting point; cross-compilation from one host remains unverified. [1][6][12]

Published `gpui 0.2.2` guidance differs from current main: the package README describes macOS/Linux and `Application::new()`, while current guidance uses `gpui_platform`. Longbridge's retrieved manifest pins GPUI snapshots exactly and explains that moving snapshot dependencies previously broke compilation. Choose a coherent pinned set; do not combine arbitrary current examples and registry crates. [1][2][12]

GPUI states Apache-2.0; full Zed is primarily GPL-3.0-or-later. This does not authorize treating every copied Zed module as Apache-licensed. Egui declares MIT OR Apache-2.0. These are project declarations, not a future dependency audit. [3][4]

Eframe documents all three target OSes. Both frameworks expose application startup in Rust, so CLI argument dispatch before GUI initialization is plausible, not proven. Check headless library loading and Windows console behavior in the actual executable. Both require background execution for slow work and allowance for breaking upgrades. [1][4][7]

## Catalog, SQL, and charts

Longbridge's ecosystem is now presented as GPUI Kit, separating base behavior, styled components, and scripting. DataTable documents virtualization, custom cells, sorting, selection, and incremental loading. Inputs have validation/events. The Editor has optional grammars; its manifest explicitly includes a SQL grammar feature. Database paging, bounded result memory, schema transactions, query execution, and SQL completion remain application work. [6][8]

Native charts include line, area, and bar components with tooltips. The documentation warns that omitted point-indexed items shift later values. Correct irregular time axes, missing samples, multiple series, and alignment overlays must be demonstrated before choosing this chart layer. No telemetry performance benchmark was retrieved. [9]

Egui has visible-row table rendering, multiline code editing, SQL highlighting, and `egui_plot` interactions including pan/zoom, legends, formatters, and linked axes/cursors. Its appearance is customizable; an unattractive prior UI does not prove an egui limitation. No comparative workload benchmark was performed. [4][10]

## JavaScript UI routes

`gpui-shell` is the closest documented fit for optional agent-authored panels in a Rust host: QuickJS scripts describe native GPUI elements, without general Node or browser compatibility. Its README calls it an M0 feasibility baseline. Architecture and README disagree on some integration status; verify a pinned implementation rather than merging those descriptions. [5]

GPUIX is a different native JavaScript binding stack; CEF/WebView options bring browser engines and packaging concerns. None was validated here as a first-release dependency. The shell architecture explicitly distinguishes in-process VM policies from an OS security boundary: untrusted scripts need a process-boundary decision. [5][11]

**Optional design proposal:** external agents could submit constrained chart descriptions through the CLI, reusing native rendering without in-app chat or arbitrary script execution. This is an alternative to evaluate later, not an adopted requirement.

## Directional comparison

Scores are engineering judgments, not measurements: 1 means substantial uncertainty/integration work; 3 means plausible with material checks; 5 means strong documented fit. Weights were set before research. Platform gates remain conditional on working builds; no candidate was eliminated by documentation alone.

| Criterion | Weight | GPUI + components | egui/eframe | Evidence |
|---|---:|---:|---:|---|
| Platform/build path | 30% | 3 | 4 | GPUI published/main mismatch; both document three OSes [1][2][7][12] |
| Catalog/SQL controls | 25% | 4 | 3 | Styled workbench controls versus composable primitives [6][8][10] |
| Basic telemetry charts | 15% | 3 | 4 | GPUI indexing question; documented egui_plot interactions [9][10] |
| Maintenance/integration | 20% | 2 | 3 | GPUI snapshot/component coordination; both need upgrade work [1][4][12] |
| Optional agent UI | 10% | 3 | 1 | Identified experimental GPUI shell; no native JS route evaluated for egui [5] |
| **Weighted total / 5** | **100%** | **3.05** | **3.25** | Directional only |

Egui is the lower-uncertainty documentation baseline. GPUI is the preferred next experiment because its component model may serve the redesign well. Raising GPUI's platform score from 3 to 4 after a successful prototype changes its total to 3.35; one implementation check can therefore change the result. The strongest argument against GPUI is committing to an unstable dependency set before proving platform and chart fit.

No credible comparative implementation-time, binary-size, or latency estimate was established. Cost is toolchains, dependency maintenance, and integration. Keeping telemetry services independent of UI types and leaving experimental JS out are the cheapest reversibility measures. This is engineering judgment based on the integration boundaries above.

## Proposed prototype and downstream use

These are proposed checks, not completed work or an approved backlog.

1. Pin a GPUI/component set and build/launch on all three OSes. Check visible text, clipboard, keyboard focus, scaling, and Linux display backends.
2. Run a CLI catalog/query command in the same executable without initializing the GUI. Check pipes, error codes, Ctrl-C, and Windows console behavior.
3. Make one styled screen with a robot/session list, SQL editor, results table, simple line chart, and recent-query list.
4. Test irregular timestamps, missing values, multiple recordings, and manual-offset overlays; measure responsiveness and memory with representative data.
5. Run queries in the background; verify cancellation and bounded result transfer. Table virtualization is not database paging.

If these pass, record adoption with `bmad-architecture` and capture visual/interaction rules with `bmad-ux`. If chart or platform work outweighs component benefits, use egui with the same design. The research feeds initiative R10/R11/R13/R14/R18 without changing their scope.

## Open questions

- Exact crate revisions, CPU architectures, OS minimums, and native build matrix?
- Can pinned GPUI charts express irregular telemetry time axes and gaps without custom plotting?
- Representative catalog/row/point counts and response targets?
- Does one binary work in both desktop and headless/Windows-console modes?
- Are constrained agent chart descriptions sufficient, or is scripted UI worth a later integration?

## Sources

Publication dates are unknown; accessed 2026-11-05. Medium confidence denotes primary documentation without independent runtime proof. High applies only to independently corroborated documented OS coverage.

| Ref | Supports | Publisher / source | Publication | Accessed | Confidence |
|---|---|---|---|---|---|
| [1] | GPUI platform, startup, churn | [Zed GPUI README](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md), [official examples](https://gpui.rs/examples/) | Unknown | 2026-11-05 | High for documented OS coverage; medium otherwise |
| [2] | Published-package discrepancy | [Zed gpui 0.2.2 README](https://docs.rs/crate/gpui/0.2.2/source/README.md) | Unknown | 2026-11-05 | Medium |
| [3] | License boundaries | [GPUI manifest](https://github.com/zed-industries/zed/blob/main/crates/gpui/Cargo.toml), [Zed README](https://github.com/zed-industries/zed) | Unknown | 2026-11-05 | Medium |
| [4] | Egui appearance, maintenance, license | [Egui maintainers](https://github.com/emilk/egui) | Unknown | 2026-11-05 | Medium |
| [5] | Native JS and limitations | [Longbridge shell README](https://github.com/longbridge/gpui-kit/blob/main/crates/shell/README.md), [architecture](https://github.com/longbridge/gpui-kit/blob/main/docs/gpui-shell.md) | Unknown | 2026-11-05 | Medium; status inconsistencies |
| [6] | Component model | [Longbridge GPUI Kit](https://github.com/longbridge/gpui-kit) | Unknown | 2026-11-05 | Medium |
| [7] | Eframe platform/startup | [Eframe README](https://github.com/emilk/egui/blob/main/crates/eframe/README.md), [run_native](https://docs.rs/eframe/latest/eframe/fn.run_native.html) | Unknown | 2026-11-05 | Medium |
| [8] | Tables, forms, SQL editor | [Longbridge table](https://gpui-kit.com/docs/components/data-table/), [input](https://github.com/longbridge/gpui-kit/blob/main/website/component/input.md), [editor](https://github.com/longbridge/gpui-kit/blob/main/website/component/editor.md), [manifest](https://github.com/longbridge/gpui-kit/blob/main/crates/component/Cargo.toml) | Unknown | 2026-11-05 | Medium |
| [9] | Charts and indexing | [Longbridge chart docs](https://github.com/longbridge/gpui-kit/blob/main/website/component/chart.md) | Unknown | 2026-11-05 | Medium |
| [10] | Egui table/editor/plots | [TableBody](https://docs.rs/egui_extras/latest/egui_extras/struct.TableBody.html), [TextEdit](https://docs.rs/egui/latest/egui/widgets/text_edit/struct.TextEdit.html), [SQL highlighting](https://docs.rs/egui_extras/latest/egui_extras/syntax_highlighting/index.html), [Plot](https://docs.rs/egui_plot/latest/egui_plot/struct.Plot.html) | Unknown | 2026-11-05 | Medium |
| [11] | Other JS/browser routes | [GPUIX](https://github.com/remorses/gpuix), [gpui-cef](https://github.com/bokuweb/gpui-cef), [Longbridge Wef](https://github.com/longbridge/wef) | Unknown | 2026-11-05 | Medium |
| [12] | Independent GPUI integration/CI | [Longbridge CI](https://github.com/longbridge/gpui-kit/blob/main/.github/workflows/ci.yml), [manifest](https://github.com/longbridge/gpui-kit/blob/main/Cargo.toml) | Unknown | 2026-11-05 | High for configured OS support only |

## Freshness

See generated `staleness.json` and the claim ledger. Publication dates are unknown; re-check compatibility and pinned APIs immediately before the prototype. The technical pack's compatibility freshness window is one month; any selection report older than two quarters needs refresh before adoption. No publication date is inferred from the access date.
