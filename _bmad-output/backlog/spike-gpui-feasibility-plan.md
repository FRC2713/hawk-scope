---
title: 'GPUI feasibility prototype'
type: 'feature'
ticket: 1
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
context:
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/backlog/spike-gpui-feasibility.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Hawk Scope needs runtime evidence before choosing GPUI over egui. Existing work is source research and a Rust hello-world.

**Approach:** Build one small GPUI desktop/CLI prototype using deterministic telemetry and real SQL, test it locally, configure native three-OS builds, and record a conditional framework recommendation. The user authorized writing the ticket and delegating implementation together on 2026-11-06; no additional kickoff approval is needed.

## Boundaries & Constraints

**Always:** Preserve raw timestamps, label synthetic data, use numeric time and explicit line breaks, keep UI types outside the query layer, bound returned data, and distinguish configured/unrun checks from observed successes. The ticket supplies complete acceptance criteria and provisional layout.

**Never:** Build production ingestion, rename semantics, agent skills, JS UI, chat, or OpenRouter. Never claim all-platform success from one Windows build. Do not initialize git, push, publish, or acquire runners. A failed GPUI experiment is valid with diagnostics and a recommendation, not false completion.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Catalog query | Two robots, two sessions each | SQL and catalog expose robot/session identity | Explicit error |
| Bad SQL then recovery | Invalid query, then valid SQL | Error followed by successful result | CLI nonzero; GUI message |
| Empty query | Predicate matching no rows | Columns and empty result state | Not failure |
| Oversized result | More rows than explicit cap | Bounded rows and truncation flag | No unbounded transfer |
| Cancellation | Expensive query interrupted | Prompt cancellation and next query succeeds | Distinguishable cancelled result |
| Chart boundaries | Irregular times, null, reset, two recordings | Numeric spacing, broken lines, labeled series | Unsupported columns explained |
| Offset | Known offset on one recording | Shift plotted time only, raw values preserved | Reject invalid numeric input |

</frozen-after-approval>

## Code Map

- `Cargo.toml`, `Cargo.lock`, `src/main.rs`: existing package has no dependencies and only hello-world; replace with prototype dispatch.
- Registry `gpui-kit 0.9.0` bundles components/assets, uses exact `gpui-pre` and platform `0.3.11`; official hello-world uses `gpui_kit::application`, `init`, and `open_window`. Inspect downloaded crate APIs rather than older GPUI examples.
- `rusqlite 0.41.1` is available and requires Rust 1.89; use bundled native SQLite and interruption/hooks as appropriate. This is a spike query engine, not a production storage decision.
- Local Rust is 1.90 MSVC. Resolve exact required newer toolchain if dependencies need it, pin it for CI. No AGENTS.md or VCS exists here.
- Existing framework report at `../research-gpui-desktop-framework/research-gpui-desktop-framework.md` supplies egui baseline and source links; optional JS is excluded.

## Tasks & Acceptance

**Execution:**
- [x] `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` — pin coherent dependencies/toolchain, keep desktop default and CLI dispatch in same binary.
- [x] `src/data.rs`, `src/chart.rs`, `src/lib.rs` — deterministic four-session SQL fixture, bounded results, cancellation, numeric chart segments and offsets; test matrix rows.
- [x] `src/main.rs` — CLI catalog/query/help with JSON, errors and Ctrl-C; enter GUI only for desktop invocation.
- [x] `src/ui.rs` — styled sidebar, SQL editor, Run/Cancel, results, chart, history; run query work outside UI thread and allow recovery.
- [x] `.github/workflows/build.yml`, `README.md` — native Windows/Linux/macOS matrix, prerequisites, reproducible build and smoke commands, prototype limitations.
- [x] `tests/cli.rs` and module tests — behavior checks including output/error contracts and shared results.
- [x] `_bmad-output/initiative-telemetry-catalog/gpui-feasibility-results.md` — evidence table, measurements, screenshots if possible, exact failures and recommendation.

**Acceptance Criteria:**
- Given the pinned project, when native builds are attempted, then the report separates actual builds/launches from unavailable platforms and CI configuration.
- Given the synthetic catalog, when a session is selected and real SQL executes, then results, time-series chart, and rerunnable history form one workbench.
- Given the same executable, when invoked with catalog/query commands, then JSON and exit status work without GUI initialization, including pipes and interruption.
- Given irregular/reset/gap fixtures and a manual offset, when plotted, then coordinates and breaks match time while raw timestamps stay unchanged.
- Given a long query, when cancel is requested, then the desktop remains operable and another query works; result limits are visible.
- Given completed experiments, when reading the report, then a reviewer can reproduce results and identify every remaining adoption gate.

## Implementation Notes

- 2026-11-06: Fresh-context Ticket validation passed. Scope is one framework experiment spanning GUI/CLI/build evidence. Risk medium: a false positive would misdirect later architecture. Existing authorization covers implementation; proceed without redundant checkpoint approval.

- 2026-11-06: Implemented pinned Rust 1.96.0 / GPUI Kit 0.9.0 prototype. Windows native launch and workflow interactions observed; independent formatting, seven tests, build, and isolated-console Ctrl-C/recovery passed. Linux/macOS configured, unrun. Matrix audit: catalog/error/empty via catalog_and_recovery and CLI tests; bounds via bounds; cancellation via cancellation_and_recovery plus Windows interrupt smoke; chart boundaries/offset via both chart tests. See [results](../initiative-telemetry-catalog/gpui-feasibility-results.md). No VCS available; no commit created.

## Plan Change Log

## Review Triage Log

- 2026-11-06 quick review: 0 high, 2 medium, 0 low, 0 false, 0 maybe-false.
- Medium / patch — `src/chart.rs`: confirmed REAL gap markers become JSON floats and `as_i64().unwrap_or(0)` treats them as no gap. Accept finite numeric markers and report unsupported types; cover the SQL cast regression.
- Medium / patch — `src/ui.rs`: confirmed history reruns update SQL/results without changing catalog selection, while the heading presents that selection as the workbench's data context. Remove the session-specific heading; results retain explicit robot/session columns and chart labels.

- Resolution: Both patch findings fixed and inspected. Final full checks passed (5 library + 2 CLI tests), including the REAL gap regression; no review finding deferred. Platform/scale limitations remain explicit experiment outcomes.

## Design Notes

Use left catalog, main SQL/results/chart, compact history. Readable restrained styling; no full UX process for this approved provisional screen. Native chart components may require custom plotting for numeric x coordinates and gaps; prefer correctness and record the cost. Synthetic fixture sizes and measurements are evidence, not production performance commitments.

## Verification

- `cargo fmt --check` — formatting passes.
- `cargo test --locked` — matrix and CLI tests pass.
- `cargo build --locked` — default executable builds on available host.
- Run executable catalog/query commands, redirected output, invalid arguments/SQL, and interruption; record commands/outcomes.
- Launch desktop where possible; inspect selection, editor, invalid/empty results, query rerun, chart offset, and cancellation; capture screenshot. Unavailable UI observation remains explicit.
- Validate workflow matrix includes native Windows/Linux/macOS and record other-platform execution as unverified without runners.
