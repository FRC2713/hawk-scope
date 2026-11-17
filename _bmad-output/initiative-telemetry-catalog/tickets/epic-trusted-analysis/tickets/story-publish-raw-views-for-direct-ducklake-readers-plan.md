---
title: 'Publish raw views for direct DuckLake readers'
type: feature
ticket: 13
created: '2026-11-16'
status: built
baseline_revision: '8f39880acfb00bb07c0d375b86074257c1b7946b'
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

**Problem:** Readable raw views currently require application registration; ordinary external DuckDB clients cannot discover and query them directly.

**Approach:** Prove the pinned runtime first, then atomically publish durable raw dependencies, observations and SQL discovery with imports and identities. Establish a version marker rejecting old writers and a tested read-only attachment recipe.

## Boundaries & Constraints

**Always:** Use tiny disposable libraries, exact independent raw oracles, current immutable naming identities and direct aliases, native SQL, transactional publication and affected-robot generation. Preserve types, nulls, multiplicity, source identity, legacy application behavior and unrelated definitions. Record failed native probes before choosing any tested runtime change. One Cargo coordinator.

**Never:** Touch the user's library, silently migrate existing libraries, require application bootstrap in external readers, promise external rollout before 3.15/3.16, implement analytical consolidation or maintenance/archive upgrades owned by later stories, or run full regression suites. User explicitly defers full regression until epic completion.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Runtime | Persistent view chain, replacement, two aliases and schema-name collisions | Fresh ordinary clients bind durable dependencies; held transaction retains starting definitions | Record exact failing SQL and supported alias limits; select tested runtime change if needed |
| Raw publication | Empty robot, first/additional import, new fields, unsupported raw type, multiple robots | Typed empty views or documented no-fields state; exact integers/lists/BLOBs/nulls/repeated rows and isolation | Rollback leaves old complete publication |
| Names and discovery | Display/query-name changes and retained aliases | SQL discovery exposes exact names/types/keys/labels/bindings/aliases/units/semantics/version; aliases resolve directly | Existing conflicts and reservations remain enforced |
| Failure and snapshots | Failed/cancelled publication, uncertain commit, external held reader | Old or new complete definitions, discovery and rows; success reconciliation checks publication as well as sources | No successful stale/partial publication |
| Version/read-only | New format, old library, wrong path, offline reopen | Old writers reject new format; reads never migrate/create; existing catalog unchanged | Clear incompatible/upgrade guidance |

</intent-contract>

## Code Map

- `src/core/query.rs:398`: existing raw robot typed sparse projection and observations wrapper; share generation with publisher without removing application registration until 3.14.
- `src/core/names.rs:52`: parameterize hardcoded lake references in session title SQL and metadata checks. `publish` allocates names; `set_query_name` commits separately and needs publication hook. `prepared` currently recognizes only schema 8.
- `src/core/storage.rs:249`: schema validation accepts 5–8; new format must reject old writers. `create_robot` creates payload/name state transactionally; `update_practice` can use dynamic labels.
- `src/core/import.rs:924`: publish after telemetry/alignment and before BeforeCommit. `reconcile_commit` currently checks only source presence, insufficient for durable publication.
- `src/core/import/regenerate.rs`, `src/core/backup.rs`: guard unsupported new-format operations explicitly rather than producing incomplete archives or publications; integration belongs to later stories.
- `tests/common/interpretation_fixture.rs`, `tests/fixtures/readable-sql-expected.json`: tiny normal imports and independent literal oracle to reuse.
- `docs/runtime-baseline.md`, `target/runtime-package/{duckdb,build}`: pinned v2.0.0 native source/build; PATH CLI is incompatible v1.4.0. Build matching ordinary shell or use verified matching client; never substitute application registration.

## Tasks & Acceptance

**Execution:**
- [x] `tests/external_raw.rs`, `scripts/` probe helper and evidence — first run fresh native runtime probes, capture engine/extension hashes, SQLite source/WAL, stored dependencies, replacement/rollback/read-only/alias behavior.
- [x] `src/core/query.rs`, `src/core/names.rs`, new `src/core/publication.rs`, `src/core/mod.rs` — reuse raw SQL generation and publish catalog-local raw/observations dependencies and SQL discovery, with a contract/generator marker and affected-robot validation.
- [x] `src/core/storage.rs`, `src/core/import.rs`, `src/core/names.rs` — version new libraries and hook atomic robot/import/name publication, dynamic labels and uncertain-commit reconciliation; preserve explicit legacy upgrade boundaries.
- [x] `src/core/backup.rs`, `src/core/import/regenerate.rs` — fail clearly for new-format operations not yet supported, if existing checks do not already do so safely.
- [x] `tests/external_raw.rs`, focused existing raw tests — cover every matrix row through actual fresh ordinary processes, including rollback and held-reader replacement; measure bounded publication versus client binding/query cost and unrelated definition stability.
- [x] `docs/` internal direct-access recipe and evidence — record explicit SQLite prefix, existing path/data root, migration disabled, preinstalled extensions, offline setup, alias/collision limits and version preflight; mark as development-only pending later lifecycle stories.

