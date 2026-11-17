---
title: 'Publish analytical views with every interpretation change'
type: feature
ticket: 14
created: '2026-11-16'
status: built
baseline_revision: 'cde9edf568a75d9d923db2a6e9d176d4393ebbf5'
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

**Problem:** Analytical views require application registration, and application raw queries duplicate durable definitions. External readers and applications must share one atomic interpretation.

**Approach:** Move semantic generation to the durable publisher, bind application queries to its graph, retain thin legacy projections, and integrate every supported interpretation mutation.

## Boundaries & Constraints

**Always:** Preserve exact types, nulls, multiplicity, keys, aliases, six origin fields, reset/unknown/equal-time rules and strictly earlier bounded cross-source carry. Use affected-robot transactions, immutable naming, writer serialization and publication-aware uncertain-commit reconciliation. Use disposable fixtures and one Cargo coordinator.

**Never:** Access the user's library, silently migrate existing libraries, generate semantic SQL during queries/discovery, rewrite user SQL, introduce a second interpretation engine, or implement maintenance/archive/repair workflows owned by 3.15/3.16. Full regression is deferred until epic completion by explicit user instruction.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |

|---|---|---|---|

| Shared reads | Desktop, CLI and fresh ordinary external process | Same durable dependency graph and independent exact raw/analytical oracle | Missing/incompatible graph fails with upgrade/repair guidance |

| Mutations | Import, names/labels, mappings/removal, alignment/candidate, regeneration | Definitions/discovery/membership and interpretation commit together; unrelated robots stable | Stale edits rejected; rollback retains old graph |

| Held reads | Read transactions and prepared statements across changes | Starting schema, labels, values and bindings retained; subsequent transactions see new graph | Cancellation/read-only/limits/history remain intact |

| Failure | DDL, before/around commit and uncertain outcome | Complete old or complete new publication | Reconcile marker, definitions and authoritative metadata |

</intent-contract>

## Code Map

- `src/core/publication.rs`: existing ordered raw/observations graph, discovery, ownership and fingerprints. Extend with analytical/signals. Separate writer regeneration validation from read-only recorded-definition validation.

- `src/core/query.rs:451-590`: move readable signals and analytical generator wholesale into publisher, replacing hardcoded catalog references. Keep carry/ambiguity/decoder logic. `273-490` currently lazily registers semantic views; replace with durable binding and direct legacy wrappers only.

- `src/core/mappings.rs:279-376`: save/remove embed membership and require publication before commit. Existing import, create-robot and query-name hooks inherit expanded graph.

- `src/core/alignment.rs`, `src/core/alignment_candidates.rs`: native views dynamically join alignment/segments; prove value-only changes need no DDL.

- `src/core/import/regenerate.rs`: schema-9 rejection and source-token-only reconciliation require new-format support and full publication checks.

- `src/core/storage.rs`, `src/core/names.rs`: version acceptance, names/discovery and explicit legacy boundary. New writer format must reject raw-only old writers.

- `tests/external_raw.rs`, `scripts/probe_external_raw.py`: ordinary-client subprocess/session helpers and pinned runtime evidence. Update version/count/regeneration assumptions.

- `tests/readable_signals.rs`, `tests/common/interpretation_fixture.rs`: exact independent interpretation fixtures; `tests/cli.rs`, `src/desktop.rs` (locate module test) expose actual adapters.

## Tasks & Acceptance

**Execution:**

- [x] `src/core/publication.rs`, `src/core/query.rs` -- relocate generation and publish full graph; replace query-time semantics with durable binding and documented direct compatibility projections.

- [x] `src/core/storage.rs`, `src/core/names.rs` -- gate new format and validate reads/discovery without generating semantics; publish analytical discovery.

- [x] `src/core/mappings.rs`, `src/core/import/regenerate.rs`, existing mutation hooks -- atomic graph updates and publication-aware reconciliation; preserve dynamic alignment behavior.

- [x] `tests/external_analytical.rs`, affected adapter/unit fixtures -- exercise every matrix row, exact independent origins, mutation/fault boundaries and real desktop/CLI/external binding.

- [x] `docs/external-raw-development.md`, story evidence -- document retained wrappers/version limits and measure bounded publisher, adapter preparation and external bind/query cost separately.

**Acceptance Criteria:**

