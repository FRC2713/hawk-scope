---
title: Simplify library startup and import lifecycle
type: refactor
created: 2026-11-13
status: built
baseline_revision: 8a4ddb339bc245472c6b4cdbca168a54604a19ce
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
context: [AGENTS.md]
---

<frozen-after-approval>
## Intent
Implement the user-approved plan from this conversation: support only current typed-payload telemetry, rebuild early libraries from originals, remove automatic upgrades from startup. Open checks compatibility and loads browsing metadata without telemetry scans/rewrites. Keep transactional publication, retained originals, exact values, cancellation.

## Boundaries and constraints
User explicitly approved rebuilding early libraries with organization loss and implementation on the current dirty tree. Preserve unrelated work. Do not add pooling, mixed layouts, background conversion, migration frameworks, decoder redesign, or Bigdata wide tables. Keep schema2/typed_payload1 compatible without rewriting. Metadata and layout versions are independent checks; reject unknown versions individually. Future metadata migrations cannot implicitly rewrite telemetry.

## Required behavior
- Remove desktop/CLI auto-upgrades, conversion progress/retry, legacy migration/upgrade commands/modules/checkpoints/sparse query branches after recovery is rehearsed; extract shared helpers needed by current backup/regeneration.
- One validated attachment per operation; no preliminary read-only attachment before writable. Keep compatibility/runtime checks before mutations, snapshots and locks.
- Remove full raw-column validation on connect. Validate affected robot/source at import/regeneration publication, requested robot on view creation, whole bindings in backup/restore. Maintenance keeps existing file/path checks.
- Deduplicate after hash before decode, checking robot/assignment; retain writer-lock recheck.
- Legacy open error: This library uses an older format. Create a new library and import its original logs. Versions/paths in details.
- One-time recovery script reads old source/robot/provenance metadata read-only, ignores interrupted upgrades, verifies originals hash/length, creates robots first, imports into separate new library with normal APIs. Reconstruct Hoot runs using run group/relative paths and verified retained originals; reject missing/unsafe/conflicting provenance. Reconstruct sessions normally using last metadata. IDs/names/tags/manual grouping may change; robot names/team/season retained.
- Resume recovery using normal dedup, no checkpoint schema. Verify source coverage robot/hash/length and per-source counts; failures prevent cutover. Close handles, archive old root uniquely under same parent, rename replacement to default, rollback first rename if second fails. Never delete archive.
- Cancel paints Cancelling immediately, signals Rust/SQL, rolls back current source and keeps completed sources. Show Import cancelled, normalize interruption, reopening works.
- Release on this machine: rendered usable catalog <=1s warm reload, <=2s fresh launch (not cold disk), worst of five. Cancel visible <=250ms, worker/lock stop <=1s in decode/SQL. Median import/duplicate/first-query regression <=10% against frozen binary on five equivalent runs. Test actual seven logs and populated fragmented fixture. No silent threshold weakening.
</frozen-after-approval>

## Code Map
- src/core/storage.rs: connect recursively read-only; layout maps schema; validate_raw_columns full scan; mutation helpers.
- src/core/import.rs, import/regenerate.rs, import/review.rs: staging/hash precedes prepare and duplicate detection; preserve reviewed assignment and Hoot provenance semantics.
- src/core/query.rs: sparse/raw view branches and observations guard.
- src/core/{migration,upgrade,backup,maintenance,mod}.rs: remove old lifecycle machinery only after extracting required shared code. backup references upgrade::require_complete.
- src/{desktop,cli}.rs and src/desktop/tests.rs: startup preparation and old-format tests/command.
- examples/*benchmark*, scripts/benchmark-import.ps1: extend existing metrics; use small correctness fixtures.
- research-telemetry-design-comparison/{diagnosis.md,digests}: evidence and caveats, not competing intent.

## Tasks and acceptance
1. Freeze baseline executable/runtime outside repo; record hashes, machine, input identity and timings. Existing freeze: C:/Users/wtoth/AppData/Local/HawkScope-benchmarks/lifecycle-20261113-174628.
2. Implement/rehearse one-time rebuild with original archive untouched.
3. Simplify lifecycle/versions/validation; duplicate/cancellation.
4. Given bad metadata/layout versions, open fails independently without mutation. Given normal library, open performs no telemetry scans. Given duplicate, decoder skipped and no new source; competing publication safe. Given cancelled import, retry/reopen succeeds. Given failed recovery/cutover, old library preserved. Test Hoot retained-name reconstruction and exact values (integers/float bits/lists/empties/hash).
5. One perf runner using existing format: freeze baseline manifest, five runs/metric, include actual rendered GUI timing and cancellation frame, failures exit nonzero; small correctness unit tests separate.
6. Run correctness/performance acceptance, verify rebuild, archive/switch, update docs. No destructive cleanup.

## Implementation notes
Plan already approved in conversation after Claude review. Skill checkpoint and dirty-tree reapproval are superseded by explicit implementation authorization. Preserve preexisting dirty state. Report evidence honestly; timing gaps are unfinished work.

## Verification
- cargo fmt --check
- cargo test --lib
- cargo test --tests
- cargo build --release
- Existing/extended benchmark runner: five release runs on disposable seven-log corpus, thresholds above; populated fragmented fixture; GUI paint and cancellation acceptance.

## Plan Change Log

## Review Triage Log

## Implementation evidence (2026-11-13)

Completed implementation, independent review/fixes, correctness suites, five-sample performance acceptance, and verified live rebuild/cutover. Full results and raw evidence locations are recorded in [library lifecycle acceptance](evidence/library-lifecycle.md).

- Seven-log median import: 22.619 s to 19.017 s; duplicates: 10.961 s to 4.967 s; first query: 0.891 s to 0.655 s. No regression gates failed.
- Worst native fresh launch: 0.572 s; warm reload: 0.321 s; cancel feedback: 23 ms; worker/lock stop: 35 ms. All are within the approved budgets.
- Both active library and preserved archive reopen with 10 sources / 15,850,705 actual observations and matching retained-original hashes and lengths.
- Preserved archive: `C:/Users/wtoth/AppData/Local/HawkScope/library-archive-c91a744d9f144f83bf27efcb0bb9124a`. No originals, archives, rehearsal libraries or benchmark evidence were deleted.
- No implementation acceptance remains deferred. Two private-fixture tests remain opt-in; warm-filesystem and 128-file fixture coverage limitations are explicit in the evidence.

### Review triage and fixes

- Fixed interrupted recovery-copy retry using verified temporary promotion, with interruption/resume coverage.
- Fixed loose Hoot provenance recovery while retaining strict grouped-run relative-path validation.
- Removed selected/reviewed preflight reattachments by sharing the validated execution connection. Fixed missing diagnostic logging on failed preflight.
- Preserved exact float/list bits by disabling telemetry inlining where the engine otherwise normalizes NaN payloads, including regeneration and restore.
- Fixed native cancellation measurement ordering: validate phase at actual button release and capture pixels only after a cancellation status is drawn. Added separate production active-SQL interruption coverage.
- Rejected the claim that compatibility checks must precede lifecycle lock acquisition: the approved requirement is before application-data mutation while preserving lifecycle coordination. No application-data writes precede compatibility validation.
- Independent reviewer rechecked fixes and reported no unresolved defects. Existing unrelated working-tree changes remain preserved.
