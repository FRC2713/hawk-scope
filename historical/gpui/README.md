# Hawk Scope GPUI feasibility prototype

This is a synthetic framework experiment, not production log ingestion. One executable opens a native GPUI workbench by default and dispatches CLI commands before any GUI initialization. SQLite is the spike query engine, not an architecture commitment.

## Reproduce

Install Rustup and the native compiler prerequisites below. `rust-toolchain.toml` selects **Rust 1.96.0** with rustfmt. `Cargo.lock` locks the complete dependency graph. Direct pins are GPUI Kit 0.9.0 (GPUI pre/platform 0.3.11, component/base/assets 0.9.0), rusqlite 0.41.1 with bundled SQLite, serde 1.0.228, serde_json 1.0.145, and ctrlc 3.5.1. Rust 1.90 fails on GPUI's use of `slice_as_array`.

```text
cargo fmt --check
cargo test --locked
cargo build --locked
cargo run --locked -- desktop
cargo run --locked -- catalog
cargo run --locked -- query "SELECT robot, session, count(*) FROM telemetry GROUP BY robot, session"
```

Use `target/debug/hawk-scope.exe` on Windows or `target/debug/hawk-scope` elsewhere to avoid Cargo build messages when scripting. Example PowerShell smoke checks:

```powershell
./target/debug/hawk-scope.exe catalog > catalog.json
Get-Content catalog.json | ConvertFrom-Json
./target/debug/hawk-scope.exe query 'SELECT * FROM telemetry WHERE 0'
./target/debug/hawk-scope.exe query 'invalid SQL'
$LASTEXITCODE # 1
./target/debug/hawk-scope.exe unknown
$LASTEXITCODE # 2
./target/debug/hawk-scope.exe query 'WITH RECURSIVE n(x) AS (VALUES(0) UNION ALL SELECT x+1 FROM n WHERE x<1000000000) SELECT sum(x) FROM n'
# Press Ctrl-C. JSON error kind=cancelled, exit 130.
python tests/windows_interrupt.py # automated isolated-console CTRL_C_EVENT + recovery check
```

Successful CLI output is one JSON object with `synthetic`, `columns`, `rows`, `truncated`, `row_limit`, `byte_limit`, and `elapsed_ms`. Errors go to stderr as JSON and exit nonzero. `--help` is plain text. The Windows executable uses the console subsystem so pipes and Ctrl-C work; desktop launches may retain a console. No display is opened for CLI commands.

## Workbench and fixture

Select a session, edit SQL, and Run. Recent queries rerun on click. Use **Slow query demo**, then **Cancel**, then **Chart fixture** to check recovery. Work is dispatched to GPUI's background executor; only one query runs at a time. History holds the last eight SQL strings in memory.

`telemetry` contains 64 deterministic rows: two robots (`alpha`, `beta`), two sessions per robot, two recordings (`A`, `B`) per session, eight samples each. Columns are `robot`, `session`, `recording`, `seq`, `time_s`, `value`, `gap`. Within each recording, raw times are `0, 0.1, 1.7, 2, 3, 3.2, 0, 0.4`; `value` is null at time 2, `gap=1` at 3.2, and the next time resets to 0. B values have +0.5 bias. Every query uses a fresh in-memory read-only fixture.

The telemetry chart uses GPUI Kit `Plot`, `ScaleLinear<f64>`, one `Line` per segment, `PlotAxis`, `Grid`, and the Kit tooltip lifecycle. Return `recording`, `time_s`, `value`, `gap` (plus `robot`/`session` to disambiguate), ordered by recording and acquisition sequence. Numeric elapsed time spacing, null/gap/reset breaks, and singleton dots are preserved. B offset starts at +2 seconds and changes plotted coordinates only. Raw query rows remain unchanged. Hover within 30 pixels of a visible sample for source, value, raw time, and aligned time. A contrasting Kit Grid crosshair follows that sample. Unsupported schemas and overflowing domains show an explanation.

**App viewport** Zoom +/-, Pan left/right and Reset are application-owned numeric domain controls, not native Kit zoom/pan. The separate **stock Kit LineChart** uses eight regular synthetic samples explicitly labeled by sample index, with built-in axes, dots, tooltip, grid and reference line. Toggle Grid, Curve and Reference to exercise its APIs. This point-indexed demo is not used for irregular telemetry. Scroll the workbench to see both sections and history. There is no custom canvas fallback; production decimation, linked cursors and native gesture zoom remain unimplemented.

Results cap at **500 rows and 1 MiB of serialized row data**, with a visible truncation flag. SQLite additionally limits individual values/SQL to 64 KiB and columns to 32. These bound result transfer, not all SQLite working memory: sorts, joins and recursive queries may consume more until cancelled. Rendered cells clip long values; the JSON CLI preserves text. The table is a simple bounded scroll container, not a production virtualized grid.

## Native build paths

| Runner | CPU/target | Prerequisites |
|---|---|---|
| Windows 2022 | x86_64-pc-windows-msvc | Visual Studio Build Tools C++ workload, Windows SDK; Windows GPU/DirectX for GUI |
| Ubuntu 24.04 | x86_64-unknown-linux-gnu | C/C++ tools, clang, cmake, pkg-config; ALSA, fontconfig/freetype, X11/XCB/xkbcommon, Wayland, Vulkan, OpenSSL, zstd development packages (exact apt command in workflow); display + GPU for GUI |
| macOS 14 | aarch64-apple-darwin | Xcode command-line tools, SDK, Metal-capable desktop for GUI |

`.github/workflows/build.yml` configures native build/test/CLI jobs. It has not been submitted to runners as part of this local spike. This matrix is provisional and does not establish release minimum OS versions. See the evidence report `_bmad-output/initiative-telemetry-catalog/gpui-feasibility-results.md` in git history for observed outcomes and adoption gates.
