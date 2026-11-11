# Independent capability verification — round 1

Accessed: 2026-11-05. Publication dates: unknown for all sources below. Bounded pass: six tool calls including reading the two claim digests and writing this file. No local compilation, application launch, benchmark, or successful CI-run log inspected. Main-branch evidence is mutable. Original claims in `platform-r1.md` and `egui-r1.md` are unchanged.

## Method and independence

The named digests supplied claims to test, not evidence. Conclusions below use online material retrieved this run. **Verified** means agreement from a different publisher's underlying documentation/configuration/implementation within the stated scope; it does not mean this investigator compiled or ran the program. Multiple URLs from one publisher count as one evidence family. Unchecked claims retain their original documented/inferred status and do not acquire independent verification here.

## GPUI desktop platforms

**Status: verified as documented support and independently configured native three-OS CI; not verified as a successful compiled/runtime result.** This corroborates the limited platform-support direction of platform P1/P4/P8, not all their details.

Longbridge's current repository, retrieved through the gpui-component README URL, identifies itself as GPUI Kit and explicitly lists macOS, Windows, and Linux. Its CI defines native macOS, Ubuntu, and Windows test runners invoking workspace tests. The dedicated rendering-test step excludes Windows. Consequently, configured Windows tests must not be promoted into evidence of successful Windows rendering. [Longbridge README](https://raw.githubusercontent.com/longbridge/gpui-component/main/README.md), [Longbridge CI](https://raw.githubusercontent.com/longbridge/gpui-kit/main/.github/workflows/ci.yml).

Its manifest pins `gpui-pre` and `gpui-pre-platform` to `=0.3.11`, with font-kit, X11, Wayland, and runtime shaders on the platform dependency; it also defines optional GPUI Fast dependencies. Thus this is a separate publisher integrating GPUI snapshots, not an independent proof for registry `gpui 0.2.2` or arbitrary Zed main revisions. The manifest comments explain that moving snapshot requirements previously broke component compilation and require exact pins. [Longbridge manifest](https://raw.githubusercontent.com/longbridge/gpui-kit/main/Cargo.toml).

**Remaining unverified:** exact chosen dependency set compiling on all three OSes; packaged application launch; Windows visual correctness; current CI success; cross-compilation from one host; minimum toolchain/runtime dependency lists; rendering backend identities; CLI/headless behavior; licensing conclusions. The independently retrieved configuration supports the proposed native matrix and exact-version gate, not removal of those gates.

## egui component capabilities

**Status: partially verified at application-source level for basic time-series line plotting; full claim 7 remains unverified independently.** A different publisher, vortex314, describes an MQTT/Redis dashboard with graphs. Its actual plot widget receives publication events, adds values to a time series, converts samples into `egui_plot::PlotPoints`, constructs a line and plot, enables axes/grid, and passes the line to the plot UI. This independently corroborates basic application integration of egui_plot. It does not verify every legend/zoom/cursor/linked-axis feature listed in claim 7. [Dashboard publisher README](https://github.com/vortex314/egui-dashboard), [plot implementation](https://raw.githubusercontent.com/vortex314/egui-dashboard/main/src/widgets/plot.rs).

The dashboard manifest uses egui/eframe/egui_extras/egui_plot 0.28.1 and includes local path dependencies. It therefore cannot establish compatibility for the newer versions in the comparator digest or reproducibility from a standalone checkout. No build or performance result was checked. [Dashboard manifest](https://raw.githubusercontent.com/vortex314/egui-dashboard/main/Cargo.toml).

**Status: unverified independently in this bounded pass** for claim 4's visible-only table rendering; claim 5's SQL editor/highlighting combination; claim 6's schema/history composition; current three-OS eframe builds; and appearance/maintenance/licensing details. These remain supported, where stated, by the original upstream documentation only. This pass neither contradicts them nor upgrades them to independent implementation findings.

## Retrieval limits

Longbridge's workflow-directory API endpoint could not be retrieved; direct CI source succeeded. Two guessed Rerun time-series source paths returned 404. Rerun's retrieved README alone did not identify the specific egui component implementation, so it supplied no verification conclusion: https://raw.githubusercontent.com/rerun-io/rerun/main/README.md. Search results from egui's own documentation were not treated as independent confirmation. No speed, scale, visual quality, product maturity, or relative framework ranking follows from this pass.
