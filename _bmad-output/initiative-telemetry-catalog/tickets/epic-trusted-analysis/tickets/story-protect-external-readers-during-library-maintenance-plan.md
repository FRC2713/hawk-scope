---
title: 'Protect external readers during library maintenance'
type: feature
ticket: 15
created: '2026-11-16'
status: built
baseline_revision: 'e18ee2bd0440de0fc56b7398b26069a31f642b28'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - C:/Users/wtoth/Src/hawk-scope/AGENTS.md
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** External native readers hold no Hawk Scope locks. Current maintenance expires their snapshots and deletes files, and reset can destroy their live library.

**Approach:** Fail closed on destructive reclamation/reset without proven native reader safety, preserve safe unpublished staging cleanup, report retention honestly, and verify native transactions through concurrent publication and resource release.

## Boundaries & Constraints

**Always:** Preserve old definitions, values and physical files for unregistered readers; subsequent transactions see complete commits. Keep writer serialization and bounded conflicts, exact interpretation, immutable names, publication integrity and uncertain-commit reconciliation. Test only tiny disposable libraries with one Cargo coordinator.

**Never:** Require reader registration, treat application locks or elapsed retention as proof of external quiescence, claim bounded retained storage, touch a user library, or perform full regression. Explicit upgrades/archive/repair remain 3.16; no external rollout yet. Do not add an unsafe force flag or quiescence assertion.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| External held transaction | Native BEGIN/prepared read across import, mapping/alignment/name edits and regeneration | Old exact rows/definitions/files survive; new same-connection transaction and new process see commits | No application lock or registration required |
| Maintenance | Old snapshots/files plus known unpublished staging and unknown paths | No expiration or derived-file deletion; safe staging cleanup only; measured retained storage and clear policy | Cancellation, invalid schema, links and unknown paths remain protected |
| Reset | Live, incompatible or interrupted library, with or without application readers | Refusal before marker creation/deletion; desktop preserves actionable refusal | Explain safe new-directory alternative and offline requirements; no false retry promise |
| Writer contention | Two independent publishers, stale edits, bounded lock wait | Complete consistent old/new publications; timed-out/stale writer cannot damage prior state | Existing bounded retryable conflict behavior |
| Native resources | Interrupt, rollback, disconnect/reconnect of external reader | Query cancellation distinct from transaction rollback; resources close and fresh reads/writes work | Bounded subprocess waits and cleanup on failure |

</intent-contract>

## Code Map

