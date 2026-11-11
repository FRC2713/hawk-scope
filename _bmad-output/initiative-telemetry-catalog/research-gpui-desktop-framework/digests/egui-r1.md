# egui / eframe comparator — round 1

Accessed: 2026-11-05. Primary-source research only; no project artifacts were read. Eight selected sources below. API documentation is moving `latest`; observed egui/eframe/egui_extras 0.37.0 and egui_plot 0.38.0. Search snippets showed an older plot version, so direct-open documentation takes precedence. Compatibility among selected crate versions is not established by version numbers alone.

## Source register

All publication dates are unknown (no explicit publication date retrieved). Publisher for S1/S2/S6: Emil Ernerfeldt and egui contributors, GitHub. Publisher for S3/S4/S5/S8: egui contributors, API documentation hosted by docs.rs. Publisher for S7: egui_plot contributors, API documentation hosted by docs.rs. All accessed 2026-11-05.

| ID | URL | Source class |
|---|---|---|
| S1 | https://github.com/emilk/egui | Primary maintainer README |
| S2 | https://github.com/emilk/egui/blob/main/crates/eframe/README.md | Primary maintainer README |
| S3 | https://docs.rs/eframe/latest/eframe/fn.run_native.html | Primary API documentation |
| S4 | https://docs.rs/egui_extras/latest/egui_extras/struct.TableBody.html | Primary API documentation |
| S5 | https://docs.rs/egui/latest/egui/widgets/text_edit/struct.TextEdit.html | Primary API documentation |
| S6 | https://github.com/emilk/eframe_template | Primary official template |
| S7 | https://docs.rs/egui_plot/latest/egui_plot/struct.Plot.html | Primary API documentation |
| S8 | https://docs.rs/egui_extras/latest/egui_extras/syntax_highlighting/index.html | Primary API documentation |

## Evidence and implications

1. **Desktop coverage** (documented fact; high confidence): eframe explicitly supports native Linux, Mac, Windows, and Android and Wasm. It supplies native egui-winit integration; current README defaults to wgpu, with glow opt-in. [S2](https://github.com/emilk/egui/blob/main/crates/eframe/README.md).

2. **Build setup** (documented fact; high): eframe README requires edition 2024 or workspace resolver 2; Linux example dependencies are libxcb-render0-dev, libxcb-shape0-dev, libxcb-xfixes0-dev, libxkbcommon-dev, libssl-dev. [S2](https://github.com/emilk/egui/blob/main/crates/eframe/README.md). Official template runs using `cargo run --release` and additionally lists a Fedora-specific dependency command. [S6](https://github.com/emilk/eframe_template). These are upstream setup instructions, not a verified minimal dependency inventory or a completed Windows/macOS build.

3. **Same-binary CLI** (engineering inference; medium): `run_native` is a normal function invoked from `main`, so argument dispatch can plausibly execute CLI work before choosing to start GUI. It can fail initializing a graphics context. [S3](https://docs.rs/eframe/latest/eframe/fn.run_native.html). This does not establish headless loading behavior, Windows console behavior, startup size, or absence of graphics-related dynamic dependencies. Validate those in the intended binary and packaging configuration.

4. **Catalog tables** (documented fact; high): `TableBody::rows` and `heterogeneous_rows` render visible rows only; individual `row` calls are explicitly less performant. Fixed-height and variable-height strategies are provided, with a 10,000-row example. [S4](https://docs.rs/egui_extras/latest/egui_extras/struct.TableBody.html). **Implication** (inference; medium): large result/catalog tables need not render every row, but the evidence does not establish database pagination, sorting, filtering, column virtualization, or target workload performance.

5. **Basic SQL editor** (documented fact; high): `TextEdit` offers single/multiline editing; `code_editor` selects monospace and makes Tab insert tabs by locking focus; a custom `layouter` hook is exposed. [S5](https://docs.rs/egui/latest/egui/widgets/text_edit/struct.TextEdit.html). Extras offers syntax highlighting with optional syntect and a simpler fallback explicitly including SQL. [S8](https://docs.rs/egui_extras/latest/egui_extras/syntax_highlighting/index.html). **Implication** (inference; medium): a basic query editor is supported by documented primitives. SQL completion, diagnostics, schema-aware editing, and large-document editor behavior were not established.

6. **Schema editing and query history** (inference; medium): text-edit primitives and tables can compose forms and history lists. [S4](https://docs.rs/egui_extras/latest/egui_extras/struct.TableBody.html), [S5](https://docs.rs/egui/latest/egui/widgets/text_edit/struct.TextEdit.html). eframe startup documentation supports restoring app state through storage with persistence enabled. [S3](https://docs.rs/eframe/latest/eframe/fn.run_native.html). Domain validation, SQL execution, migrations, durable history policy, and error handling still require application design; these sources do not demonstrate a ready-made database workbench.

7. **Basic charts** (documented fact; high): egui_plot supports multiple lines and points and exposes zoom, drag, scroll, legend, custom axis formatter, linked axes/cursors, and crosshair controls. [S7](https://docs.rs/egui_plot/latest/egui_plot/struct.Plot.html). **Implication** (inference; medium): requirements limited to basic interactive line charts have a direct ecosystem component. No retrieved benchmark establishes millions-of-points rendering; downsampling and streaming cost remain prototype questions.

8. **Maintenance / async integration** (documented fact; high): upstream warns upgrades can break applications. It directs long-running work away from the GUI thread and suggests channels, shared state, promises, or watch channels; eframe has materially more dependencies than egui itself. [S1](https://github.com/emilk/egui). **Implication** (inference; medium): background query execution and explicit result/state transfer are part of integration work; version upgrades need a budget.

9. **Appearance is not predetermined** (documented fact + inference; high/medium): upstream says colors, spacing, fonts, and sizes are customizable, while describing customization as less powerful than CSS and saying native-looking UI is not its goal. [S1](https://github.com/emilk/egui). Therefore an unattractive prior implementation is insufficient evidence that the framework cannot meet a designed visual target; a styled specimen is the appropriate evaluation.

10. **Licensing** (documented fact; high): egui repository states MIT OR Apache-2.0; default fonts have their own listed licenses. [S1](https://github.com/emilk/egui). This is not a transitive dependency/license audit of the shipped application.

## Comparator conclusion

Based on documented platform integration, virtual table rows, basic editor/highlighting primitives, and plotting, egui/eframe is a credible Rust desktop baseline for this feature set (inference, medium; S2–S8). This research alone cannot rank it against GPUI: no GPUI sources or comparative implementation measurements were examined here. Evaluate both with the same styled catalog/query/history/chart specimen, native build matrix, keyboard behavior, and same-binary CLI/headless smoke test. No empirical claims about speed, visual quality, development hours, or distribution size are made.

## Unresolved validation

- Exact Rust minimum version and Windows/macOS build prerequisites were not established from selected sources.
- Matching egui_plot/egui versions need manifest verification before implementation.
- GPU/driver compatibility, artifact size, installer/signing requirements, Windows console semantics, accessibility behavior, and query cancellation require targeted implementation evidence.
