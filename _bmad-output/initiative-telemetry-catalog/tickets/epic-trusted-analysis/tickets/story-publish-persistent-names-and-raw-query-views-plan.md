---
title: "Publish persistent names and raw query views"
type: feature
ticket: 8
created: "2026-11-16"
status: built
baseline_revision: "5d8194ba311ed54aca0deaf4762ad4678b6973c3"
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
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Legacy raw SQL exposes opaque identifiers. Users need persistent readable robot/session/source keys and raw field aliases without changing identity, exact values, event multiplicity or interpretation.

**Approach:** Publish a transactional durable name registry and native `observations.<robot_key>` projections over unchanged raw relations. Add shared discovery, explicit naming mutations and a headless CLI tracer with executable raw examples. This invocation authorizes implementation of story 3.8; historical planning-only language describes the earlier refinement action.

## Boundaries & Constraints

**Always:** Preserve canonical keys and old direct relation/column aliases across display/query-name changes. Reserve retired names permanently and compare identifiers case-insensitively. Preserve legacy discovery fields/order, raw SELECT * schema/order, exact encodings, robot isolation, snapshot consistency, read-only validation, cancellation and limits. Allocate atomically with identity publication. Backup, restore and regeneration preserve bindings/reservations. Query/discovery never silently migrate storage. Labels match displayed session titles. Exact examples select immutable keys, never IDs or ambiguous labels.

**Never:** Rewrite SQL, introduce a custom resolver, infer field equivalence, coalesce raw fields, copy telemetry for views, change scalar keys, or add analytical views/desktop editing/agent adoption/installed acceptance. Those remain 3.9–3.12. No push. Preserve prior stories and ticket files.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
| --- | --- | --- | --- |
| Stable naming | Duplicate labels, same paths, case/metadata/keyword/quote collisions, Unicode-only names | Meaningful unique scoped allocations stable after reopen and unrelated import; original bindings unchanged | Conflicting preferred names rejected atomically |
| Raw parity | Sparse nulls, equal-time repeated events, exact large integers, arrays, distinct source fields | CLI discovered SQL matches legacy types, values, nulls and multiplicity for exact session/source; unchanged legacy SELECT * | Missing/deleted binding fails explicitly, never retargets |
| Rename | Duplicate displayed titles, changed display name, preferred relation/column edit | Labels reflect current catalog; canonical predicates and retained direct aliases select original identity | Stale revision and collision fail without losing names |
| Durable publication | Existing schema, competing writers, interrupted upgrade/import, backup and regeneration | Atomic upgrade/allocation; reservations round-trip; identity/originals survive; older unsupported reader rejects new version | Rollback leaves prior usable state; readable access on unprepared library asks to prepare names |
| Snapshot and quoting | Held snapshot, later import/rename; punctuation and injection-shaped input | Held labels/bindings/data remain fixed; next discovery sees commit; emitted quoted SQL executes safely | Cancellation releases existing lifecycle resources |

</intent-contract>

## Code Map

- `src/core/names.rs` (new), `src/core/mod.rs`: shared registry/allocation/discovery/mutation/upgrade service; central literal and identifier quoting reuse.
- `src/core/storage.rs`: initialize/validate schema (currently 5/6/7), create_robot, discover and fields_selection. Existing discovery fields are positional: append only or add a discovery kind. Preserve raw_columns ordinal and fields.column_name.
- `src/core/import.rs`: publication transaction around lines 810–962; allocate after field-appender flush and before publication probe/commit while writer lock held.
- `src/core/query.rs`: Snapshot and snapshot_with_memory acquire lifecycle then BEGIN and modified_sequence; read registry and labels in same transaction. RawRelations visitor/prepare_raw_views need observations dependencies including memory.observations. Register ordinary views over legacy raw views and one-to-one identity metadata.
- `src/core/mappings.rs`: save_signal/validate_input must share reservation accounting for public metadata, raw aliases, existing canonical aliases and six origin suffixes. Existing analytical aliases stay unchanged.
- `src/core/backup.rs`: schema support, generic base-table export, restore table manifest exceptions for old archives, validate_telemetry. Preserve schema 5/6/7 restore compatibility and all new registry rows.
- `src/core/history.rs`: prepare currently accepts exactly 7 or upgrades 5/6; schema 8 must be accepted without downgrade. Audit recovery equality checks. Knowledge prepare only upgrades 5.
- `src/core/import/regenerate.rs`: compatible version gate and bind_fields preserve durable IDs, so leave name registry intact.
- `src/desktop/model.rs`: Session::title is label oracle (Qualification/Elimination/Match number, named practice or implicit name stripped of .wpilog). Share helper if necessary; no new UI.
- `src/cli.rs`: commands/dispatch for explicit preparation, revision-checked preferred relation/field names, discovery and raw executable examples. Query already uses common engine and history.
- `tests/common/interpretation_fixture.rs`, `tests/common/query_consistency_fixture.rs`: tiny normal-import writers and held-query helpers. `tests/concurrency.rs` and `tests/writer_recovery.rs` supply cross-process/failure patterns.

