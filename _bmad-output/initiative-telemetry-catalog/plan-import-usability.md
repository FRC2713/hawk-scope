---
title: Simplify imports and show useful progress
type: bugfix
ticket: ''
created: 2026-11-12
status: in-review
baseline_revision: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="user-requested implementation">

## Intent

The import screen hides robot creation and progress below a long list, rereads files after session edits, and uses unnecessarily technical labels. Make importing logs easy to understand, responsive to edits, and visibly active while preserving catalog integrity. Apply concise language across the desktop, and make dropping files anywhere in the main application a clear route into the same import flow.

## Boundaries & Constraints

Use ordinary egui controls and idiomatic Rust. Preserve exact telemetry, explicit robot/session identities, duplicate ownership checks, cancellation, frozen run membership, and authoritative validation at import time. Cache inspection only for preview; never trust cached fingerprints to authorize publication. Removing a pending item deletes no source files or catalog records. Keep CLI compatibility. Preserve the existing README edits. Avoid lengthy private-log runs; use bounded synthetic fixtures. Do not update decoder dependencies merely for recency: the pinned wpilog-polars revision is already upstream HEAD as checked on 2026-11-12.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected behavior | Error handling |
|---|---|---|---|
| Creation | Many pending logs; create robot on one row | Form appears beside that row, name focused and visible; creation selects correct robot | Invalid input remains editable |
| Session edit | Files inspected; change destination or name | Reuse file inspection, refresh decision/ownership checks without rereading payloads | Invalid name/session disables affected import |
| Changed file | Preview cached, file changes before import | Fresh execution validates actual bytes and ownership | No stale approval or misleading success |
| Remove | Pending row removed with trash icon | Row disappears; remaining destinations and history stay correct | Running work cannot be removed |
| Progress | Several files, failure or cancellation mid-batch | Per-file state and visible summary; actual phase/count progress, accurate final outcomes | Never show failed/unattempted files as completed |
| Drop | Files dropped in Catalog or SQL | Same pending import window and file list as picker | Active work preserved; useful busy message |

</frozen-after-approval>

## Code Map

- `src/desktop/import_ui.rs`: grouped category list, bottom robot form, exclusion checkbox; `start_batch_import` discards phase callback. Keep outcomes/history and actual source-to-session resolution.
- `src/desktop.rs`: `Intake`, `Job`, review scheduling, polling, native app setup, global dropped-files intake. Preserve retirement of cancelled review jobs; no synchronous UI joins. Add cache/progress state with bounded update storage.
- `src/core/import/review.rs`: fingerprints currently cached within only one call; ownership/session validation mixed with file inspection. Provide reusable preview inspection while final execution remains fresh; cover run assignment checks too, since these can fingerprint again.
- `src/core/import.rs`: copying/hashing, prepare pass, telemetry write pass, existing phase callbacks. Add useful granular events without breaking existing phase consumers, and report checking/decoding/writing/saving truthfully. `prepare_fields` currently decodes all values, then `write_telemetry` decodes again.
- `src/desktop/tests.rs`, `tests/`: existing egui interaction and small fixture import tests; reuse harness and fixtures. Existing tests assert old labels and exclusion behavior; revise for requested removal semantics.
- `Cargo.toml`: dev profile disables debug symbols but remains unoptimized; decoder pinned to current upstream. Debug contributes but no measured speed ratio yet.
- `src/desktop/catalog.rs`, `library_ui.rs`, `query_ui.rs`: audit visible wording while retaining exact SQL names in technical details.

## Tasks & Acceptance

- [ ] Separate reusable preview inspection from destination validation; reuse unchanged file evidence across edits, invalidate on explicit recheck/new input as appropriate, always freshly validate execution.
- [ ] Simplify import list into stable input order with local status. Place robot creation locally, replace exclusion with accessible trash/remove action, disclose paths/header internals, use clear session choices.
- [ ] Carry progress to UI, display summary above scrolling content and file-local progress. Use determinate byte/record counts where known and animated phase indicators otherwise; include elapsed time and cancellation. Avoid fake percentages and unbounded channels.
- [ ] Enable native drops explicitly, show hover feedback, and test Catalog/SQL drop routing and busy behavior.
- [ ] Audit desktop copy using research below; add short durable UI writing guidance to AGENTS.md and update relevant README/UX documentation.
- [ ] Add focused regression tests for matrix behaviors, investigate performance with bounded synthetic measurement where practical, and explain debug overhead versus repeated reads and telemetry writing. Implement low-risk measured improvements only; do not weaken validation.