- Given a published fixture, when desktop, CLI and fresh external clients query raw and analytical SQL, then all match independent values/types/origins and show binding to one durable graph, with no semantic generation on ordinary reads/discovery.

- Given legacy SQL including SELECT *, when application adapters execute it, then column names/order/types and exact history text remain unchanged through thin durable projections.

- Given each contract mutation, when it commits or fails around DDL/commit, then readers observe only complete publications; held transactions retain old inputs and fresh transactions observe committed inputs.

- Given missing/incompatible stored definitions, when queries or discovery run, then they fail explicitly without fallback or implicit migration.

- Given bounded one/many-session, wide-field and multi-robot fixtures, when publication and all client paths execute, then separate measured costs and source/runtime/fixture identity are recorded.

## Implementation Notes

- Publisher now owns the unchanged analytical carry/ambiguity/decoder SQL and readable signals projection. Durable graph includes `raw`, `analytical`, `observations` and `signals`; all four application compatibility families are direct `SELECT *` projections, preserving historical SQL and column order.

- Fresh libraries use metadata 10 / contract 2 / generator 2. Raw-only schema-9 libraries are rejected by this writer; schemas 5-8 are not silently upgraded and cannot run SQL/discovery without the complete publication. Explicit upgrades and archives remain Story 3.16.

- Snapshot creation validates recorded stored SQL and column manifests once, without generating semantics. Writer uncertain-commit validation additionally regenerates expected definitions from authoritative metadata. The contract relation is checked explicitly. Missing analytical views produce upgrade/repair guidance.

- Mapping create/edit/remove publish within their existing affected-robot transaction. Regeneration publishes and reconciles source revision/token plus full graph in one read transaction. Existing import/name hooks inherit the analytical graph. Alignment continues to join dynamic authoritative values, with external tests asserting unchanged stored hashes.

- `discovery.signal_fields` supplies canonical mapping membership/aliases; `discovery.columns` now describes all durable relations. Existing raw count checks scope themselves to `observations` rather than counting analytical metadata as raw.

- New external tests use ordinary Python DuckDB with pinned local extensions and disposable fixtures only. They cover independent exact raw/analytical manifests, all value/origin members and native types, two attachment aliases, stored dependency SQL, mapping removal, regeneration, held external prepared statements, label/name/import/mapping updates and dynamic alignment. Existing readable/CLI/desktop fixtures remain required acceptance checks.

## Plan Change Log

- Development validation exposed `memory.analytical` shadowing unqualified publication validation; all validation binds explicitly to `lake` and compatibility wrappers no longer repeat snapshot validation. The obsolete failing run was stopped; no passing evidence is claimed from it.

- Format acceptance is explicit: schema 9 is rejected on attachment instead of permitting a newer writer to leave a raw-only publication stale. This is a compatibility gate, not a migration.

## Review Triage Log

### 2026-11-16 - Quick review pass
- verdicts: 2 findings - high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Mapping COMMIT errors lack outcome reconciliation - verified save_signal/remove_signal directly propagate COMMIT errors, unlike import/regeneration; an acknowledged failure can follow durable success. Applied private expected-state/publication reconciliation under the existing writer lock; old/new/corrupt outcomes and external mapping caller passed.
  - `[medium]` `[patch]` Missing or changed discovery SQL bypasses publication validation - verified published_columns and stored_fingerprint cover only the four data view families, while readable_names reads catalog tables. Added an initialization fingerprint covering all seven discovery definitions; dropped/replaced signal_fields in empty/populated libraries now fail explicitly without semantic generation or repair, and focused tests passed.

## Design Notes

Full route: several hundred lines across shared semantics and callers. Predecessor 3.13 raw generator, ownership protection, immutable keys and runtime/alias evidence remain binding. Carry its legacy schema and archive limitations forward; upgrade/archive/maintenance stay deferred. No source/session removal API exists: supported logical removal is mapping removal. Version bump prevents raw-only schema-9 writers from corrupting the expanded graph. Alignment can stay dynamic if executed tests prove atomic changes with unchanged DDL.

## Verification

Only story acceptance and affected callers; no full regression. Record exact commands, nonzero counts, output paths, source revision plus executable-input fingerprints including untracked files. Reuse unchanged predecessor runtime probe evidence.

- `cargo test --locked --no-default-features --test external_analytical -- --test-threads=1 --nocapture`

- `cargo test --locked --no-default-features --test readable_signals -- --test-threads=1 --nocapture`