## Tasks & Acceptance

**Execution:**
- [x] `tests/fixtures/readable-sql-expected.json`, `tests/readable_sql.rs`: establish literal independent identity/expected-row fixtures before views, covering matrix rows through public core and CLI. Include bounded Hoot raw check and unchanged legacy schema.
- [x] `src/core/names.rs`, `src/core/mod.rs`, `src/core/storage.rs`: implement versioned registry, deterministic allocation/reservations, validation, explicit atomic old-library upgrade, new-library initialization and robot allocation.
- [x] `src/core/import.rs`, `src/core/mappings.rs`: publish names atomically with identities and enforce collision accounting across mapping edits; add preferred-name CAS mutation retaining direct aliases.
- [x] `src/core/history.rs`, `src/core/backup.rs`, `src/core/import/regenerate.rs`: extend all compatibility gates and recovery paths; retain older archive support and unsupported-reader failure.
- [x] `src/core/query.rs`, `src/core/storage.rs`, `src/desktop/model.rs`: build snapshot-local native observations and additive authoritative discovery with correct labels, source bindings, type/null/raw semantics and SQL examples.
- [x] `src/cli.rs`, `tests/cli.rs`: expose shared preparation/name edits/discovery/raw example; execute actual emitted SQL in headless tests.
- [x] `tests/readable_sql.rs`, relevant existing lifecycle tests: prove all matrix rows, schema 5/6/7 upgrades and interrupted rollback, alias persistence, deleted-name reservation, concurrent allocation and held-query behavior. Use independent expected-row manifests for review.

**Acceptance Criteria:**
- Given duplicate labels and collisions in a new/existing library, when CLI prepares/discovers names and library reopens, then immutable meaningful keys and aliases remain unique in documented scopes and unrelated imports never rename prior allocations.
- Given duplicate session titles and discovered keys, when display labels or preferred query names change, then label predicates reflect all current matches while exact keys and retained aliases still select the original identity; stale/conflicting edits preserve prior names.
- Given tiny sparse/repeated/exact integer/list/same-path fixtures, when CLI executes discovered observations SQL and equivalent legacy SQL, then exact types/values/nulls/multiplicity/selection match and legacy discovery/SELECT * remain unchanged.
- Given old libraries, archives and concurrent writers, when preparation/publication fails or recovery/restore/regeneration occurs, then keys/aliases/reservations and originals survive atomically, no duplicates publish, queries never migrate, and unsupported version readers reject safely.
- Given a held snapshot and executable discovered names, when another writer imports or renames, then held bindings/labels/data remain fixed, later discovery sees committed names, and quoting prevents injection or retargeting.

## Implementation Notes

Implemented schema 8 with `name_bindings`, `name_aliases`, and `signal_name_reservations`. Bindings retain immutable scoped keys; alias rows also reserve retired names permanently. Canonical signal reservations persist after mapping edits/removal, including all six name/origin forms, while analytical aliases retain their existing explicit removal behavior. Allocation caches scoped reservations during publication and uses ASCII case folding. No absent team is synthesized as a naming qualifier.

