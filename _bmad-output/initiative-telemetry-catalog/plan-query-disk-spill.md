---
title: 'Bounded query disk spill'
type: 'feature'
ticket: ''
created: '2026-11-15'
status: 'built'
baseline_revision: '9e5fb6711817cd86173cf33109c8d90100162519'
route: 'oneshot'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
context: []
---

<frozen-after-approval reason="human-owned intent">

## Intent

**Problem:** Large analytical queries need explicit temporary disk backing instead of relying on DuckDB's working-directory default.

**Approach:** Give each query snapshot a private temporary directory and bounded disk spill, preserving read-only restrictions and cleaning up when the connection closes. Verify actual spilling with a small synthetic workload and a lowered memory limit.

</frozen-after-approval>

## Implementation Notes

Oneshot: localized snapshot resource management and focused tests, estimated at roughly 100 lines. Use tempfile ownership to cover initialization errors and ordinary teardown; retain connection-before-directory drop order. Disk budget is 10 GiB per snapshot. Crash leftovers are not swept across processes.

Implemented snapshot-owned system temporary directories, configured before attachment and catalog validation via storage connection setup. Normal teardown closes DuckDB before removing the directory. Existing external-access restrictions remain unchanged. Added a synthetic sort probe, concurrent snapshot isolation, error teardown, and budget assertions. Documented the operational limits in docs/catalog-handoff.md.

Verification refinement: 16 MiB cannot initialize DuckLake and 64 MiB is too low for the selected four-thread sort. The final test uses 128 MiB and two million generated rows. It observes .tmp spill-file creation during execution because Windows cannot retrieve metadata for DuckDB's open spill files. Arrow fetch errors are checked. All five focused query tests passed in 14.79 seconds; formatting and diff whitespace checks passed. Production memory remains 2 GB.

Final validation: cancellation/reader-handle test passed (0.03 seconds); revised spill test with exact error codes passed (13.95 seconds). No deferred review findings. Verification used the packaged Windows runtime; other platforms were not exercised.

## Verification

- `cargo fmt --check`
- `cargo test --locked --no-default-features --lib core::query::tests` with packaged runtime available: query restrictions, spill, and cleanup pass.
- `cargo test --locked --no-default-features --lib lifecycle_blocked_reader_cancels_and_releases_handles`: cancellation releases reader handles.

## Plan Change Log

## Review Triage Log

- Medium / patch: Initial implementation configured spill only after connection validation, leaving startup aggregates on default disk settings. Confirmed in storage::connect_inner; moved configuration before extension attachment and validation. Query ownership and teardown order retained.
- Follow-up inspection confirmed the initialization patch; no further findings.
- Low / patch: Final test review noted a reused deadline could make an SQL failure assertion pass on timeout. Added fresh controls and exact error-code assertions for read-only rejection and SQL execution failure. The read-only case already validates before checking the deadline, but precise assertions improve both checks.
