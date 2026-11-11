# GPUI components and JavaScript routes — round 1

Access date for every source/claim: 2026-11-05. Primary documentation retrieved this run only; no project files used as evidence. Publication dates are unknown unless stated. Confidence measures fidelity to documentation, not independent runtime verification. Class D = documented capability; V = vendor performance/maturity assertion; I = inference; U = unresolved.

## Source register and claims

### C1 — GPUI core
URL: https://gpui.rs/examples/ · Publisher: GPUI/Zed · pub_date: unknown · confidence: high · class: D

GPUI is a Rust framework drawing its own GPU interface; it does not supply a browser DOM or automatically use platform widgets. The page names Metal/macOS, DirectX 11/Windows and wgpu/Linux with X11 or Wayland. It describes application state, events, layout and input; custom accessibility remains the application's responsibility. Thus “GPUI supports arbitrary JavaScript UI” is too broad as a statement about core GPUI (I): the routes below add distinct runtimes or browser engines.

### C2 — GPUI Kit / gpui-component
URL: https://github.com/longbridge/gpui-kit · Publisher: Longbridge · pub_date: unknown · confidence: high for documented features, medium for performance claims · class: D/V

Current repository distinguishes `gpui-base` (unstyled behavior), `gpui-component` (styled controls), and `gpui-shell` (Rust-hosted JavaScript). `gpui-kit` is their facade; default features include components and icons. Documentation lists virtualized tables with resizing, fixed columns, sorting and cell selection, variable-size virtual lists, code editor with Tree-sitter and LSP features, serializable docking, rich content and charts. It claims hundreds of thousands of table rows and 200K editor lines; these are publisher claims, not measured here. It claims one codebase for macOS, Windows and Linux and says the framework powers Longbridge Pro.

Fit inference (I): catalogs/results have plausible native table/list building blocks; editable schemas still require application validation and persistence; SQL execution and database semantics are not demonstrated by these UI features. No benchmark or SQL-specific editor behavior established here.

### C3 — gpui-shell
URL: https://github.com/longbridge/gpui-kit/blob/main/crates/shell/README.md · Publisher: Longbridge · pub_date: unknown · confidence: high · class: D

This is an actual route to script-defined native GPUI panels: JavaScript builds descriptions replayed by Rust into GPUI elements. It ships QuickJS via `rquickjs`; no DOM, HTML/CSS or Node.js. Host grants capabilities; styled component module is available through the default `components` feature. A WebView can be one element. README explicitly calls the crate milestone M0, a feasibility baseline without stable interface, with contribution registry/PluginManager CLI gaps despite a working standalone path. It also documents prebuilt macOS/Linux/Windows runtime releases, `cargo install ... 0.9.0`, and app bundling into platform packages.

Inference (I): closest architectural match for adding agent-authored panels to an existing Rust GPUI app. Generated scripts must target its API, not arbitrary browser UI. Shipping a JS VM is an additional runtime dependency; size, execution limits and isolation remain unmeasured.

### C4 — GPUIX
URL: https://raw.githubusercontent.com/remorses/gpuix/main/README.md · Publisher: remorses/GPUIX · pub_date: unknown · confidence: high · class: D

React/Solid TypeScript trees render through native GPUI using Node-API bindings, without a WebView/DOM. Bun or Node can run applications; compiled Bun bundles carry the renderer without a separately installed runtime. Hermes packaging is also documented, with a separate native addon file. The project explicitly warns it is pre-1.0 and adapter/native versions must match exactly. Desktop event-loop documentation covers macOS, Windows and Linux (Wayland/X11); Linux headless GPU testing remains absent in its documented test matrix. Packaging examples are host-OS specific. README gives 82 MB Bun chat versus 34 MB Hermes counter examples; these are different example applications, not an apples-to-apples performance comparison or product-size prediction.

Inference (I): JS-authored native applications are real, but this is a separate binding stack; arbitrary DOM-dependent npm components are not established as compatible.

### C5 — gpui-cef
URL: https://github.com/bokuweb/gpui-cef · Publisher: bokuweb · pub_date: unknown · confidence: high · class: D

Despite its name, the documented macOS backend is offscreen Chromium CEF 151 composited as a GPUI element; Windows uses wry/WebView2 as a native child window always above GPUI drawing. Its README expressly states the Windows backend has never been run, although CI compiles/lints it. The listed platform matrix has no Linux backend. Layout includes a CEF helper executable and macOS bundle assembly. It discusses CEF child-process sandbox initialization and message pumping. Therefore browser-based HTML/JS is a distinct integration from script-defined native widgets; Windows runtime/composition reliability is unproved, and this is not evidence of production-ready cross-platform embedding (I).

### C6 — Wef
URL: https://github.com/longbridge/wef · Publisher: Longbridge · pub_date: unknown · confidence: high for documentation, medium for practical support · class: D/V

Wef documents CEF3 offscreen rendering, a Rust–JavaScript bridge and multiprocess architecture, claiming macOS/Windows/Linux support. Setup requires CEF binary distribution, downloaded by `cargo-wef`; listed development dependencies include Linux glib/pkg-config, Windows Visual Studio Build Tools, macOS Xcode tools. README has version 0.6.0 examples. No measured footprint or runtime validation retrieved. Inference (I): this route entails browser distribution and helper-process packaging rather than preserving a browser-free application.

### C7 — GPUI Kit release notes
URL: https://github.com/longbridge/gpui-kit/releases · Publisher: Longbridge · pub_date: unknown (release heading v0.8.0 observed) · confidence: high · class: D

v0.8.0 notes document shell runtime installation/scaffolding/bundling and `gpui-webview` support on macOS, Windows and Linux X11/XWayland. They describe GPUI Fast overlays on macOS/Linux; default backend pinned to gpui-pre 0.3.9 and optional GPUI Fast 0.1.10. Notes also identify `gpui-wry` as standalone WebView integration. Release naming/version differs from main README examples, so pinning and matching documentation to a tested release is necessary (I), not assuming every main-branch capability exists in a selected crate version.

## Proof still needed

- Confirm actual table editing API, SQL language support and chart types from component documentation/source (next round).
- Build selected pinned versions on intended OSes; validate IME, focus, clipboard, keyboard navigation, accessibility and virtualization with representative result shapes.
- Separate table rendering tests from query cancellation, pagination, decoding and memory ownership tests.
- For generated native JS panels, demonstrate mounting/unmounting, capability restriction, timeout/memory limits, malformed scripts and host survival. Capability claims alone do not prove a security boundary.
- For browser UI, demonstrate local asset loading, bridge policy, overlay clipping, subprocess lifecycle, offline deployment and packaged size. gpui-cef Windows needs actual runtime proof.

Research only; no implementation or runtime tests performed.