- `cargo test --locked --no-default-features --test readable_sql readable_raw_manifest_and_legacy_parity -- --exact --test-threads=1 --nocapture`

- Selected three publication cases in `external_raw`, excluding unchanged native runtime gate; record exact names.

- `cargo test --locked --no-default-features --test cli dispatched_cli_query_retains_starting_interpretation_and_cancel_identity -- --exact --test-threads=1 --nocapture`

- `cargo test --locked --lib desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation -- --exact --test-threads=1 --nocapture`

- `cargo test --locked --no-default-features --lib core::import::tests::uncertain_commit_reconciles_durable_source_identity -- --exact --test-threads=1 --nocapture`

- Selected regeneration reconciliation regression; record resolved exact command and count.

- `cargo fmt --all -- --check`; `git diff --check`.

Run timing-sensitive cancellation checks alone. After review, rerun affected checks only; reuse unchanged successful evidence. Windows development acceptance; Linux/macOS remain release preparation.

### Implementation verification handoff

Cargo coordination is serial in `C:/Users/wtoth/Src/hawk-scope/target`; no concurrent Cargo commands. Windows development only. Full regression remains deferred per user instruction.

Final focused checks and their results are recorded below when complete. `inputs.json` under `_bmad-output/verification/story-3.14/` records baseline revision, compiler/environment and per-file SHA-256 plus an aggregate SHA-256, including untracked test sources, local vendor inputs and ignored runtime binaries. Later edits limited to `tests/external_raw.rs` add analytical wide/multi-robot measurements; they do not change inputs compiled by the focused analytical/readable/unit commands.

Required final-gate checks still to execute after review:

- `cargo test --locked --no-default-features --test readable_signals -- --test-threads=1 --nocapture` (the focused manifest result can be reused, but the other four cases must execute).

- `cargo test --locked --no-default-features --test readable_sql readable_raw_manifest_and_legacy_parity -- --exact --test-threads=1 --nocapture`.

- `cargo test --locked --no-default-features --test external_raw -- --skip native_runtime_gate --test-threads=1 --nocapture` selects exactly `held_external_process_observes_atomic_columns_labels_and_rows`, `ordinary_readers_exact_rows_types_aliases_and_rollback`, and `wider_publication_keeps_unrelated_robots_stable`. Includes 24-field/four-robot publisher, adapter and external analytical cost measurements.

- CLI and desktop exact cancellation/snapshot commands listed above, each alone.

- Import uncertain-commit exact command listed above.

- `cargo test --locked --no-default-features --lib core::import::regenerate::tests::restores_missing_rows_rejects_incompatible_state_and_reconciles_exact_token -- --exact --test-threads=1 --nocapture` (includes a matching source token with an incompatible publication marker, which must remain indeterminate).

- Formatting and diff checks after review changes.

The unchanged predecessor native runtime/alias gate is reusable; the runtime file hashes are included in the input manifest. Linux/macOS, explicit upgrade/archive/repair operations and external-reader-safe reclamation remain outside this story.

### Passing focused evidence (2026-11-16, Windows)

Baseline `cde9edf568a75d9d923db2a6e9d176d4393ebbf5` plus executable-input fingerprint **`d3e21985c15eaac3df5c2c01c9c8260a6ed2f9bd674860f52c9c84b6ef252dce`**. Full per-file manifest: `_bmad-output/verification/story-3.14/inputs.json` (110 inputs, including the untracked analytical test, vendor sources and runtime binaries). Environment: Windows 11 build 26200, Rust/Cargo 1.96.0, default features disabled for the tests below; ordinary external Python DuckDB 2.0.0. Python engine and extension hashes match the predecessor pinned runtime. One Cargo coordinator; all test commands used `--test-threads=1`.

| Exact command | Executed/result | Supporting output |

|---|---|---|

| `cargo test --locked --no-default-features --test external_analytical -- --test-threads=1 --nocapture` | 3 passed, 0 failed, 165.83 s | `_bmad-output/verification/story-3.14/external-analytical.log` |

| `cargo test --locked --no-default-features --lib core::publication::tests:: -- --test-threads=1 --nocapture` | 2 passed, 0 failed, 59 filtered, 14.82 s | `_bmad-output/verification/story-3.14/publication.log` |