**Acceptance Criteria:**
- Given a closed application and disposable published library, when fresh ordinary clients attach under two aliases and inspect/query views, then independent exact raw rows/types/nulls/multiplicity and SQL discovery agree without Hawk Scope registration.
- Given empty robots and subsequent imports or name edits, when a transaction commits, then all new identities, aliases, columns, rows and discovery become available together while unrelated robot definitions remain stable.
- Given failure before commit or a held native read transaction, when publication is rolled back or replaced, then readers observe a complete old/new publication and uncertain success is reconciled against durable definitions and authoritative metadata.
- Given supported packaged binaries and existing/wrong/legacy catalog paths, when the documented read-only recipe executes offline, then attachment cannot implicitly migrate/create and the new format prevents old Hawk Scope writers.

## Implementation Notes

- Native gate first: ordinary installed Python DuckDB 2.0.0 (`d54cbbe3df`) loads the unchanged packaged extensions. Initial native evidence is in `../../../evidence/external-raw/external-raw-native-probe.log` (schema/catalog alias collision), `../../../evidence/external-raw/external-raw-native-probe-complete.log` (missing WAL blocks writer commit), and `../../../evidence/external-raw/external-raw-native-probe-wal.log` (passes after initializing the disposable SQLite catalog in WAL, matching normal application initialization). No runtime change was needed. An unnecessary matching-shell CMake build was stopped; no packaged binaries changed.
- New libraries use metadata schema 9; existing schema 5-8 libraries keep their explicit upgrade boundary. Old writer acceptance `[5,6,7,8]` rejects 9. Existing backup identity and regeneration schema checks already reject 9, so no incomplete archive/regeneration implementation was added.
- `publication.rs` shares raw/observations SQL generation with legacy application registration, publishes only affected robot definitions and per-robot column discovery, and protects unowned relation collisions. Native SQL dependencies use catalog-local schemas. Imports, robot creation, and query-name aliases publish in the same transaction. Session labels remain dynamic. Reconciliation checks authoritative generated fingerprints, stored SQL hashes and column discovery as well as source membership.
- SQL discovery is `discovery.contract`, `identities`, `columns`, `sessions`, `sources`, and `publications`. The internal recipe is `docs/external-raw-development.md`. Schema-name aliases are explicitly unsupported by the pinned binder; distinct ordinary aliases work. No application bootstrap is called by external processes.
- Tiny acceptance fixtures cover exact BIGINT/list/BLOB/null/repeated rows, empty robots, additional fields, aliases, dynamic labels, rollback, independent held/prepared readers, fresh transaction rebinding, and unrelated-robot definition stability. The bounded width probe uses 24 fields / 4 robots. Diagnostics record generation/DDL time separately from fresh-process attach/bind/query wall time.

## Plan Change Log

## Review Triage Log