`Library::prepare_names` is the explicit transactional 5/6/7 backfill. New identities in prepared libraries allocate before import publication/commit. New-library initialization publishes the registry with schema 8; create_robot now obtains lifecycle/writer locks before opening its connection. Backup/restore, history preparation/recovery and regeneration accept schema 8; old archive manifests omit the three new tables without being silently prepared for readable access.

Snapshot registration remains lazy and native: the AST dependency visitor recognizes observations relations, registers their legacy raw dependencies, then creates ordinary one-to-one projection views. DuckDB's search_path includes memory.observations/raw/analytical so two-part published SQL binds without rewriting it; lake remains the default catalog. Label SQL and the desktop title helper share the same match/practice title rules. Legacy raw SELECT * and discovery positions are unchanged.

`names prepare`, `names discover [--robot ID]`, and `names edit robot|field --id ID --expected-revision N --name NAME` expose the shared API. Discovery includes scoped keys, labels, season/team context, exact preferred/retained names, physical types, advanced legacy identifiers, and executable raw/non-null and full-history examples. Both templates use immutable session/source keys. SQL identifiers and literals use centralized quoting.

Existing low-level unit fixtures that directly insert catalog identities now publish names too (and supply their previously omitted session context); their original payload/type/order assertions remain intact.

Acceptance-to-test map:

| Matrix obligation | Executable evidence |
| --- | --- |
| Exact integer/list/null/repeated-event parity and unchanged legacy schema/order | `readable_raw_manifest_and_legacy_parity`; `readable_aliases_labels_and_held_snapshot_are_stable` |
| Duplicate labels/paths, Unicode fallback, case/metadata/canonical origin collisions, isolation and unrelated-import stability | `readable_scopes_collisions_isolation_and_mapping_reservations`; `names::tests::normalization_and_display_titles_are_explicit` |
| CAS edits, quote/injection-shaped identifiers, retained direct aliases, changed labels and late view preparation in held snapshot | `readable_aliases_labels_and_held_snapshot_are_stable`; `cli_readable_discovery_executes_emitted_sql_and_retains_aliases` |
| Explicit schema 5/6/7 preparation, rollback after DDL/version changes, no readable implicit upgrade, old archive restore | `readable_explicit_upgrade_old_versions_and_rollback` |
| Atomic cancelled import after names allocate, limits/read-only/cancellation, deleted field cannot retarget | `readable_import_rollback_limits_and_cancellation` |
| Native Hoot raw parity, regeneration, active aliases and retired reservations through backup/restore | `readable_backup_regeneration_and_bounded_hoot_preserve_bindings` |
| Competing writers and permanently retired/deleted robot relation | `readable_concurrent_allocation_and_retired_relation_reservations`; `cli_readable_competing_writers_allocate_unique_names` |

The independent literal oracle is `tests/fixtures/readable-sql-expected.json`, created before the views. Broader shared-schema/query/lifecycle regression gates below remain required after review; the focused cases do not replace them.

## Plan Change Log

## Review Triage Log