Acceptance:
- Given a long intake list, when creating a robot, then its form and focused name are visible without searching at the bottom.
- Given inspected files, when editing a session repeatedly, then no payload rereads occur and the correct ready state appears.
- Given an import, when copying/decoding/writing/saving, then the affected file and a visible summary show current activity until an actual final result.
- Given a pending entry, when its trash control is activated, then only that entry is removed and it can be added again.
- Given either main view, when files are dropped, then import opens with those files and preserves existing active work.
- Given the desktop copy audit, when reviewing common actions, then labels use short familiar action names and implementation details appear only when needed.

## Design Notes

Use “Import logs”, “New session”, “Existing session”, “Use log metadata”, “Session name”, “Remove from import”, “Checking files”, “Reading log”, “Saving”, and “Import”. Keep uncertainty/failure messages accurate but concise. Trash is a normal button with tooltip and accessibility name. Do not silently group loose logs into a shared recording.

Research: [OpenAI Astra style guidance](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6-astra) recommends explicit style requirements, familiar words, direct actions and avoidance of stock phrases. [Microsoft UI writing](https://learn.microsoft.com/en-us/windows/apps/design/style/writing-style) recommends concise action labels, familiar language and useful recovery. [NN/g progress guidance](https://www.nngroup.com/articles/progress-indicators/) recommends visible status and meaningful progress for waits. Apply these principles to app text rather than merely banning a word list.

## Implementation Notes

User directly requested these fixes; proceed under the session instruction authorizing reversible implementation without another permission gate. Only pre-existing dirty file is README.md from the user's previous request.

Implemented preview-only fingerprint/header caching with file length/mtime invalidation and fresh execution validation. Session edits still refresh catalog ownership and destination checks. Progress snapshots are bounded to one event per selected file; copy, decode, field creation, value reading, row writing, saving and terminal outcomes have explicit phases. Run members use execution group/member indices so duplicate paths cannot mix progress. Cancellation/publication semantics are retained.

The native running app used target/debug/hawk-scope.exe. Windows prevented Cargo replacing it, so the old executable was renamed within target/debug to hawk-scope-running-20261112.exe, preserving its running process and SQL buffer. This is an ignored build artifact, not a source change.

Upstream HEAD was checked with git ls-remote and equals the existing decoder pin. Debug Rust code is unoptimized; the importer additionally hashes/copies, validates observations, writes sparse DuckDB rows and commits. No release/debug timing ratio or large-log speedup is claimed. The performance change here removes destination-edit payload rereads; broader importer optimization needs phase measurements on representative logs.

## Plan Change Log

## Review Triage Log

- medium / patch: Copy progress was overwritten by Reading before each block, so the coalesced UI often lost available byte counts. Verified in import_assigned; emit Reading once before the copy loop.
- medium / patch: Run-folder indicators were emitted as an unlabeled block above member filenames. Verified in file_progress/import_rows; place each indicator with its file label so multi-file runs remain understandable.
- Follow-up inspection confirmed both patches resolve the findings; no remaining issues reported by the reviewer.
- medium / patch: The small-window interaction test exposed animated scrolling leaving the focused robot name offscreen. Switched the creation reveal to immediate scrolling; the focused visibility regression passes.
- medium / patch: Existing packaged CLI verification relied on the obsolete working-directory library default and touched the per-user library. The test now supplies a temporary --library path, and its isolated rerun passes. A synthetic Packaged import from the initial run remains in the default library; no existing library records were removed.

## Verification

- `cargo fmt --all -- --check`
- `cargo test --locked --features desktop --lib desktop::` (42 existing desktop and new interaction tests)
- `cargo test --locked --features desktop --lib rendered_mixed_batch_form_cancel_recovery_and_navigation` (after extending cache reuse to robot creation and import completion)
- `cargo test --locked --no-default-features --test batch_review --test catalog --test cli --test hoot --test regeneration --test import_progress` (affected core integration suites; private fixture tests remain ignored; suites may run separately)
- The initial broader no-default-features run also passed all 16 core unit tests, 3 CLI unit tests and 5 backup tests. Repeat only affected suites after fixes.
- `cargo build --locked --features desktop`
- Inspect native import layout at 800x560 and normal size when tooling permits. Record limits honestly if native drag/drop cannot be exercised.
