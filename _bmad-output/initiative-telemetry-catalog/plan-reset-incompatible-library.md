---
title: Reset an incompatible development library
type: feature
created: 2026-11-14
status: built
baseline_revision: 906b10d464b01712f8a0a4fdf95235bcdf9d607c
route: oneshot
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
context: [AGENTS.md]
---

<frozen-after-approval>
## Intent
Provide a Delete library button on the incompatible-library startup screen during initial development. Confirm the folder and permanent loss of imported data, retained originals and organization; then delete managed library contents in a worker and show an empty catalog. Cancellation before confirmation changes nothing. Keep external originals, unrelated files and archives intact. Record forward migrations as post-initial-development work.
</frozen-after-approval>

## Implementation Notes
Small localized UI and filesystem change. Use existing catalog job, modal, and lifecycle locking. Preserve unrelated dirty ticket files. User authorized implementation; do not reset their actual library while testing. Deletion preserves lock files and removes only known managed paths, with the catalog removed last to allow retries after partial failure.

Implemented confirmed background reset, exclusive locks, canonical path checks, and a persistent reset marker that blocks attaching partially deleted libraries. Existing lock files and unrelated files remain. Tests use disposable folders only. Modal text verification requires two egui frames for layout; the click journey checks Cancel and confirmed deletion through worker completion.

## Verification
- cargo fmt --check
- cargo test --lib library_ — all six tests passed, including reset, interrupted reset, locking, modal text, click/cancel/confirm, and existing library UI coverage.
- git diff --check — passed.

## Review Triage Log

- Medium, patched: transient reset_failed error could be lost after restarting with a partially deleted catalog. Persist reset-in-progress before deletion and check it before attachment; remove only after successful deletion. Restart regression covers absent and corrupt remaining catalogs. Follow-up quick review found no remaining bugs.