### 2026-11-16 — Quick review pass
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` `src/core/names.rs` discovery could continue and return success after cancellation/deadline. Confirmed the method lacked an operation-local watchdog and final Control check, unlike Snapshot::signals. Applied the existing guard/final-check pattern plus per-field checks; three names unit tests and held-snapshot/CLI callers passed. This is a direct correction with no new public surface. No findings deferred or rejected.

### 2026-11-16 — Validator follow-up review
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- findings: none. The same independent reviewer inspected the final-gate validator rewrite and corruption fixtures against the prior checks; no findings.

## Design Notes

Full route: estimated more than 800 production/test lines across more than five nonmechanical files. High risk follows ticket floor: wrong name binding silently changes conclusions. Investigation used current source at baseline, not unchecked research claims. Prerequisite 3.6 found no deferred cleanup; preserve its raw/interpretation/mapping/alignment/snapshot semantics and repaired lifecycle-before-connection behavior. Its tests predate this schema change and are not reusable passing evidence. Existing master authorization is recorded in that plan. Initial tree was clean; the only resume change was this run-owned plan.

Normalization before persistence: trim; ASCII lowercase; keep ASCII letters/digits and replace maximal other-character runs with one underscore; trim underscores; empty uses robot/session/source/field; leading digit gets corresponding type prefix. All SQL identifiers/literals are centrally quoted even when normalized. Reservation comparison uses ASCII lowercase. First try meaningful base, then qualifiers: robot label/season/team; session displayed title then event+title; source filename stem then decoder/bus; field full original path then source key+path then declared type/entry qualifier. Finally choose lowest free _2, _3, etc. Persist once; never recompute existing names. Reserve metadata and existing canonical signal aliases/provenance before raw allocations. Query-name edits may contain punctuation/quotes and must be quoted safely, validated against reservations and remain direct aliases, never alias chains.

Upgrade order: robots (created_sequence,id); sessions (robot_id,modified_sequence,id); sources (robot_id,session_id,modified_sequence,id); fields (robot_id,raw_columns.ordinal,id). IDs only break ties; never become public names. Use schema 8 for new registry contract; audit every old 5/6/7 gate. Explicit prepare under lifecycle/writer lock atomically publishes registry/backfill/version. Legacy access remains available on old unprepared libraries; readable access gives prepare/retry guidance. Retired reservations outlive identities; controlled internal deletion fixtures can exercise this because no production deletion API exists.

## Verification

One Cargo coordinator, sequential invocations, tiny fixtures, 30-second operation controls, cancellation tests run alone or serially. Record exact commands, counts, logs, baseline plus source fingerprint including untracked files. Broader checks are required because shared schema/query/lifecycle changes invalidate old evidence. Commands below must execute nonzero selected tests; actual CLI filter is fixed as cli_readable in new test names.

Focused:
- `cargo test --locked --no-default-features --test readable_sql -- --test-threads=1`
- `cargo test --locked --no-default-features --test cli cli_readable -- --test-threads=1`

Broader after review fixes settle:
- `cargo test --locked --no-default-features --test catalog --test interpretation --test mappings --test backup --test regeneration -- --test-threads=1`
- `cargo test --locked --no-default-features --test concurrency -- --test-threads=1`
- `cargo test --locked --no-default-features --test writer_recovery -- --test-threads=1`
- `cargo test --locked --no-default-features --lib -- --test-threads=1`
- `cargo test --locked --features desktop --lib -- --test-threads=1`
- `cargo fmt --all -- --check`
- `git diff --check`

### Implementation verification evidence (2026-11-16)

Coordinator: implementation agent, all Cargo invocations sequential in the shared target directory. Environment: Windows 11 build 26200, `rustc 1.96.0 (ac68faa20 2026-05-25)`, `cargo 1.96.0 (30a34c682 2026-05-25)`, default packaged `runtime/windows_amd64`; no HAWK_SCOPE_RUNTIME override. Headless feature set was `--no-default-features`; test execution was serial. Fixtures use 30-second controls for import/query/name operations. Runtime artifact hashes and every tracked/untracked source/test/vendor/Cargo input hash are included in the manifests below.

Baseline: `5d8194ba311ed54aca0deaf4762ad4678b6973c3` plus working-tree changes. Source fingerprints are SHA-256 of sorted path-to-SHA256 manifests (including untracked names.rs, readable_sql.rs and the literal JSON fixture), generated by `python target/story-3-8-fingerprint.py OUTPUT.json`.

| Command | Tested fingerprint | Executed/result | Supporting output |
| --- | --- | --- | --- |
| `cargo test --locked --no-default-features --test readable_sql -- --test-threads=1` | `97567c120efce37472e5ccb90ce71f241c83a12751407ebd769e6b9775ff1f51` | 7 executed: 6 passed, 1 test-fixture failure; 253.61s. The six passing named cases are reusable evidence, not a claim that this invocation passed. | `target/story-3-8-frozen-focused.log`; full manifest `target/story-3-8-frozen-source.json` |
| `cargo test --locked --no-default-features --test readable_sql readable_scopes_collisions_isolation_and_mapping_reservations -- --exact --test-threads=1` | `8a8c6bee2f9e5a0ad126f2c868747f68b537bd0f46a304b6d2fc0599f37e5ddd` | 1 executed, 1 passed, 6 filtered; 37.95s | `target/story-3-8-focused-rerun.log`; full manifest `target/story-3-8-final-source.json` |
| `cargo test --locked --no-default-features --test cli cli_readable -- --test-threads=1` | `8a8c6bee2f9e5a0ad126f2c868747f68b537bd0f46a304b6d2fc0599f37e5ddd` | 2 executed, 2 passed, 24 filtered; 56.03s | `target/story-3-8-cli.log` |
| `cargo test --locked --no-default-features --lib names::tests -- --test-threads=1` | `8a8c6bee2f9e5a0ad126f2c868747f68b537bd0f46a304b6d2fc0599f37e5ddd` | 1 executed, 1 passed, 54 filtered; all headless unit-test sources compiled | `target/story-3-8-names-unit.log` |
| `cargo fmt --all -- --check` | Same final fingerprint | Passed | `target/story-3-8-format.log` |
| `git diff --check` | Same final source fingerprint plus this plan | Passed | `target/story-3-8-diff-check.log` |

Reuse justification: the only source-manifest difference between the full focused run and the targeted rerun is `tests/readable_sql.rs`. Within it, the only change was the failing test's `remove_signal` confirmation argument from `None` to `Some(&signal.id)`, as required by the existing explicit-removal API. No production code, other test body/input, dependency, feature or runtime changed. Thus the six other passing cases plus the corrected one provide passing evidence for all seven focused cases. `target/story-3-8-post-tests-source.json` exactly matches the final source/runtime manifest after testing. The CLI run independently exercised actual emitted SQL and competing processes.

Earlier exploratory runs exposed missing native schema search-path registration and fixture encoding/destination mistakes; they are not accepted final evidence. No production or fixture assertions were weakened. All required broader commands listed above remain pending for the post-review verification gate, because shared schema/query/lifecycle behavior changed. No installed/human/agent acceptance or analytical/performance acceptance is claimed by this story.

### Review fix: readable discovery cancellation (2026-11-16)

Addressed the review finding in `Snapshot::readable_names`: added an operation-local `InterruptGuard` before any discovery SQL, cancellation checks between SQL collection phases and during final per-field/example processing, and `c.check().and(result)` after the guard is joined. Registry/query SQL, output fields, bindings and identity semantics are unchanged.

Added focused unit coverage for already-cancelled and expired controls, plus cancellation/deadline while a deliberately expensive read-only discovery query is running. A test-only two-second interrupt fallback bounds a missing-guard regression; the operation must finish within one second. Tests also verify unchanged discovery output after cancelled reads. No production test hook or large materialized fixture was added.

All commands below ran sequentially, headless, with one test thread, on the same Windows/runtime/toolchain environment recorded above. Tested source state: baseline `5d8194ba311ed54aca0deaf4762ad4678b6973c3` plus staged/working changes, fingerprint `69ac3650b3c342877b659011a18b4463bc1a50cd8db7129110b4dc55fd1f19fd`. Full source/input/runtime hashes: `target/story-3-8-review-cancellation-source.json`; identical post-test manifest: `target/story-3-8-review-cancellation-post-tests.json`.

| Exact command | Executed/result | Supporting output |
| --- | --- | --- |
| `cargo test --locked --no-default-features --lib names::tests -- --test-threads=1` | 3 passed, 54 filtered; 16.02s | `target/story-3-8-review-cancellation-unit.log` |
| `cargo test --locked --no-default-features --test readable_sql readable_aliases_labels_and_held_snapshot_are_stable -- --exact --test-threads=1` | 1 passed, 6 filtered; 38.69s | `target/story-3-8-review-discovery-snapshot.log` |
| `cargo test --locked --no-default-features --test cli cli_readable_discovery_executes_emitted_sql_and_retains_aliases -- --exact --test-threads=1` | 1 passed, 25 filtered; 46.63s | `target/story-3-8-review-discovery-cli.log` |
| `cargo fmt --all -- --check` | Passed | `target/story-3-8-review-format.log` |
| `git diff --check` | Passed | `target/story-3-8-review-diff-check.log` |

Reuse: prior persistence/allocation/backup/regeneration/raw-encoding evidence remains applicable to those unchanged code paths. Discovery itself and its Library/CLI callers were rerun above, including held-snapshot labels/bindings and actual emitted SQL. No broader suite was run for this localized cancellation fix; the required shared-schema/query/lifecycle and desktop final gates remain pending after review, as previously recorded.

### Final verification gate (2026-11-16)

Parent took over the sole Cargo coordinator after implementation/review runs finished. Windows/runtime/features unchanged from the evidence above. Required broader suites were run because schema, publication, query registration and recovery changed. Initial gate source fingerprint `69ac3650b3c342877b659011a18b4463bc1a50cd8db7129110b4dc55fd1f19fd`; manifest `target/story-3-8-broad-source.json`.

| Exact command | Executed/result | Supporting output |
| --- | --- | --- |
| `cargo test --locked --no-default-features --test catalog --test interpretation --test mappings --test backup --test regeneration -- --test-threads=1` | 31 passed: backup 6, catalog 16, interpretation 4, mappings 3, regeneration 2; no filtered/ignored tests | `target/story-3-8-broad-core.log` |
| `cargo test --locked --no-default-features --test concurrency -- --test-threads=1` | 6 passed, no filtered/ignored; 187.97s | `target/story-3-8-broad-concurrency.log` |
| `cargo test --locked --no-default-features --test writer_recovery -- --test-threads=1` | 2 passed, no filtered/ignored; 74.97s | `target/story-3-8-broad-writer-recovery.log` |
| `cargo test --locked --no-default-features --lib -- --test-threads=1` | 57 executed: 56 passed, 1 stale expected-error-detail assertion; 982.50s. Not a passing invocation; the 56 unchanged tests are retained evidence. | `target/story-3-8-broad-headless-unit.log` |
| `cargo test --locked --no-default-features --lib core::maintenance::runtime_tests::unsupported_and_malformed_schema_refuse_before_mutation -- --exact --test-threads=1` | 1 passed, 56 filtered; 13.54s, at final gate fingerprint below | `target/story-3-8-maintenance-rerun.log` |

Final-gate correction: maintenance expected scalar supported version 5 although storage reports a list (already a list before this story). Updated only the assertion to the exact supported list `[5,6,7,8]`. All unsupported/malformed rejection and byte-for-byte no-mutation assertions remain intact. No production behavior changed. Source fingerprint after this test-only edit: `10eeb1ae61f94471d75ef1e9defa2f39957b839a7379251533ebe7d63d3c1f31`; manifest `target/story-3-8-final-gate-source.json`. The 56 unchanged headless cases and all prior integration/focused evidence remain applicable; the changed test executed and passed. Full desktop-feature suite is still running at this final fingerprint.

### Final-gate fix: registry validation planning cost (2026-11-16)

The full desktop run at fingerprint `10eeb1ae61f94471d75ef1e9defa2f39957b839a7379251533ebe7d63d3c1f31` executed 119 tests: 118 passed and `desktop::tests::rendered_alignment_status_and_ordered_query` failed its unchanged 15-second worker wait (`target/story-3-8-broad-desktop-unit.log`). An isolated rerun reproduced the failure (`target/story-3-8-desktop-alignment-rerun.log`). These are partial/baseline results, not passing invocations.

Diagnosis: temporary stage tracing showed a real cumulative latency regression, not a stalled worker: recorded-query setup consumed 6.78s, query execution finished at 14.91s, and final history settlement reached 15.13s (`target/story-3-8-alignment-diagnostic.log`). The new registry validator's correlated catalog subqueries took 0.48-0.62s per invocation even with one robot, and recorded queries validate several connections. Diagnostic tracing was removed; no worker timeout or result assertion changed.

Fix: `names::validate` now scans the registry and live identity relationships using one UNION statement, then checks uniqueness, revisions, scopes, direct aliases, folded names and retired reservations using maps/sets. A single SQL statement retains snapshot consistency during connection-time validation. It reads metadata only, with no telemetry copy and no skipped validation. Added a literal tiny fixture with 14 invalid relationship/reservation mutations plus valid retired-identity cases; each invalid mutation is asserted to fail and rolled back independently.

All final checks below used baseline `5d8194ba311ed54aca0deaf4762ad4678b6973c3` plus the staged/working source state fingerprint `0b3046c5e70efa897bda16d1a94d369f75a9f9fc261429c5a7d2f94bdb32778e`. Full input/runtime manifest: `target/story-3-8-validation-fix-source.json`; identical after testing: `target/story-3-8-validation-fix-post-tests.json`. Only `src/core/names.rs` differs from the parent's `10eeb1ae...` final-gate source manifest. Environment/toolchain/runtime remain as recorded above. One coordinator ran every Cargo invocation sequentially.

| Exact command | Executed/result | Supporting output |
| --- | --- | --- |
| `cargo test --locked --no-default-features --lib core::names::tests -- --test-threads=1` | 4 passed, 54 filtered; 15.56s | `target/story-3-8-validation-fix-unit.log` |
| `cargo test --locked --features desktop --lib desktop::tests::rendered_alignment_status_and_ordered_query -- --exact --test-threads=1` | 1 passed, 119 filtered; 83.96s. All original per-query 15-second waits and ordered-row assertions retained. | `target/story-3-8-desktop-alignment-fixed.log` |
| `cargo test --locked --no-default-features --lib core::names::tests::readable_discovery_rejects_cancelled_and_expired_controls -- --exact --test-threads=1 --nocapture` | 1 passed, 57 filtered; 3.47s. Repeated only as the same-workload timing comparison below. | `target/story-3-8-names-validation-after.log` |
| `cargo test --locked --no-default-features --test readable_sql -- --test-threads=1` | 7 passed, no filtered/ignored; 217.23s | `target/story-3-8-validation-fix-readable.log` |
| `cargo fmt --all -- --check` | Passed | `target/story-3-8-validation-fix-format.log` |
| `git diff --check` | Passed | `target/story-3-8-validation-fix-diff-check.log` |

Diagnostic comparison: the same one-robot control test (same command/body/controls) took 5.37s before the fix, with three validation timings of 619.88ms, 508.73ms and 478.23ms; after the fix it took 3.47s. The before run used reviewed source plus temporary timing-only logging, fingerprint `b418e25314e90cdbeec7af4b7fc9dfd1f2986c01b16217a69e57a067101688f8`, reconstructed from saved original bytes and the exact logging insertion (`target/story-3-8-names-validation-profile-source.json`, `.rs`; output `target/story-3-8-names-validation-before.log`). This is bounded diagnostic evidence, not a general performance guarantee. An initial incorrectly qualified exact filter selected zero tests and was corrected immediately; no zero-match result is accepted as evidence.

Evidence reuse/remaining gate: earlier successful tests remain valid historical evidence for unchanged telemetry, mapping, lifecycle, recovery and rendering code. However, shared connection-time registry validation changed, so earlier broad-suite runs are not final-source coverage of that validator or its callers. The new invariant tests, full readable suite and failed desktop caller have been rerun; remaining schema/lifecycle/library caller coverage must be refreshed or explicitly justified at the final gate. Unaffected pure rendering/encoding/locking assertions need not be rerun solely because a different validation implementation exists. Expected complete library counts are now 58 headless / 120 desktop, including the new invariant test. No broad passing result is silently relabeled as having run at this new fingerprint.

### Final source verification complete (2026-11-16)

All required gates now pass on source fingerprint `0b3046c5e70efa897bda16d1a94d369f75a9f9fc261429c5a7d2f94bdb32778e`, baseline `5d8194ba311ed54aca0deaf4762ad4678b6973c3`. Parent confirmed identical final source/runtime hashes in `target/story-3-8-complete-source.json`. After the validation rewrite, all broad checks and CLI callers were refreshed sequentially; earlier partial/failed broad runs above are historical diagnosis only. This is Windows development evidence, with the recorded runtime/toolchain and no overlapping Cargo commands. Serial tests preserve timing-sensitive cancellation isolation.

| Exact command | Final result | Supporting output |
| --- | --- | --- |
| `cargo test --locked --no-default-features --test readable_sql -- --test-threads=1` | 7 passed, no filtered/ignored; reused unchanged final-source implementation run | `target/story-3-8-validation-fix-readable.log` |
| `cargo test --locked --no-default-features --test catalog --test interpretation --test mappings --test backup --test regeneration -- --test-threads=1` | 31 passed: catalog 16, interpretation 4, mappings 3, backup 6, regeneration 2 | `target/story-3-8-final-core.log` |
| `cargo test --locked --no-default-features --test concurrency -- --test-threads=1` | 6 passed, no filtered/ignored; 146.48s | `target/story-3-8-final-concurrency.log` |
| `cargo test --locked --no-default-features --test writer_recovery -- --test-threads=1` | 2 passed, no filtered/ignored; 62.73s | `target/story-3-8-final-writer-recovery.log` |
| `cargo test --locked --no-default-features --lib -- --test-threads=1` | 58 passed, no filtered/ignored; 753.06s | `target/story-3-8-final-headless-unit.log` |
| `cargo test --locked --features desktop --lib -- --test-threads=1` | 120 passed, no filtered/ignored; 1190.50s, including the unchanged rendered alignment deadline and exact-row test | `target/story-3-8-final-desktop-unit.log` |
| `cargo test --locked --no-default-features --test cli cli_readable -- --test-threads=1` | 2 passed, 24 unrelated filtered; 46.03s | `target/story-3-8-final-cli.log` |
| `cargo fmt --all -- --check` | Passed at final source | `target/story-3-8-final-format.log` |
| `git diff --cached --check` | Passed after removing trailing blank lines from this plan | Final staged-diff check |

Every matrix row has passing executed evidence through the test map above; no zero-match, ignored or failed invocation is counted as a passing gate. The independent literal row/name manifest was inspected in the complete diff, and Quick review covered the plan, contracts and implementation. No acceptance assertion or timeout was weakened. The full final set above totals 226 test executions across the requested headless/desktop configurations (shared cases execute in both configurations).

## Auto Run Result

Status: built. Story 3.8 publishes schema-8 durable readable keys and raw field aliases, native snapshot-local observations views, additive authoritative discovery and executable CLI raw examples. Explicit preparation upgrades old libraries atomically. Preferred relation/field edits retain direct aliases and reject stale/conflicting changes. Reservations, identities and exact values survive backup, restore and regeneration.

Files changed:
- `src/core/names.rs` and `src/core/mod.rs`: registry, deterministic allocation, direct aliases, reservations, preparation/mutation/discovery, efficient integrity validation and cancellation tests.
- `src/core/storage.rs` and `src/core/import.rs`: schema initialization/compatibility and atomic identity/name publication.
- `src/core/query.rs`: lazy native observations dependencies, snapshot-bound labels/views and preserved legacy relations.
- `src/core/mappings.rs`: centralized identifier quoting and collision/reservation coordination.
- `src/core/backup.rs`, `src/core/history.rs`, `src/core/import/regenerate.rs`: new-schema lifecycle support with old-archive compatibility.
- `src/core/maintenance.rs`: exact supported-version diagnostic assertion; rejection/no-mutation assertions preserved.
- `src/cli.rs`: names prepare/discover/edit commands.
- `src/desktop/model.rs`: shared displayed session-title helper, without a new UI.
- `tests/readable_sql.rs`, `tests/fixtures/readable-sql-expected.json`, `tests/cli.rs`: independent exact-row oracle, naming/upgrade/recovery/snapshot/concurrency regressions and emitted-SQL CLI acceptance.
- This plan: design, code map, review triage, source fingerprints and complete verification evidence.

Review: Quick, one medium finding patched (discovery cancellation), high 0 / medium 1 / low 0; no rejected/deferred findings. Follow-up inspection of the final validation optimization returned no findings. Final verification also corrected a stale diagnostic assertion and removed validation overhead exposed by the unchanged desktop timeout. Follow-up review recommended: false; no unverified review risk remains.

Verification: all required checks passed on final source as recorded above. No pending development gates. Residual limits: this does not claim installed human/agent acceptance, Linux/macOS execution, analytical readable views or large-library performance; those remain with subsequent stories. Commit locally; do not push.

Historical attempts: the initial untracked-research blocker was resolved before this run. The no-subagents blocker was recorded in error and cleared on the user-requested continuation; no production work occurred in those stopped attempts.