| `cargo test --locked --no-default-features --test readable_signals readable_signals_manifest_mapping_origins_and_snapshot -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed, 4 filtered, 54.13 s | `_bmad-output/verification/story-3.14/readable-signals-manifest.log` |

| `cargo fmt --all -- --check` | exit 0 | `_bmad-output/verification/story-3.14/format.log` |

| `git diff --check` | exit 0 | `_bmad-output/verification/story-3.14/diff-check.log` |

Post-run input audit shows **only `tests/external_raw.rs` differs** from the focused fingerprint (wide/multi-robot analytical measurements awaiting its final-gate run); all production code, dependencies, runtime, and executed test inputs are unchanged. The delta hash is recorded in `_bmad-output/verification/story-3.14/post-test-input-changes.json`.

Measured two-session fixture: affected publisher DDL 1.45-2.10 s; application snapshot/recorded-graph validation 1.93 s; adapter preparation/query 1.07 s analytical and 0.12 s raw; ordinary fresh external attach/bind/query 0.84-0.88 s analytical and 0.67-0.70 s raw. These are separate phase measurements, not a throughput claim. The external suite also proves unchanged stored hashes during alignment, complete old/new interpretations across held prepared reads, all native origin types, exact large integers/nulls/reset/equal-time behavior, regeneration and mapping removal. The independent expected manifests are checked in `tests/fixtures/interpretation-expected.json` and the shared fixture code; dynamically allocated IDs are substituted only into literal origin rows.

The complete `external-analytical-development.log` (3 passed) is historical development evidence before final defensive checks; reuse the settled-source log above instead. No broad regression was run. Wide/multi-robot measurements, remaining readable cases and adapter/reconciliation final-gate checks remain pending as enumerated above.

### Review correction: wide fixture placement and failed acceptance

Moved the 24-field/four-robot analytical measurement block out of the held-reader fixture into `wider_publication_keeps_unrelated_robots_stable`, where the referenced fields and robots exist. Replaced malformed encoding in this plan and the external-access guide with ASCII ranges; both now contain zero replacement characters. No production code changed.

Executed `cargo test --locked --no-default-features --test external_raw wider_publication_keeps_unrelated_robots_stable -- --exact --test-threads=1 --nocapture` serially on Windows with default features disabled. **1 executed: 0 passed, 1 failed, 3 filtered, 76.62 s.** Supporting output: `_bmad-output/verification/story-3.14/external-wide-before-fix.log`. Tested input manifest: `_bmad-output/verification/story-3.14/wide-inputs.json`, baseline `cde9edf568a75d9d923db2a6e9d176d4393ebbf5`, aggregate SHA-256 `1de12bb564410e959330cd1a1ec05ed69f6fa13f455dfb75784c808b2d52cb12`.

External raw attach/bind/query passed at 957.601 ms. Application snapshot preparation failed at `tests/external_raw.rs:413` with `timeout: Operation deadline exceeded` under the existing 30-second fixture control. Analytical adapter and external measurements were not reached. This was an acceptance failure, subsequently resolved by the read-validation and materialized-carry changes below; no deadline or assertion was weakened and no passing wide evidence is claimed. The diagnosis, fix and passing reruns are recorded below.

### Wide-read performance correction

The wide fixture exposed two separate costs. Recorded read validation prepared and described every graph repeatedly; replacing this with verification of native stored SQL **and the ordered column manifest** in the publication fingerprint reduced snapshot preparation from a deadline failure to about 2 seconds. Publication still binds/describes each definition before recording its column manifest. Added a column-manifest corruption test alongside missing-view and ownership tests.

Ordinary schema-qualified queries now bind directly to durable lake schemas. Thin compatibility wrappers are retained only for explicit `memory` references. The affected registration-measurement unit fixture now publishes its directly inserted mapping and asserts ordinary reads create zero memory views.

Direct durable binding alone did not resolve execution cost: independent Python analytical attach/bind/query measured 6.99 seconds while the application's unchanged 30-second control expired. Explicitly materializing events alone also did not fix it. The publisher now puts each **unchanged carry calculation** behind its own materialized CTE, joined by a private row identity assigned on shared materialized events. This preserves duplicate event multiplicity, carry/tie/ambiguity predicates and public column order/types while avoiding excessive native planner expansion across a wide chain of correlated joins. This change remains one publisher-side interpretation engine. Added separate bind and native execution diagnostic timings.

Runtime settings were inspected without changing them: application 4 threads / 2GB / default optimizer; ordinary Python client 12 threads / 25.0GiB / default optimizer on this machine; both preserve insertion order. The measured cost difference is reported separately; no attribution to compiler optimization or a single setting is claimed.

Settled optimization input fingerprint: `a3a7e01fb5283919de9195cfbe7e7522432baeaebe9dfed69b7a6b85483528be`, per-file manifest `_bmad-output/verification/story-3.14/read-validation-inputs.json`, same baseline/runtime/environment as above. Earlier focused evidence predates these production changes and is superseded by the reruns below. No fixture deadline, semantic assertion or acceptance case was weakened.

### Passing optimization reruns

All commands below use baseline `cde9edf568a75d9d923db2a6e9d176d4393ebbf5` plus fingerprint **`a3a7e01fb5283919de9195cfbe7e7522432baeaebe9dfed69b7a6b85483528be`**, recorded in `_bmad-output/verification/story-3.14/read-validation-inputs.json`. Windows, Cargo/Rust 1.96.0, default features disabled, pinned runtime unchanged; each ran serially with `--test-threads=1`. A post-run hash audit found no changed executable inputs.

| Exact command | Executed/result | Supporting output |
|---|---|---|
| `cargo test --locked --no-default-features --test external_raw wider_publication_keeps_unrelated_robots_stable -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed, 3 filtered, 36.65 s | `_bmad-output/verification/story-3.14/external-wide.log` |
| `cargo test --locked --no-default-features --lib core::publication::tests:: -- --test-threads=1 --nocapture` | 3 passed, 0 failed, 59 filtered, 22.17 s | `_bmad-output/verification/story-3.14/publication-read-validation.log` |
| `cargo test --locked --no-default-features --test external_analytical -- --test-threads=1 --nocapture` | 3 passed, 0 failed, 135.80 s | `_bmad-output/verification/story-3.14/external-analytical-read-validation.log` |
| `cargo test --locked --no-default-features --test readable_signals -- --test-threads=1 --nocapture` | 5 passed, 0 failed, 294.46 s | `_bmad-output/verification/story-3.14/readable-signals-read-validation.log` |

