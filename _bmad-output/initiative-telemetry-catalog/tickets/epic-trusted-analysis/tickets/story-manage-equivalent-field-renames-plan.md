---
title: 'Manage equivalent field renames'
type: 'feature'
ticket: 2
created: '2026-11-13'
status: 'built'
baseline_revision: '5bd9a6324af1a9ca73736c7e12c837aaee35450e'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/AGENTS.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/deferred-scope.md'
  - 'C:/Users/wtoth/Src/hawk-scope/docs/catalog-handoff.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Separately recorded equivalent fields cannot yet be queried as one signal across a rename, and analysts cannot manage shared names from desktop or CLI.

**Approach:** Add robot-scoped canonical signals with direct source-field and alias associations, shared create/edit/confirmed removal operations, discovery, and generated analytical SQL views.

## Boundaries & Constraints

**Always:** Preserve source identities, originals, raw queries and telemetry. Reuse the single pinned query transaction and serialized transactional writes. Validate declared types and available explicit unit/meaning evidence; unknown evidence requires explicit equivalence for separately recorded bindings. Keep source/session/recording/segment carry boundaries, exact integers, origin field/sequence/time, read-only SQL and explicit reruns. Use standard egui controls, show source/type/unit/session evidence and retain drafts on stale conflicts. User authorized work on master after initial workflow branch halt.

**Never:** Infer equivalence from matching names; convert types/units/meaning; build alias chains, a custom SQL resolver, independent cache or copied telemetry; implement alignment or later chart workspace.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Rename and aliases | Two sessions, old/new equivalent fields, ten names | Each name returns identical exact values and actual field/sequence/time provenance; raw row count unchanged | None |
| Competing bindings | Two mapped bindings observed in one source segment | Most recently observed binding wins, including equal-time source order; reset clears carry | None |
| Compatibility | Different declared type, known unit or meaning; unknown evidence | Known mismatch rejected even if asserted; unknown needs explicit assertion | Clear actionable failure, no partial mutation |
| Namespace and ownership | Other robot, field already mapped, case-only duplicate, alias/provenance collision | No cross-robot mapping, ambiguous alias, chained association or silent suffixing | Atomic rejection |
| Edits and removal | Current/stale revision; confirmed/unconfirmed removal | Current edit succeeds; stale rejects and desktop retains draft; only confirmed current removal succeeds; source preserved | Conflict/confirmation error |
| Snapshot | Pin before mapping edit, create view lazily afterward | Held query keeps original mapping; later query sees committed change | No implicit rerun |
| Recovery | Reopen, regenerate, backup/restore | Stable mapping IDs, names, revisions and field associations; corrupt relationships rejected | Explicit validation failure |

</intent-contract>

## Code Map

- `src/core/storage.rs`: initialize_catalog/validate_schema (schema 3), update_practice writer lock + transaction pattern, discover/fields_selection. Increment library.modified_sequence for mappings; shared metadata parser for explicit unit/units/meaning.
- `src/core/query.rs`: Snapshot pins BEGIN before lazy preparation; RawRelations visitor and prepare_analytical_view build same-connection SQL. Extend observation structs with contributing field ID; preserve existing f_ID and raw names.
- `src/core/import.rs::prepare_fields`: records metadata verbatim; no automatic linking. `src/core/import/regenerate.rs::bind_fields`: preserves bindings; schema compatibility gate must match.
- `src/core/backup.rs`: application tables exported automatically, but validate_telemetry/restore need explicit relationships/version validation; format currently 2.
- `src/cli.rs`: nested RobotCommand and schema discovery patterns; use shared APIs for mapping commands.
- `src/desktop/model.rs`: Catalog::load snapshot and Field::unit; add source field IDs and mapping discovery. `src/desktop/catalog.rs`: fields/details and practice_editor patterns. `src/desktop.rs`: jobs, polling, drafts/refresh; database writes off UI thread.
- `tests/common/fixture.rs`, `tests/common/interpretation_fixture.rs`, `tests/interpretation.rs`, `tests/cli.rs`, `src/desktop/tests.rs`: bounded fixtures and rendered interaction patterns.

## Tasks & Acceptance

