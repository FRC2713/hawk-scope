---
title: Make catalog browsing and import diagnostics usable
type: bugfix
ticket: ''
created: 2026-11-12
status: built
baseline_revision: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [AGENTS.md]
---

<frozen-after-approval reason="User requested these changes; implementation authorized in the current session">

## Intent

Make the current catalog and import workflow usable, and make slow imports diagnosable. Investigate future story coverage before changing behavior. Preserve the existing uncommitted usability work. Readable analytical views and signal mapping belong to future epic 3 candidates 3.1–3.2; report the robot/session naming gap and Bigdata comparison without implementing that query layer here.

## Boundaries & Constraints

Keep exact observations, robot isolation, durable identity, frozen Hoot run membership, cancellation and safe publication. Use existing egui controls, familiar labels and actual progress counts. Preserve all pre-existing changes. Do not run GUI-based benchmark experiments or unbounded private-log imports. Do not migrate storage in this usability change. User explicitly authorizes subagents and this multi-part scope; use separate file ownership where parallel work helps.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected behavior | Error handling |
|---|---|---|---|
| Browse | Tall window, many fields | Fields use available vertical space; tree groups robot, event or Practice, session | Search and selected-session reveal open necessary ancestors |
| Import success | Completed and duplicate files | Remove completed groups from pending list; retain concise results until dismissed | Keep failed/unattempted work; preserve frozen run groups on partial success |
| Recovery | Failed, cancelled or uncertain work | Import acts on remaining pending items; recovery actions appear only when needed | Never silently discard pending work or claim success |
| Diagnostics | Import succeeds, skips, fails or cancels | Disk log and Log tab retain per-file phase timing, bytes, counts, outcome | Logging failure is visible but does not fail imports; bounded UI log memory |

</frozen-after-approval>

## Code Map

- `src/desktop/catalog.rs`: fields table fixed 400px cap and outer scroll; robot branch currently has direct session children. Session::group supplies event or Practice.
- `src/desktop/import_ui.rs`: import actions and history rendering; Retry is based on any history, Recheck always displayed; Add files accepts both formats.
- `src/desktop.rs`: completion handling keeps all pending groups; history_context preserves execution association; top bar has separate Hoot run picker. View enum and central dispatch support new Log tab.
- `src/core/import.rs`: import_assigned is common per-source path. Phase callback covers copying, preparation, field creation, writing and publication. Fresh column per source field and appender per field explain sparse-write overhead. Do not log every record.
- `src/cli.rs`, `src/lib.rs`: initialize shared diagnostics for desktop and CLI without contaminating JSON stdout.
- `src/desktop/tests.rs`, `tests/import_progress.rs`, new focused diagnostics tests: preserve existing test harness and tiny generated fixtures.

## Tasks & Acceptance

- [x] Catalog: remove fixed field height cap and use available space with bounded scrolling. Group tree by event/Practice beneath robot while preserving search, expansion, keyboard selection and automatic reveal.
- [x] Import: put file/folder entry choices inside Import logs; label folder choice Add Hoot folder with explanation of grouped bus files. Use one Import action and contextual recheck after errors/cancellation. Remove fully completed groups from pending list; retain partial frozen runs for safe retry. Clear results on dismiss/close when idle, retaining pending work and failures. Do not let old result actions target reindexed groups.
- [x] Diagnostics: add bounded thread-safe in-memory log and persistent per-process file in application log directory, with visible file path and failure status. Add Log tab using existing egui controls. Capture startup/mode, background errors, and per-file import outcome, bytes, observations, fields, phase duration and throughput. Handle early failures/cancellation and avoid per-record disk writes. Disk retention must be bounded or rotated. Keep logs outside managed library/backup contents.
- [x] Performance: run bounded CLI comparison against wpilog-polars and inspect datalogtool CLI if available without launching windows; report semantic differences, build profiles and measurement limitations. A measured, narrow performance fix may follow separately; do not claim unmeasured speedup.

Acceptance criteria:
- Given a taller catalog window, when field count exceeds the viewport, then visible field rows increase and scroll remains bounded.
- Given sessions across events and practices, when searching or revealing a selected session, then robot and group ancestors show the correct session without merging event names with Practice.
- Given successful imports, when completion arrives, then those pending items disappear and a new batch does not show a spurious Retry action.
- Given a partial Hoot run, when one member fails, then retry retains the original frozen run identity and safe duplicate handling.
- Given a small imported log, when opening Log or inspecting disk output, then the same final summary reports actual bytes, observations, fields, elapsed time and outcome, including errors without corrupting CLI JSON.

## Implementation Notes

Use UI implementer for catalog/import files and desktop wiring; diagnostics implementer owns new diagnostics module, core import hooks and CLI initialization. Coordinate desktop tab wiring to avoid overlapping edits. Existing working tree is the user's current baseline; authorization to perform these requested fixes applies without discarding it.

## Plan Change Log

## Review Triage Log

## Verification