The settled 24-field/four-robot measurement records publisher DDL **5.72 s**, external raw attach/bind/query **0.75 s**, external analytical attach/bind/query **1.56 s**, application snapshot preparation **2.00 s**, native application bind **3.51 s**, native execute **4.74 s**, and complete adapter analytical query **8.55 s**. All original exact-value assertions and 30-second controls passed unchanged.

The full readable suite supersedes the earlier focused readable result. The wide case can be reused at final verification; the other two external-raw cases, readable-raw parity, CLI/desktop cancellation and import/regeneration reconciliation remain the final gate after review. Do not repeat the passing suites absent relevant source/dependency/environment changes. Full regression remains deferred.

- `cargo test --locked --no-default-features --lib core::query::tests::readable_signal_registration_measurements -- --exact --test-threads=1 --nocapture`: **1 passed, 0 failed, 61 filtered, 166.69 s**, same `a3a7e01fb5283919de9195cfbe7e7522432baeaebe9dfed69b7a6b85483528be` fingerprint. Supporting full measurements/profiles and result: `_bmad-output/verification/story-3.14/durable-read-measurements.log`. One-session, three-session, 12-field and eight-robot shapes all assert zero memory views for ordinary SQL and exact legacy/readable parity after durable mapping publication. The initially mistyped module selector matched zero tests; it is not passing evidence and was corrected to the exact command above.

Cargo coordination released after this run; no additional broad checks were run. Remaining CLI/desktop/raw/reconciliation verification belongs to the final gate after review.

### Review fixes: uncertain mapping commits and discovery integrity

- Mapping create/edit/remove now retain their existing lifecycle/writer locks through COMMIT outcome reconciliation. On an uncertain COMMIT they stop the original watchdog, close the original connection and privately inspect a fresh uncancelled read transaction. Success requires the intended mapping ID/owner/revision/name/equivalence/aliases/field membership, or complete removal, **and** full publication validation against authoritative metadata. A complete prior state reports `publication_failed`; unreadable or corrupt publication reports `indeterminate`. Public method signatures and successful return shapes are unchanged.
- Initialization records native SQL for all seven required discovery views in a private `catalog.discovery_publication` fingerprint. Existing publication preflight/read validation compares stored native definitions against that fingerprint without generating semantic SQL. Dropped or replaced discovery views fail with repair guidance, including empty libraries with no per-robot publication. Writers also refuse to publish over damaged discovery. No automatic repair or migration was introduced.
- Focused tests cover old/new mapping states, exact revision and each content component, committed removal and corrupted-publication outcomes; dropped and replaced `discovery.signal_fields` are tested against both snapshot queries and readable-name discovery, with and without a robot, and assert no implicit repair.

