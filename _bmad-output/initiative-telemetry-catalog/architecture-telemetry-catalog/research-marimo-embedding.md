# Marimo embedding feasibility for Hawk Scope

Reviewed 2026-11-09. Documentation research only: no embedding prototype, package installation or runtime validation performed. Marimo and Wry remain candidates, not adopted dependencies. Existing egui/eframe direction, offline operation and shared telemetry semantics remain binding.

**Finding:** embedding is feasible, but making marimo a seamless cross-platform egui panel is not a small configuration change. The easiest useful integration is a Hawk Scope action that manages a local marimo process and opens its notebook in the system browser. A native embedded panel can follow if that workflow proves valuable. Remote self-hosting is a separate deployment choice and moves notebook compute to the host.

| Approach | Qualitative effort (engineering judgment) | Fit / main cost |
| --- | --- | --- |
| Managed local marimo, system browser | Low for a developer proof; medium for reliable packaged delivery | Preserves analyst-local compute; no native webview integration. Still needs Python/dependency provisioning, lifecycle and a data adapter. |
| Managed local marimo, webview inside egui | Medium for a Windows proof; high for polished three-platform delivery | Same notebook runtime plus native window/event-loop integration, focus, DPI, clipboard, downloads and Linux display-server differences. |
| Remote self-hosted marimo, browser or embedded webview | Low for one trusted notebook demo; medium/high for supported team sharing | Central runtime and data access simplify client installs; hosting, authorization, concurrent sessions and copy/extend workflow remain product work. Embedded display still incurs webview costs. Does not satisfy offline use by itself. |

These are relative estimates, not measured schedules.

## Verified capabilities and limitations

Marimo documents remote edit servers and interactive app servers. `marimo run` disables notebook code editing; `marimo edit` permits authoring. Deployment supports a base URL, health endpoints and WebSockets. Experimental SSE is available, but editor terminal/language-server features still need WebSockets. These are useful primitives for a managed subprocess or reverse proxy. [Deployment documentation](https://docs.marimo.io/guides/deploying/)

Marimo explicitly supports embedding notebook presentations in webpages, including self-hosted WebAssembly exports and individual cell outputs. Its iframe guide specifies script permissions and optional permissions for persistent browser storage, downloads, popups and forms. This demonstrates embedding support, not a verified turnkey full-editor integration in an egui app. A native webview can navigate directly to marimo, avoiding an extra iframe. If a wrapper page uses an iframe, deployed response headers, cookie policy and login redirects must also permit that arrangement; this review did not test a live deployment's headers. [Embedding guide](https://docs.marimo.io/guides/publishing/embedding/), [browser framing rules](https://github.com/mdn/content/blob/main/files/en-us/web/http/reference/headers/content-security-policy/frame-ancestors/index.md)

Token/password protection is available, and custom authentication can be added through ASGI middleware. It is not a complete built-in team authorization system. Tokens can appear in startup URLs/logs; the supervisor should suppress or redact those logs. Published analysis access and permission to edit/copy source need an explicit product workflow. [Authentication](https://docs.marimo.io/guides/deploying/authentication/), [ASGI integration](https://docs.marimo.io/guides/deploying/programmatically/)

Eframe's current documentation exposes the underlying winit window and native window/display handles. Wry can create a child webview on Windows, macOS and Linux X11. Its ordinary child-window path does not support Wayland; Wry recommends GTK-container integration for both X11 and Wayland. Linux also requires WebKitGTK and GTK event-loop processing alongside non-GTK windowing. Therefore a simple Wry child view is a plausible Windows/macOS/X11 experiment, but not evidence of a finished cross-platform egui widget. Current docs observed eframe 0.37.0 and Wry 0.57.1; these are observations, not selected compatible pins. [Eframe Frame API](https://docs.rs/eframe/latest/eframe/struct.Frame.html), [Wry platform/child-view documentation](https://docs.rs/wry/latest/wry/)

Marimo supports project environments and per-notebook environments with inline dependency metadata, using tools such as uv or Pixi. This helps package reproducibility but does not eliminate Python distribution and platform-specific dependency work. For offline delivery, pre-provision the chosen interpreter, packages and any database extensions; do not assume first-use downloads will succeed. The supervisor must handle readiness, ports, crashes, cancellation, saving and child-process shutdown. These lifecycle obligations are our integration inference, not a marimo guarantee. [Package management](https://docs.marimo.io/guides/package_management/)

Browser-only WebAssembly execution is another route, but it has a different package/runtime environment and browser data-access constraints. Native Python compatibility does not establish DuckLake-extension or private S3/catalog compatibility in that environment. Evaluate WASM separately, especially for small published extracts; do not use it as the default shortcut to offline telemetry analysis. [WebAssembly guide](https://docs.marimo.io/guides/wasm/)

## Data and analysis handoff

Marimo accepts a custom DuckDB connection and can use SQL results in Python. Its SQL documentation includes S3 Parquet queries. That establishes a viable connection mechanism, not a complete Hawk Scope connector or approved DuckLake topology. [SQL integration](https://docs.marimo.io/guides/working_with_data/sql/)

**Proposed integration boundary:** expose Hawk Scope's common query/interpretation contract to notebooks through a small adapter. Initially, an adapter could invoke the headless CLI and receive typed results plus context, or use a narrowly scoped local API. Choose after evaluating result sizes and cancellation. A Python/DuckDB connection is attractive only if the same published views and metadata snapshot rules can be supplied without independently reimplementing field renames, alignment and continuity logic in notebooks. Direct bucket reads bypassing those rules are not a sufficient integration.

An analysis handoff should carry notebook source, dependency lock information, selected robot/session identities, explanatory context and provenance identifying the data and interpretation used. Exact historical reruns additionally require retained inputs/revisions; a notebook file alone cannot promise that. Keep credentials outside the shared document. Copy/extend should create a new analysis rather than overwrite the published original. These are proposed Hawk Scope requirements, not features verified as automatic in self-hosted marimo.

## Smallest useful spike

Start with one local notebook and a managed browser launch, then compare the same URL in a minimal egui/Wry panel. Do not first build a hosting platform or rewrite the desktop shell.

1. Launch a pinned marimo environment on loopback, pass a selected robot/session context, wait for readiness, and open the notebook. Use a small representative query fixture through the proposed shared adapter.
2. Show narrative, a SQL result, a chart and one interactive parameter; save, close and reopen the analysis. Copy it and change the copy without changing the original.
3. Disconnect networking after provisioning and repeat against local data; report missing remote inputs clearly.
4. Compare notebook and CLI results on rename/alignment/reset fixtures. Verify timestamp/identifier precision and that in-flight results retain consistent interpretation inputs.
5. Verify startup failure, port collision, cancellation, interpreter failure and app exit leave a recoverable notebook and no orphan runtime. Record startup latency, package size and memory rather than invent budgets.
6. For embedding specifically, verify resize/DPI, text input, focus traversal, shortcuts, clipboard, downloads and links on Windows/macOS/Linux X11; either prove a Wayland route or retain the browser fallback. Do not describe X11 success as universal Linux embedding.
7. For the later hosted phase, run the same notebook behind the intended authentication/proxy, verify WebSockets and recipient read/interact/copy/extend behavior. Confirm concurrent sessions and distinguish original published outputs from reruns on updated data.

**Recommendation:** retain a notebook-adapter boundary in the architecture, evaluate marimo with managed browser launch first, and leave native embedding optional until its cross-platform benefit outweighs its integration cost. Browser-link sharing does not require embedding the editor in Hawk Scope.