- `src/core/maintenance.rs`: maintain currently expires every older snapshot then cleanup_all; remove destructive paths centrally. Keep recognized staging/path protection and partial progress. Report actual retained snapshots/files/bytes without calling them reclaimable.
- `src/core/storage.rs:64`: reset deletes catalog/WAL/data/originals after application locks; refuse before creating reset marker. `managed_storage` provides measured inventory.
- `src/desktop/catalog.rs:51-69`, `src/desktop/tests.rs`: reset errors currently become reset_failed and advise closing only Hawk Scope; preserve safety code/guidance and render coherent existing controls.
- `src/cli.rs:671`: only production maintain caller; no automatic compaction/cleanup caller found. Verify JSON diagnostics and zero destructive counters.
- `src/core/locking.rs`: existing five-second writer wait. `tests/concurrency.rs` has cross-process bounded writer and independent publication fixtures.
- `src/core/import.rs`: duplicate staging cleanup is unpublished; `src/core/backup.rs`: non-replacing restore publication/private staging cleanup. Preserve these safe paths; audit all removal/rename/expiration callers for bypasses.
- `tests/external_analytical.rs`, `tests/common/query_consistency_fixture.rs`, `scripts/probe_external_raw.py`: ordinary Python native process helpers and independent expected rows. Extend bounded native control for cancellation/disconnect; never import Hawk Scope registration into clients.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/maintenance.rs` -- disable expiration/physical reclamation; retain safe staging cleanup and honest retention report.
- [x] `src/core/storage.rs`, `src/desktop/catalog.rs` -- conservative reset refusal before mutation; actionable desktop behavior.
- [x] `tests/external_maintenance.rs`, `scripts/probe_external_raw.py` -- held independent transactions across every mutation/attempted maintenance, physical file hashes, native cancellation/disconnect, fresh-reader parity and bounded concurrent publishers.
- [x] `tests/maintenance.rs`, core maintenance/storage tests, `src/desktop/tests.rs` -- update former reclamation/reset expectations to the authorized safety policy, preserving existing cancellation/path/schema checks.
- [x] `docs/external-raw-development.md`, `docs/catalog-handoff.md` -- document retention growth, refused operations, offline limits and using a new directory; record exact focused verification evidence.

**Acceptance Criteria:**
- Given an independent external transaction with no app locks, when every listed mutation and attempted maintenance completes, then exact old rows/definitions and nonempty real file hashes remain unchanged, while fresh transactions/processes observe committed results.
- Given a library with retired files and snapshots, when CLI maintenance runs, then destructive counts remain zero, all reader inputs survive, only known unpublished staging is reclaimed and retention diagnostics match measured inventory.
- Given a reset attempt through core and desktop, when confirmation is submitted, then no marker or file changes occur and the user receives external-reader safety guidance rather than a misleading retry instruction.
- Given competing publishers, when a writer times out or presents stale state, then prior complete publication survives and a subsequent permitted writer succeeds.
- Given interrupted and disconnected native clients, when transactions are explicitly rolled back or connections close, then later native operations succeed without leaked processes/locks; cancellation alone does not claim rollback.

## Implementation Notes

- Maintenance now has no snapshot-expiration or DuckLake cleanup calls. Existing lifecycle/writer serialization protects only recognized unpublished staging removal. Report fields measure retained snapshots and regular data files/logical bytes; links are excluded with diagnostics, and unknown paths/originals are preserved.
- Core reset returns `external_reader_safety` before lock acquisition, marker creation or deletion. Desktop preserves the code and new-directory/offline guidance, hides Retry after refusal, and no longer promises that closing Hawk Scope makes deletion safe. Interrupted-reset open guidance also no longer promises retryable deletion.
- New native tests use ordinary Python DuckDB, bounded response/close waits and child cleanup on failure. They verify literal held-row oracles, stored definitions, nonempty SHA-256 file inventories, same-connection next transactions, new processes, stale edits, explicit rollback after interrupt, and disconnect with an active transaction.
- Removal/rename audit: production deletion remains only recognized import staging (`import.rs` duplicate/private staging cleanup), known maintenance staging, and private archive/restore `Stage` cleanup. Restore publication is atomic/no-replace into a new destination; original promotion is unpublished-to-managed, with immutable destination identity. No production expiration, orphan cleanup, compaction or `cleanup_all` caller remains. Test-only disposable-directory removals are unchanged.
- Corrected the pre-existing maintenance unsupported-schema expectation to include supported metadata version 10 (and not version 9); production compatibility versions are unchanged.

## Plan Change Log

- 2026-11-16 development verification: the existing four-publisher selector assumed all contenders finish within the existing five-second writer wait. It failed on documented `busy`, rather than a damaged publication. Updated only this fixture to bound/reap child processes, accept only `busy`, check exact complete successful sources and unchanged held rows before retries, check no extra managed originals and only complete unpublished staged inputs for timed-out writers, then retry after contention and retain the original exact final status/source/row assertions. Production writer serialization/timeouts are unchanged. Initial failure and the intermediate overstrict empty-staging expectation are retained in evidence; final selector passes.

## Review Triage Log

### 2026-11-17 - Quick review pass
- verdicts: 0 findings - high 0, medium 0, low 0, false 0, maybe-false 0
- findings: None. Independent reviewer inspected the full diff, acceptance criteria and context. No patches, rejections or deferrals; follow-up review recommended: false.

## Design Notes

Full route exceeds 100 lines across safety policy, reporting, adapter and native-process tests. Conservative refusal is explicitly authorized by the external contract; no reliable native quiescence mechanism is established. Application lifecycle locks continue protecting staging operations but cannot authorize deleting reader inputs. Preserve predecessor metadata 10/contract 2/generator 2, publisher-only materialized carry SQL, thin legacy wrappers, discovery fingerprints and mapping/import/regeneration reconciliation. Staging and private non-live restore destinations are not published reader dependencies. No source/session removal API exists; do not invent one.

## Verification

Only story-specific tests and affected callers, per persistent user instruction. Each must execute nonzero tests; preserve outputs, exact commands/features/runtime, baseline plus executable-input fingerprint including untracked tests. Reuse unchanged 3.14 semantics/runtime evidence rather than repeating analytical regression. Run native cancellation alone; no overlapping Cargo.

- `cargo test --locked --no-default-features --test external_maintenance -- --test-threads=1 --nocapture`
- `cargo test --locked --no-default-features --test maintenance -- --test-threads=1 --nocapture`
- `cargo test --locked --no-default-features --lib core::maintenance:: -- --test-threads=1 --nocapture`
- `cargo test --locked --no-default-features --lib core::storage::tests::reset_library -- --test-threads=1 --nocapture`
- `cargo test --locked --no-default-features --test concurrency writer_wait_is_bounded_across_processes -- --exact --test-threads=1 --nocapture`
- `cargo test --locked --no-default-features --test concurrency simultaneous_distinct_and_additional_robot_publications_preserve_snapshot -- --exact --test-threads=1 --nocapture`
- `cargo test --locked --lib desktop::tests::incompatible_library -- --test-threads=1 --nocapture`
- `cargo fmt --all -- --check`; `git diff HEAD --check`.

Record renamed exact selectors when reset policy changes names. Any changed helper's existing affected invocation must run; prefer its single held-reader case over the whole external analytical suite. No full library/desktop/epic regression; Windows development verification only.


### Implementation verification evidence — 2026-11-17

Baseline `e18ee2bd0440de0fc56b7398b26069a31f642b28` plus working changes.
Evidence directory: `_bmad-output/verification/story-3.15/` (included as repository artifacts).
`commands.json` records every exact command/features, count, result and log filename;
`environment.json` records Windows 11 AMD64, Rust/Cargo 1.96.0, Python 3.14.2,
native DuckDB 2.0.0, runtime extension/native-engine SHA-256 hashes and unset runtime/target overrides.
`inputs-final.json` fingerprints tracked and untracked executable inputs (including
`tests/external_maintenance.rs`); SHA-256
`1ad8175cb10f6b5627dd777f7e1609029a48db49620d17d9a3525df110954462`.
Pre-concurrency-fixture `inputs.json` SHA-256
`4c6517e1b3cf8f00830747b30e53f682a7fc87a98cb28ccc31c5a667ba810697`;
the two manifests differ only in `tests/concurrency.rs`.

| Exact command (all from repository root) | Executed / result | Supporting log under evidence directory |
|---|---|---|
| `cargo test --locked --no-default-features --test external_maintenance -- --test-threads=1 --nocapture` | 2 passed | `external-maintenance.log` |
| `cargo test --locked --no-default-features --test maintenance -- --test-threads=1 --nocapture` | 6 passed | `maintenance.log` |
| `cargo test --locked --no-default-features --lib core::maintenance:: -- --test-threads=1 --nocapture` | 4 passed | `core-maintenance.log` |
| `cargo test --locked --no-default-features --lib core::storage::tests::reset_library -- --test-threads=1 --nocapture` | 2 passed | `reset.log` |
| `cargo test --locked --no-default-features --test concurrency writer_wait_is_bounded_across_processes -- --exact --test-threads=1 --nocapture` | 1 passed | `writer-wait.log` |
| `cargo test --locked --no-default-features --test concurrency simultaneous_distinct_and_additional_robot_publications_preserve_snapshot -- --exact --test-threads=1 --nocapture` | 1 passed | `publishers.log` |
| `cargo test --locked --lib desktop::tests::incompatible_library -- --test-threads=1 --nocapture` | 3 passed | `desktop.log` |
| `cargo test --locked --no-default-features --test external_analytical held_external_prepared_interpretation_and_dynamic_alignment -- --exact --test-threads=1 --nocapture` | 1 passed | `existing-held-reader.log` |
| `cargo fmt --all -- --check` | exit 0 | `fmt.log` |
| `git diff HEAD --check` | exit 0 | `diff-check.log` |

Twenty focused tests passed; no overlapping Cargo commands or cancellation tests.
Native-maintenance evidence is reused after unrelated reset guidance/cfg(test)
assertions and concurrency-only fixture edits: its test/helper, publication and
maintenance behavior, and runtime remain unchanged. Core/CLI/reset/writer-wait
checks predate only the concurrency fixture change. The affected existing Python
session caller passed against the final input manifest. The two development
publisher failures are preserved separately and explained in the change log.

Pending: post-review checks only where review fixes invalidate relevant evidence.
No required story-specific selector is outstanding. No full regression was run;
Linux/macOS, external rollout and Story 3.16 offline upgrade/archive/repair remain
outside this plan. Intentional limitation: retained storage is unbounded and reset
is refused even when the operator believes readers are closed.


## Final Verification Audit

Parent inspected the complete production/test diff, supporting test output and input/runtime manifests. All eight required selectors executed with nonzero passing counts: 20 total tests. No source/runtime inputs changed after applicable passing verification; `final-audit.json` in the evidence directory records the audit. Reused the implementer's passing results rather than rerunning them. The concurrency-only fixture adjustment does not invalidate native-reader, maintenance/reset or desktop evidence; its own corrected selector passed. No required acceptance check remains pending.

Matrix coverage: the new native test holds an unregistered transaction across import, mappings, alignment, names/labels, regeneration and maintenance, checks exact old rows/definitions plus nonempty file hashes, and verifies new same-connection/fresh-process results. CLI/core maintenance tests check zero expiration/deletion and exact retained inventory, staging-only cleanup, path/schema/cancellation/lock protection. Core and rendered desktop reset tests prove refusal without marker/deletion, including incompatible/interrupted states. Writer tests prove bounded busy outcomes, complete publication before retries and exact successful retries. Native interruption and explicit rollback/disconnect tests plus the existing held-reader caller cover resource release and helper compatibility.

`cargo fmt --all -- --check` and `git diff HEAD --check` pass; the latter required removing extra EOF blank lines from newly tracked evidence logs, without changing test output or source. Final checks are recorded in `final-format.log` and `final-diff.log`. Full regression remains deferred until epic completion. No user library was touched.

## Auto Run Result

Status: built. Maintenance no longer expires snapshots or removes derived files; it cleans only recognized unpublished staging and reports measured retained snapshot/file/byte counts. Reset conservatively refuses before mutation because native external readers cannot be proven absent. Desktop preserves actionable refusal and does not suggest retrying deletion.

Files changed:
- `src/core/maintenance.rs`: staging-only cleanup and honest retention reporting.
- `src/core/storage.rs`: reset refusal and interrupted-reset recovery guidance.
- `src/desktop/catalog.rs`, `src/desktop/tests.rs`: preserved safety errors, rendered refusal and no misleading Retry.
- `tests/external_maintenance.rs`, `scripts/probe_external_raw.py`: ordinary-client transaction/file-retention and interruption/disconnection tests with bounded processes.
- `tests/maintenance.rs`, `tests/concurrency.rs`: policy acceptance, bounded publisher conflicts and exact state before/after retry.
- `docs/catalog-handoff.md`, `docs/external-raw-development.md`: retention, reset and offline-operation limits.
- This plan and `_bmad-output/verification/story-3.15/`: commands, counts, fingerprints, runtime identity, passing outputs and development failure evidence.

Review: quick, zero findings. Patches/deferred/rejected: zero. Follow-up review recommended: false. Verification: 20 focused tests passed, formatting/diff/source/runtime audit passed; valid prior evidence reused. No full regression ran.

Intentional limits: retained storage can grow without a bound; the application refuses destructive reset even when an operator believes clients are closed. No unsafe force override or mandatory reader registration was added. Supported offline upgrades/archive/repair remain Story 3.16; external rollout and Linux/macOS release verification remain deferred. Local commit only; do not push.
