# GPUI components — round 2 targeted closure

All access dates: 2026-11-05. All publication dates: unknown. Primary sources only, retrieved this run. D = documented feature; I = inference; U = unresolved. Confidence high for documentation statements, no runtime verification. Read with components-r1.md; rounds are now complete.

## C8 — virtualized results and catalog tables
URL: https://gpui-kit.com/docs/components/data-table/ · Publisher: Longbridge · pub_date: unknown · confidence: high · class: D

Search-index retrieval of the official component page documents `DataTable`, `TableState`, `TableDelegate`, per-cell `render_td`, row/column/cell selection, custom rendering, context menus, keyboard navigation, resizing/moving/fixing columns, sorting, and infinite loading. Opening the page subsequently returned a redirect to `/component/data-table`; its indexed text was retrieved successfully. These are concrete building blocks for catalog and SQL result UI. Inline edit commit/cancel semantics, database paging, server-side sorting and memory bounds are not established here (U). Virtualization alone does not prove bounded backend/result memory (I).

## C9 — schema-field input
URL: https://raw.githubusercontent.com/longbridge/gpui-kit/main/website/component/input.md · Publisher: Longbridge · pub_date: unknown · confidence: high · class: D

Styled single-line Input supports validation closures, regex patterns, masks, readonly/disabled states, and Change/Enter/Focus/Blur events. The documentation directs multiline prose to Textarea and source code to Editor. Inference (I): editable schema fields can use these primitives; schema-level validation, migrations, persistence and transactional editing remain application responsibilities, not evidenced component functionality.

## C10 — SQL editor mechanism and dependency implications
URL: https://raw.githubusercontent.com/longbridge/gpui-kit/main/website/component/editor.md · Publisher: Longbridge · pub_date: unknown · confidence: high · class: D

Editor is the source-code control with highlighting, gutter, folding and decorations. `.language()` selects highlighting, and matching Cargo grammar features enable languages. Neither highlighting engine is default: Tree-sitter provides a syntax tree for structural behavior; syntect is regex-based. Documentation estimates all Tree-sitter grammars add tens of MB versus a few MB for syntect; these are publisher estimates, not measurements here. Editor source documentation changed in repeated fetches during this run; use an immutable revision for implementation.

URL: https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/Cargo.toml · Publisher: Longbridge · pub_date: unknown · confidence: high · class: D

Retrieved manifest identifies gpui-component 0.9.0 and explicitly defines `tree-sitter-sql = ["tree-sitter", "dep:tree-sitter-sequel"]`, included by the aggregate language feature. This establishes an optional SQL grammar dependency. Dialect coverage, schema-aware completion, query execution, diagnostics and semantic correctness still require proof (U); a grammar feature is not a complete SQL IDE.

## C11 — basic charts
URL: https://github.com/longbridge/gpui-kit/blob/main/website/component/chart.md · Publisher: Longbridge · pub_date: unknown · confidence: high · class: D

Official chart source documentation lists Line, Area, Bar, Pie, Radar, Candlestick and Sankey components, hover feedback and tooltips; supports custom tooltip content. Line/Area examples include linear/step interpolation, explicit y domain and reserved point count. Documentation warns point-indexed data must be contiguous or omitted items shift later points. Inference (I): basic plots are available without a browser; irregular telemetry timestamps, gaps, downsampling and high-rate streaming are not proven by this API or its examples and need representative-data validation.

## C12 — generated scripts and actual isolation boundary
URL: https://raw.githubusercontent.com/longbridge/gpui-kit/main/docs/gpui-shell.md · Publisher: Longbridge · pub_date: unknown · confidence: high for the retrieved claims; medium for consistency with current code · class: D

Architecture documentation explicitly labels shell experimental, with interfaces/capability semantics potentially changing in minor releases. It describes a selected Standard Runtime subset, not Node/browser compatibility, with no DOM, CommonJS or general Node module resolution. It documents per-call interrupts, memory limits, default-denied capabilities and bounded host operations. Crucially, it distinguishes policy, VM and OS-process boundaries: independent VMs share one native process and are not a security sandbox; truly untrusted scripts need a process boundary. It positions generated interfaces as an intended use.

Documentation conflict: this architecture page says dock engine bindings/styled component integration are missing in sections where the newer README documents their presence. Repeated reads also returned different line counts. Treat architecture status details as stale/unstable until checked against a pinned release; do not reconcile them by assuming either describes a tested build. Runtime/isolation claims remain documentation, not an audit.

## Decision-useful synthesis (inferences from C1–C12)

- Native catalog, forms, SQL input, virtualized results and basic charts have identifiable components. They do not remove the need for data flow, persistence, query and schema behavior.
- Agent-authored JS can mean native shell descriptions, a React/Solid native binding stack, or browser HTML/JS embedded in a WebView. These are different dependency, compatibility and isolation choices.
- For a Rust host adding optional generated panels, gpui-shell is the closest documented mechanism but experimental. Keep it optional and prove pinned API, resource bounds, host survival and process isolation requirements before depending on it.
- Binary size claims must be measured on the same application/configuration/OS. Optional grammar sets, JS runtime, native addon and browser distribution are separate footprint drivers evidenced above and in round 1.

No implementation performed. Research stopped after two rounds.