Review-fix source state: baseline `cde9edf568a75d9d923db2a6e9d176d4393ebbf5`, aggregate executable-input fingerprint **`c14407fe3bbcf0773d413ecbf3bcdea8bc35d72e6048724e16ee2906b3da1d91`**, full manifest `_bmad-output/verification/story-3.14/review-fix-inputs.json`. Windows/Rust/Cargo/pinned native and Python runtimes are unchanged; default features disabled; serial Cargo/test execution.

The analytical generator, query adapter and runtime did not change in these review fixes. The prior exact raw/analytical/origin, wide-cost and no-registration measurements remain semantic/performance evidence for those unchanged implementations. Focused publication/read and mapping callers are rerun because these fixes alter their validation and commit paths. Remaining exact raw/CLI/desktop/import/regeneration cases are still the final gate; no full regression is requested or run.

Passing focused review-fix evidence (same `c14407fe3bbcf0773d413ecbf3bcdea8bc35d72e6048724e16ee2906b3da1d91` fingerprint; final hash audit found no changed executable inputs):

| Exact command | Executed/result | Supporting output |
|---|---|---|
| `cargo test --locked --no-default-features --lib core::mappings::tests::uncertain_mapping_commit_reconciles_content_removal_and_publication -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed, 64 filtered, 50.43 s | `_bmad-output/verification/story-3.14/mapping-reconciliation.log` |
| `cargo test --locked --no-default-features --lib core::publication::tests:: -- --test-threads=1 --nocapture` | 5 passed, 0 failed, 60 filtered, 47.51 s | `_bmad-output/verification/story-3.14/discovery-integrity.log` |
| `cargo test --locked --no-default-features --test external_analytical mapping_changes_preserve_held_graph_and_reject_stale_edits -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed, 2 filtered, 22.71 s | `_bmad-output/verification/story-3.14/mapping-external-caller.log` |
| `cargo fmt --all -- --check` | exit 0 | `_bmad-output/verification/story-3.14/review-fix-format.log` |
| `git diff --check` | exit 0 | `_bmad-output/verification/story-3.14/review-fix-diff.log` |

Cargo coordination released after these focused checks. Pending final-gate checks remain as stated above; no additional broad suite was run for these review fixes.

## Final verification audit

All required checks are complete. Earlier statements about pending checks are historical handoffs and are superseded here. Parent inspected the production/test diff and both review patches, verified supporting nonzero-count outputs, and audited final source hashes. Final executable fingerprint remains `c14407fe3bbcf0773d413ecbf3bcdea8bc35d72e6048724e16ee2906b3da1d91` on baseline `cde9edf568a75d9d923db2a6e9d176d4393ebbf5`; `../../../../verification/story-3.14/final-input-audit.json` records zero changed inputs. Evidence files are under `_bmad-output/verification/story-3.14/` from repository root. Windows/Rust/Cargo/runtime remain as recorded above; each command ran serially, with cancellation checks alone.

| Final exact command | Executed/result | Output file |
|---|---|---|
| `cargo test --locked --no-default-features --test readable_sql readable_raw_manifest_and_legacy_parity -- --exact --test-threads=1 --nocapture` | 1 passed, 6 filtered, 15.06 s | `final-raw-parity.log` |
| `cargo test --locked --no-default-features --test external_raw -- --skip native_runtime_gate --skip wider_publication_keeps_unrelated_robots_stable --test-threads=1 --nocapture` | 2 passed, 2 filtered, 61.65 s | `final-external-raw.log` |
| `cargo test --locked --no-default-features --lib core::import::tests::uncertain_commit_reconciles_durable_source_identity -- --exact --test-threads=1 --nocapture` | 1 passed, 64 filtered, 28.76 s | `final-import-reconcile.log` |
| `cargo test --locked --no-default-features --lib core::import::regenerate::tests::restores_missing_rows_rejects_incompatible_state_and_reconciles_exact_token -- --exact --test-threads=1 --nocapture` | 1 passed, 64 filtered, 39.56 s | `final-regenerate-reconcile.log` |
| `cargo test --locked --no-default-features --test cli dispatched_cli_query_retains_starting_interpretation_and_cancel_identity -- --exact --test-threads=1 --nocapture` | 1 passed, 25 filtered, 59.56 s | `final-cli.log` |
| `cargo test --locked --lib desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation -- --exact --test-threads=1 --nocapture` | 1 passed, 126 filtered, 72.40 s; default desktop features enabled | `final-desktop.log` |
| `cargo fmt --all -- --check` | exit 0 | `final-format.log` |
| `git diff HEAD --check` | exit 0 after removing extra EOF blank lines in evidence logs | `final-diff.log` |

