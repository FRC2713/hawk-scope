---
title: Use last recorded match metadata
type: bugfix
ticket: ''
created: '2026-11-13'
status: built
baseline_revision: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
context: []
---

<frozen-after-approval>
## Intent

Changing match metadata currently rejects otherwise readable logs. Use the last recorded value for each authoritative match field, across recognized topic prefixes, including empty and zero values. Preserve all telemetry observations and existing session assignment behavior.
</frozen-after-approval>

## Implementation Notes

Small change to metadata extraction and compact catalog fixtures; oneshot route. Existing unrelated workspace edits must remain intact and uncommitted. Last means file record order, including ties in timestamps.

Implemented last-value extraction in src/core/import.rs and compact regressions in tests/catalog.rs. All 16 catalog tests pass; cargo fmt --check passes. Left changes uncommitted because import.rs contains substantial preexisting edits that this fix builds upon.

## Plan Change Log

## Review Triage Log

Quick independent review: no findings. No deferred items.

## Verification

- `cargo test --test catalog` — catalog regressions pass.
- `cargo fmt --check` — formatting passes.