### 2026-11-16 — Quick review pass
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` `src/core/publication.rs:93` exact-case catalog lookup could overwrite an unowned differently-cased view. Verified against CREATE OR REPLACE and ASCII-folded naming. Fixed lookup with ASCII-only folding; regression proves preserved SQL/value and rolled-back alias, revision and library sequence. Two affected caller checks passed. No rejected or deferred findings.

## Design Notes

Full route exceeds 100 lines across publication, mutation hooks and external fixtures. Clean master baseline and metadata refresh passed. Predecessor 3.9's native raw/readable naming, direct aliases, exact legacy shapes and immutable keys remain binding. Keep query-local analytical generation intact for 3.14. Favor SQL discovery over authoritative tables with dynamic labels, avoiding redundant DDL for value-only edits. Persistent dependency SQL must not capture memory or caller aliases. A failed runtime gate is evidence to investigate a minimal tested runtime change, not permission to impose lake as the only alias.

## Verification

Run only story-specific acceptance and affected callers, per user instruction. No full library/desktop/epic regression gate. Record exact commands, baseline plus changed/untracked source fingerprint, nonzero executed counts and supporting output. Reuse valid evidence after review.

- `cargo test --locked --no-default-features --test external_raw -- --test-threads=1 --nocapture` — all new story matrix cases, including independent external processes, pass.
- Select exact relevant `readable_sql` cases after inspection for changed raw generation/naming callers; record concrete names/commands and nonzero counts before completion.
- Execute ordinary-client native probes with exact commands captured in evidence, before runtime/production changes; retain failing and passing output and hashes.
- `cargo fmt --all -- --check` and `git diff --check`.

Timing-sensitive cancellation runs alone. Tests and native probes must never overlap Cargo builds or executables being relinked. Windows development acceptance only; later release/platform/maintenance/upgrade checks remain outside this story.

### Implementation verification evidence (2026-11-16)

Environment: Windows 11 build 26200 x64, Rust/Cargo 1.96.0, Python 3.14.2, ordinary Python DuckDB 2.0.0, packaged DuckLake/SQLite hashes and native source IDs printed in each native-gate log. Cargo features: `--no-default-features`, lockfile enforced; serial build coordinator and `--test-threads=1`. No full regression suites or private libraries were accessed.

Source baseline `8f39880acfb00bb07c0d375b86074257c1b7946b`; final content fingerprint **61187168d379e22f6a21e7a3a24e8e4a56357d55591af2549e55aa1d4c723781**. `../../../evidence/external-raw/external-raw-source-state-final.json` records SHA-256 of all 87 source/dependency/test inputs (including untracked `publication.rs`, `external_raw.rs`, and native Python helper), environment and baseline. Plan/docs/logs are outside the executable-input fingerprint. Earlier native results and intermediate 2/3/4-test successes remain supporting historical evidence; final commands below supersede them.

- Native initial commands, before production edits: `python scripts/probe_external_raw.py`, logs `../../../evidence/external-raw/external-raw-native-probe.log`, `../../../evidence/external-raw/external-raw-native-probe-complete.log`, `../../../evidence/external-raw/external-raw-native-probe-wal.log`. First two failed (schema/caller-alias collision; non-WAL writer locking); WAL gate passed. Final expanded native gate runs within `external_raw::native_runtime_gate`, including fresh processes, preserved SQLite catalog bytes, wrong-path native failure/no creation, rejected legacy preflight, stored dependencies, alias limits, rollback, replacement and held-reader snapshots. Hashes show unchanged packaged runtime inputs; no runtime version adjustment was necessary.
- Selected caller command template: `cargo test --locked --no-default-features --test readable_sql <CASE> -- --exact --test-threads=1 --nocapture`. Each executed **1 test, passed** (6 filtered out): `readable_raw_manifest_and_legacy_parity` (15.18s), `readable_aliases_labels_and_held_snapshot_are_stable` (39.00s), `readable_scopes_collisions_isolation_and_mapping_reservations` (34.53s), `readable_concurrent_allocation_and_retired_relation_reservations` (18.17s), `readable_import_rollback_limits_and_cancellation` (22.63s). Supporting logs: `../../../evidence/external-raw/external-raw-<CASE>.log`. Production and these caller fixtures remained unchanged after these runs; only new external-test identity assertions/formatting followed. Earlier source fingerprint `3170c9669d06dfc9ce6e15d921d6be70e96be4e14a7f9598ff4a2cd338210526` identifies the same production/readable inputs.
- `cargo test --locked --no-default-features --test external_raw -- --test-threads=1 --nocapture` - **4 passed, 0 failed/ignored/filtered**, 68.00s; `../../../evidence/external-raw/external-raw-tests-verified.log`. Exact source fingerprint is the final manifest above. Repeated after the shared metadata lookup was parameterized and explicit source-identity assertions added; earlier evidence was not substituted for the affected final code.
- `cargo test --locked --no-default-features --lib core::import::tests::uncertain_commit_reconciles_durable_source_identity -- --exact --test-threads=1 --nocapture` - **1 passed, 0 failed, 58 filtered**, 19.64s; `../../../evidence/external-raw/external-raw-reconcile-verified.log`, same final fingerprint. It proves successful reconciliation, missing-source failure, and indeterminate outcomes for corrupted generator marker, stored view SQL, column discovery, and unreadable catalog.
- `cargo fmt --all -- --check` and `git diff --check` - both exit **0**, logs `../../../evidence/external-raw/external-raw-fmt.log` and `../../../evidence/external-raw/external-raw-diff-check.log`. Final fingerprint check confirmed all 87 executable inputs unchanged after verification.
- Measured final development fixture costs: import plus subsequent label/name updates **7.406s** (includes full import work); ordinary fresh-process attach/bind/query **785ms**. The 24-field/4-robot fresh-client case took **854ms**. Per-affected-robot SQL generation/DDL timings are emitted individually as `raw_publication_generated` in the acceptance log (roughly 0.5-0.9s), distinct from total import and client startup/binding. These are bounded tiny-fixture measurements, not production throughput claims.

Broader full library/desktop/epic regressions intentionally deferred per user instruction. The legacy archive-containing `readable_explicit_upgrade_old_versions_and_rollback` and backup/regeneration fixture are not part of this focused run: they synthesize old libraries by downgrading the default newly created schema and will need accurate legacy fixtures now that default creation is schema 9. This is not evidence of an archive pass. Actual legacy version preflight/no-migration is covered in the native test. Linux/macOS and later maintenance/archive/recovery release gates remain outside this story.

### Review fix: native case-insensitive ownership (2026-11-16)

Finding at `publication.rs` ownership lookup: a differently-cased unowned view could evade the exact `table_name` comparison. Fixed with SQL `translate` over ASCII A-Z and Rust `to_ascii_lowercase`, matching native identifier equality without introducing Unicode case folding. The focused regression creates native `observations."REPORT"`, attempts query alias `report`, and verifies `publication_conflict`, unchanged stored SQL and row value, no new alias, unchanged preferred name/revision and library sequence, and intact existing robot publication.

Tested source baseline remains `8f39880acfb00bb07c0d375b86074257c1b7946b`; new fingerprint **df16ead866d8ea331ba07553fb8f14929772a195de0f91cd6e1d44346b5eaf6a**, all 87 tracked/untracked executable inputs and environment recorded in `../../../evidence/external-raw/external-raw-source-state-case-ownership.json`. Same Windows/Rust/Python/runtime/features as above; serial coordinator.

- `cargo test --locked --no-default-features --lib core::publication::tests::differently_cased_unowned_view_rejects_alias_and_rolls_back -- --exact --test-threads=1 --nocapture` - **1 passed, 0 failed, 59 filtered**, 6.04s; `../../../evidence/external-raw/external-raw-case-ownership.log`.
- `cargo test --locked --no-default-features --test external_raw ordinary_readers_exact_rows_types_aliases_and_rollback -- --exact --test-threads=1 --nocapture` - **1 passed, 0 failed, 3 filtered**, 29.76s; `../../../evidence/external-raw/external-raw-case-ownership-caller.log`.
- `cargo test --locked --no-default-features --test readable_sql readable_aliases_labels_and_held_snapshot_are_stable -- --exact --test-threads=1 --nocapture` - **1 passed, 0 failed, 6 filtered**, 35.85s; `../../../evidence/external-raw/external-raw-case-ownership-readable.log`.
- `cargo fmt --all -- --check` and `git diff --check` - **exit 0**; `../../../evidence/external-raw/external-raw-case-ownership-fmt.log`, `../../../evidence/external-raw/external-raw-case-ownership-diff.log`. Confirmed all 87 executable-input fingerprints unchanged after tests.

No focused checks remain pending for this fix. No broader suite is needed: raw generation/types, runtime attachment, snapshot semantics, and reconciliation are unchanged; previous evidence for these remains valid. The affected valid naming/import/rollback paths are explicitly rerun rather than relying only on the new rejection regression.

## Auto Run Result

Status: built. Durable raw/observations views and SQL discovery now publish atomically for new schema-9 libraries, with shared raw SQL generation, retained direct aliases and publication-aware uncertain-commit reconciliation. Existing libraries are not migrated. The pinned runtime passed the ordinary-client feasibility gate; no runtime upgrade was needed.

Files changed:
- `src/core/publication.rs`: shared raw projections, catalog-local publication/discovery, ownership checks and validation.
- `src/core/storage.rs`, `src/core/import.rs`, `src/core/names.rs`, `src/core/mod.rs`: schema-9 initialization, transactional hooks, version recognition and reconciliation.
- `src/core/query.rs`: shared raw generator, preserving application registration until 3.14.
- `tests/external_raw.rs`, `scripts/probe_external_raw.py`: native probes, exact oracle, held readers, rollback, aliases and bounded-cost acceptance.
- `docs/external-raw-development.md`: attachment recipe, compatible client and limitations.
- This plan and `../../../evidence/external-raw/`: source/runtime fingerprints, commands and supporting outputs, including failed initial probes.

Review: quick; one medium patch applied, zero high/low/rejected/deferred findings. Follow-up review recommended: false. Parent inspected the complete diff and correction.

Final verification audit: runtime is covered by the executed native gate; raw publication by exact-row and width/isolation cases; naming/discovery by aliases and held-reader cases; failures/snapshots by rollback, held-reader and reconciliation tests; versions/read-only by legacy preflight, unchanged catalog bytes and missing-path failure. Initial final suite: four external tests, one reconciliation test, five selected readable tests. Review: one passing ownership regression and two affected caller reruns. All 87 final source-input hashes verified. Supporting outputs preserved in tracked evidence. Earlier successful checks of unchanged generation, native runtime, snapshots and reconciliation are reused. Formatting/diff checks pass. No full regression suite was run.

Residual limits: schema-colliding attachment aliases are unsupported. External support remains gated on 3.15/3.16; analytical consolidation belongs to 3.14. New-format backup/regeneration remain explicitly rejected pending lifecycle integration. Synthetic legacy archive fixtures need accurate legacy layouts before full regression. Windows development evidence only; bounded timings are not general throughput claims. No user library was accessed. Commit locally; do not push.