Reused evidence: optimized analytical SQL, direct adapter binding and no-registration measurement (unchanged by review fixes); all five readable-signal cases; exact external origins and held prepared reads; wide publication/adapter/external timings; pinned runtime feasibility. Review changes touch integrity checks and uncertain mapping commit handling: five integrity tests and the external mapping caller were rerun, and the final raw/import/regeneration/CLI/desktop checks above exercise affected callers. No complete suite was repeated just for parent ownership. There are **23 distinct passing story-specific tests** across final and applicable reused evidence, excluding historical repeats and zero-match runs.

Matrix audit: shared reads are covered by independent external oracle, raw/readable manifests, zero-registration measurement, actual CLI dispatch and rendered desktop dispatch; mutations cover import, mapping create/edit/remove, names/labels, candidate alignment, regeneration and unchanged unrelated robots; held reads cover application and independent external prepared transactions with fresh transaction rebinding; failure coverage includes publication ownership/DDL rollback, import before-commit rollback, uncertain import/regeneration/mapping reconciliation and damaged view/discovery/column manifests. Legacy exact shapes, submitted SQL/history, limits/cancellation and all six value/origin members remain covered by the focused fixtures. No required story check remains pending.

## Auto Run Result

Status: built. Raw and analytical queries now share one durable DuckLake dependency graph. Publication owns all semantic SQL; ordinary reads/discovery generate no semantic views, and explicit memory-qualified historical queries use thin direct projections. Mapping/import/name/regeneration updates publish atomically; alignment is joined dynamically. Fresh libraries use metadata 10 / public contract 2 / generator 2, with explicit old-format rejection rather than implicit migration.

Changed files:
- `src/core/publication.rs`: durable analytical/signals graph, discovery and integrity fingerprints; independent materialized carry calculations preserve semantics with bounded wide-query planning cost.
- `src/core/query.rs`: direct durable binding, thin explicit legacy wrappers, bind/execute measurements and updated no-registration evidence.
- `src/core/mappings.rs`: transactional publication and uncertain-commit reconciliation.
- `src/core/import/regenerate.rs`: new-format regeneration, publication and complete outcome reconciliation.
- `src/core/storage.rs`: metadata version gate and fresh-library initialization.
- `tests/external_analytical.rs`, `tests/external_raw.rs`, `scripts/probe_external_raw.py`: ordinary-client exact oracles, snapshots/mutations/rollback and bounded measurements with supported version preflight.
- `docs/external-raw-development.md`, this plan and verification evidence: supported development recipe, compatibility limits and reproducible results.

Review: quick, two medium findings, both patched and verified; zero high/low, rejected or deferred findings. Mapping reconciliation now checks exact intended contents/removal and complete publication; discovery validation now covers all seven required definitions, including empty libraries. Parent inspected both fixes. Follow-up review recommended: false. Although two medium patches trigger consideration, no specific unverified patch risk remains after targeted regressions and affected-caller checks.

Final validation: 23 distinct focused tests passed; formatter, diff check and source-state audit pass. Full regression intentionally deferred until epic completion, as requested. The initial wide performance failure was fixed without relaxing deadlines or assertions; the passing bounded wide result is 8.55 seconds for the adapter query and 1.56 seconds for the external query under the documented differing runtime settings.

Residual limits: development-only disposable-library contract; external rollout, existing-library upgrades/archives/repair and safe destructive maintenance remain gated on 3.15/3.16. Attachment aliases colliding with schema names remain unsupported by the pinned binder. Windows development evidence only; Linux/macOS remain release preparation. No user library was accessed. Commit locally; do not push.