- `cargo fmt --all -- --check`
- `cargo test --locked --features desktop --lib desktop::`
- Focused diagnostics unit tests and `cargo test --locked --no-default-features --test import_progress --test batch_review --test cli`
- `cargo check --locked --features desktop`
- Bounded benchmark commands and outcomes recorded in implementation notes, with no claims about the user's three logs unless directly measured.

## Investigation evidence — 2026-11-12

Relevant UI stories 2.3, 2.5, and 2.6 have done plans; stale draft comments in tickets.toml are not completion evidence. No future story explicitly covers the requested catalog layout, grouping, completion cleanup, or diagnostic log. Epic 3 candidates 3.1 and 3.2 own analytical views and field mappings, but robot/session-name SQL remains an explicit refinement gap. The current UUID raw-query contract should remain internal/default-detail-level; Bigdata demonstrates readable robot/event/match predicates and field aliases while retaining internal identities. No query behavior changed here.

Bounded benchmark used the same real Q48 WPILog (1,507,328 bytes), fresh disposable libraries, CLI only. wpilog-polars release conversion measured 0.430 seconds wall (reported 0.340 total); existing Hawk Scope release import measured 18.373 seconds wall. Current optimized phase probe measured 26.097 seconds: writing/buffering 21.782, field creation 2.564, commit 0.829, decoding 0.006. These are individual measurements with different output semantics/builds, not a controlled speedup/regression claim. Polars produced 294 timestamp rows by 572 columns; Hawk preserved 27,643 observations across 581 field lifecycles. Hawk produced 104 Parquet files totaling 9,717,335 bytes; Polars produced one 577,981-byte file. The visible one-record progress increments come from final per-field buffers. The dominant bottleneck is repeated sparse telemetry publication, not parsing.

A bounded columnar/data-chunk writer is the recommended next performance change; ordinary append_rows and switching active appender columns still incur row loops/flushes. No speculative storage rewrite or import speedup is claimed. Story 2.11 accepted a prior timeout of this same fixture; no future throughput fix was found. datalogtool.exe was inspected for CLI evidence without launching it; ImGui/Export CSV strings were present and no obvious headless CLI identified.

Evidence artifacts remain in C:/Users/wtoth/AppData/Local/Temp/hawk-import-bench-aa1cbbf5b0ec489aa1d3a54e00d64ee5. Existing Hawk executable SHA-256: 60FA868C4F0D9F8ECF028813288528EED813C25E263427DD1B72C933F446D92F. Polars SHA-256: 18EC11BE2E82F976793847E368EA050C0626E9F3DB0FAC34966F1B90A4FF32FB. Current optimized phase probe SHA-256: 65ECA455BBFBD7C709E712884D93B14F325F73D641588928AC0A158510B25C5B. Temporary probe source removed after measurement.

### Quick review triage

- medium / patch: Recheck gated only on top-level review_error hid recovery for per-file Excluded states. Confirmed against review.rs and import UI; make recheck contextual to failed file review/attempts too.
- medium / patch: ImportTrace omitted terminal outcomes for batch preflight failure/cancellation before import_assigned. Confirmed reviewed execution returns these as successful batch envelopes; add per-file terminal diagnostics at those paths without duplicate processing summaries.
- Parent inspection: clear resolved historical failures on idle close when no pending groups remain; wait for nested group expansion before completing tree reveal; truncate long event headers. UI implementer addressed these.


### Review follow-up

Both medium findings were patched and rechecked independently by inspection; no directly introduced issues remained. Logging now records unprocessed preflight/cancelled/skipped inputs once with unknown statistics null. Recheck is available for unavailable non-user-excluded groups. Final diagnostics tests pass (2/2), including disk/memory parity and one terminal summary per skipped file. Production desktop build passed; subsequent cargo check passed without warnings after making the now-test-only reset helper conditional. Formatting and whitespace checks passed.

### Verification results

- `cargo test --locked --no-default-features --test diagnostics --test import_progress --test batch_review --test cli` with RUST_TEST_THREADS=1: all 39 passed (24 batch review, 10 CLI, 2 diagnostics, 3 progress). Final diagnostics rerun also passed both tests after early-outcome logging patches.
- `cargo build --locked --features desktop`: passed. The old reset helper became test-only after removing New batch; `cargo check --locked --features desktop` then passed without warnings.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- Independent quick review: two medium findings, both patched and confirmed resolved. Parent confirmed added retention/pruning, frozen partial-run membership, and phase summary paths against surrounding code.
- Rendered desktop tests verify increased field rows at taller height and separate event/Practice branches. No agent-operated native GUI inspection claimed.
- Existing uncommitted work was preserved. No storage-performance optimization or query-layer change claimed; these remain findings/recommendations above.

- Final library/desktop verification: serial `cargo test --locked --features desktop --lib -- --test-threads=1` passed 62/63; existing rendered mixed-batch journey hit its unchanged five-second barrier during concurrent integration workloads. Exact standalone rerun passed (25.68 seconds total), with no timeout increase. All 63 library tests have passing evidence, plus 39 integrations. No additional suite reruns needed.

Status: built. Requested UI/logging changes are implemented and reviewed; performance investigation and future-query coverage are recorded. Changes remain in the existing working tree alongside the user’s pre-existing work; no commit or push was made.