**Execution:**
- [x] `tests/mappings.rs`, `tests/common/fixture.rs` -- add tiny normal-import fixtures and literal expected values/origins for rename, aliases, competing bindings and reset before implementing query views.
- [x] `src/core/mappings.rs`, `src/core/mod.rs`, `src/core/storage.rs`, `src/core/backup.rs`, `src/core/import/regenerate.rs` -- implement shared transactional CRUD, evidence/namespace validation, discovery and lifecycle relationship/version checks.
- [x] `src/core/query.rs` -- expose canonical values and alias provenance from the same snapshot using existing analytical windows; retain original bindings.
- [x] `src/cli.rs`, `src/desktop.rs`, `src/desktop/model.rs`, `src/desktop/catalog.rs` -- shared create/edit/remove with expected revision, explicit equivalence and identified removal confirmation; show source evidence and names beside affected fields.
- [x] `tests/mappings.rs`, `tests/cli.rs`, `src/desktop/tests.rs` -- cover matrix including all alias origins, failed atomic writes, desktop actions/draft retention, both adapters querying two sessions, recovery and lazy snapshots.
- [x] `README.md`, `docs/catalog-handoff.md` -- document discovered SQL aliases/provenance, commands, compatibility policy and evidence; preserve historical handoff.

**Acceptance Criteria:**
- Given two sessions across a rename, when CLI and rendered desktop create mappings and run shared ordered SQL, then ten aliases expose the same expected values and provenance without changing raw telemetry.
- Given incompatible/unknown evidence or ambiguous/foreign names, when either adapter requests a mapping, then the shared operation rejects invalid requests and accepts unknown equivalence only with explicit assertion.
- Given a mapping changed by another client, when desktop saves its older draft, then it reports conflict and retains inputs; when current removal is confirmed with identified scope, then source fields and raw results remain intact.
- Given mappings and a pinned reader, when edits and lifecycle operations occur, then starting query interpretation is stable and newly opened/restored libraries expose the expected committed relationships and results.

## Implementation Notes

- Implemented metadata schema **4** and archive format **3**, retaining typed-payload layout 1. Schema 1–3 libraries and older archives are rejected without migration. Updated startup, regeneration, backup identity, restore and relationship validation gates together.
- Direct `catalog.signals(id, robot_id, name, revision, assert_equivalent)`, `signal_fields(signal_id, field_id)` and `signal_aliases(signal_id, name)` tables. Serialized full-replacement writes publish `library.modified_sequence`; removal checks both expected revision and repeated signal ID.
- Canonical names and aliases project the same carried observation with exact value and actual `_origin_field_id`, `_origin_sequence`, `_origin_time_us`; `catalog signal_names`/`schema` discover exact SQL names. Original fields and raw telemetry are untouched.
- Desktop editor is isolated in `src/desktop/signal_ui.rs`, invoked beside selected field details. It uses standard egui controls and background jobs. Refresh preserves stale drafts; explicit revision adoption exposes current names and source fields and resets removal confirmation.
- An existing prior-story desktop process initially locked `target/debug/hawk-scope.exe`. The parent agent exported its edited SQL to `target/story-3-2-preserved-sql-draft.sql` through the UI, then closed it gracefully. No forced process termination or lost SQL draft.

## Plan Change Log

- No acceptance scope changed. Used a separate desktop editor module for maintainability while retaining the planned catalog/model/job integration.

## Review Triage Log

### 2026-11-13 — Quick review pass
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Retained drafts cannot deselect fields moved to another signal — verified `signal_ui.rs` disables every elsewhere-owned checkbox even if selected, while core validation rejects the retained association. Trivial guard correction enables deselection only; rendered regression required. No public surface or new state.

## Design Notes

Full route: estimated 700+ lines across persistence, query, adapters and tests. High risk because incorrect identity silently changes conclusions. Direct signal, signal_fields and signal_aliases application tables prevent cycles. Full-replacement edits with expected signal revision provide atomic membership/name changes. Each field belongs to at most one signal. Alias names are quoted SQL columns in the existing analytical relation, with discovered origin field/sequence/time columns. Validate ASCII case-insensitive collisions including generated provenance names and reserved internal names; DuckDB duplicate-column suffixing is not validation.

Carry one canonical observation struct selected from any associated field before the existing continuity windows; do not coalesce separately carried fields, which can prefer stale values. All aliases project the same carried observation. Known explicit metadata must agree exactly; absence is not compatibility. A name addition to one binding does not itself assert equivalence of separate fields. Preserve story 3.1 local reference/unknown alignment policy. Record any schema/archive bump and update every compatibility gate and recovery test consistently before introducing persisted objects; no silent old-library reinterpretation.

## Verification

Run sequentially with tiny fixtures and fresh 30-second Controls for operations. Compilation is outside operation deadlines. Reuse successful evidence, rerun only affected checks after fixes.

- `cargo fmt --all -- --check`
- `cargo test --locked --no-default-features --test mappings --test interpretation -- --test-threads=1`
- `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1`
- `cargo test --locked --no-default-features --lib -- --test-threads=1`
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`
- `cargo build --locked --features desktop`
- `git diff --check`

Record actual outputs, durations and matrix test names. Rendered desktop interaction tests are the UI acceptance surface for this story; installed human delivery remains 3.7.

### Implementation verification — 2026-11-13

All **110 distinct tests** in the planned suites have passing evidence, reusing successful checks and rerunning affected checks after fixes. New normal-import fixtures contain two to six observations; new API operations use fresh 30-second Controls and new CLI calls set `--timeout-seconds 30`. Compilation is outside those operation deadlines.

| Command | Actual result / duration | Evidence |
|---|---|---|
| `cargo test --locked --no-default-features --test mappings --test interpretation -- --test-threads=1` (final) | 4 interpretation + 3 mappings passed; 52.16s + 47.92s tests; 136.28s wall including 34.48s compile | `target/story-3-2-interpretation-mappings-final.log` |
| `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1` | Backup 5/5 (53.05s), CLI 13/13 (87.74s), regeneration 2/2 (31.79s); 216.69s wall including compile | `target/story-3-2-cli-recovery.log` |
| `cargo test --locked --no-default-features --lib -- --test-threads=1` | 34 passed, one outdated supported-version expectation failed; 125.96s test time | `target/story-3-2-core.log` |
| `cargo test --locked --no-default-features --lib core::maintenance::runtime_tests::unsupported_and_malformed_schema_refuse_before_mutation -- --test-threads=1` | Updated expected supported schema from 3 to 4; 1 passed (8.97s); 21.20s wall | `target/story-3-2-core-fix.log` |
| `cargo test --locked --no-default-features --lib core::mappings:: -- --test-threads=1` (final) | 1 passed, 0.80s; 14.14s wall including compile | `target/story-3-2-validation-final.log` |
| `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1` | 47 passed; new test helper failed because egui texture deltas were not cleared; 78.39s tests | `target/story-3-2-desktop.log` |
| `cargo test --locked --features desktop --lib desktop::tests::rendered_shared_names_create_query_conflict_and_remove -- --test-threads=1` | Corrected helper to match existing harness; complete rendered journey passed in 15.70s; 33.14s wall | `target/story-3-2-desktop-mappings.log` |
| `cargo build --locked --features desktop` | Passed; 22.21s wall | `target/story-3-2-build.log` |
| `cargo fmt --all -- --check` | Passed after formatting | Final verification command output |
| `git diff --check` | Passed; only repository LF/CRLF normalization notices | Final verification command output |

Matrix evidence:

- `aliases_follow_latest_binding_reset_and_pinned_mapping`: normal-import two-session rename, 10 aliases and all actual origins, exact 9007199254740993, equal-time competing bindings, reset nulls, raw count unchanged, stale edits, confirmed removal, lazy held snapshot and new-reader alias replacement/removal.
- `evidence_namespace_ownership_and_atomic_validation`: known unit/meaning/type mismatches even when asserted, unknown evidence assertion, single-binding name addition, case-only/provenance/reserved collisions, foreign fields/removal, one-signal ownership, unchanged publication sequence after failed edit and name discovery.
- `mappings_survive_reopen_regeneration_and_backup`: removed external input, stable signal ID/revision/names/field association and exact analytical results after regeneration, reopen and archive restore.
- `core::mappings::tests::corrupt_relationships_and_explicit_evidence_are_rejected`: dangling aliases, duplicate associations, foreign ownership, provenance collision, invalid revision and conflicting unit evidence; shared validator is used at startup and archive verification.
- `cli_shared_names_across_sessions_and_confirmed_removal`: explicit equivalence rejection/acceptance, ordered two-session SQL, all ten aliases and origin triples, schema discovery, stale/unconfirmed removal rejection and preserved raw rows.
- `rendered_shared_names_create_query_conflict_and_remove`: rendered field action, text input and binding selection, evidence rejection, explicit equivalence, shared save/query path, all ten alias origins, conflict draft retention through refresh, explicit reviewed revision adoption, previous result/run identity retained, and removal confirmation using persisted scope despite unsaved draft text.

Resolved during implementation: recovery test compared alias order even though association order is not semantic (normalized expected aliases); existing maintenance test still expected schema 3; rendered test helper needed explicit texture-delta clearing. A Windows script encoding issue in inserted punctuation was repaired before final compilation. No acceptance work deferred. Final changes also keep relationship preflight in a consistent metadata transaction and reuse loaded mapping records during validation; the pinned analytical query transaction remains unchanged.

Rendered tests are automated UI evidence. No new native human/installed acceptance is claimed; that remains story 3.7 as planned.

## Prior Auto Run Result

Initial branch-only halt superseded: user explicitly authorized continuing on master. Initial clean tree and writable index verified; the sole new untracked file on resume was this workflow result/plan. No unrelated edits exist.

## Auto Run Result

Built on master with explicit user authorization. Implemented robot-scoped equivalent field associations, canonical and alternate query names, exact origin provenance, transactional CLI/desktop editing, confirmed source-preserving removal, stale-draft recovery, and snapshot/recovery validation.

Files changed:
- `src/core/mappings.rs`, `src/core/mod.rs` — shared mapping API, compatibility, namespace and relationship validation.
- `src/core/query.rs` — snapshot-bound canonical carry and SQL aliases with field/sequence/time origins.
- `src/core/storage.rs` — schema 4 tables, consistent startup preflight and discovery.
- `src/core/backup.rs`, `src/core/import/regenerate.rs`, `src/core/maintenance.rs` — archive 3/lifecycle compatibility and validation checks.
- `src/cli.rs` — shared signal list/create/edit/remove and schema discovery.
- `src/desktop.rs`, `src/desktop/catalog.rs`, `src/desktop/model.rs`, `src/desktop/signal_ui.rs` — background editor, field evidence, retained conflicts and removal confirmation.
- `tests/mappings.rs`, `tests/common/fixture.rs`, `tests/cli.rs`, `src/desktop/tests.rs` — bounded core/recovery, CLI and rendered UI acceptance.
- `README.md`, `docs/catalog-handoff.md` — usage, compatibility and handoff documentation.
- This plan — intent, implementation, review and verification evidence.

Quick review: one medium finding, patched; zero high/low findings, rejected findings or deferrals. The checkbox now permits removing selected fields owned by another signal while preventing their re-addition. Added a rendered regression; original reviewer reinspected and confirmed resolution with no newly introduced issue. Follow-up review recommendation: false (one medium patch, no residual unverified risk identified).

Post-review verification ran all planned commands sequentially, all passing. Evidence: `target/story-3-2-post-review.log`.
- Formatting passed (0.93s).
- Interpretation 4 + mappings 3 tests passed (52.05s + 47.62s; command 111.10s).
- Backup 5 + CLI 13 + regeneration 2 tests passed (47.51s + 78.23s + 28.30s; command 183.23s).
- Core library 35 tests passed (123.51s; command 125.12s).
- Desktop 49 tests passed (83.56s; command 85.39s).
- Desktop build passed (14.60s); whitespace check passed.
- Total: 111 passing tests in the complete post-review run. Every matrix row is covered by the named tests above, all executed and passing; the additional conflict regression also passed.

Parent read the complete staged baseline diff and the patch, independently checked the literal competing-binding/reset oracle against fixture observations, and inspected test output. Source identities and raw row counts remain unchanged. Changes are reviewed for local commit; no push.

Compatibility limitation: metadata schema 1–3 and archive formats before 3 require original-log recovery using a compatible application. No automatic migration or new human installed acceptance is claimed; the latter remains story 3.7. Prior SQL draft preserved under target as recorded above.
