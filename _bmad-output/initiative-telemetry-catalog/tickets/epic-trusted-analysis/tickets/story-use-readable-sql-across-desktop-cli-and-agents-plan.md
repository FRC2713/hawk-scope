---
title: 'Use readable SQL across desktop CLI and agents'
type: feature
ticket: 10
created: '2026-11-17'
status: built
baseline_revision: '34f9933d9ecd983629affebc98b7b138ccaa6c73'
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
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/tickets/story-use-readable-sql-across-desktop-cli-and-agents.md
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Published readable bindings exist, but desktop generators and packaged agent guidance still use opaque identifiers. Consumers lack integrated evidence for readable workflows and offline native discovery.

**Approach:** Consume one snapshot's published discovery across desktop, CLI and both agent packages, preserve explicit editable SQL and execution evidence, and package an executable direct-client guide.

## Boundaries & Constraints

**Always:** Preserve exact source selection, read-only validation, limits/cancellation, typed precision, null/alignment/origin semantics, immutable history and explicit reruns. Use existing egui controls and replacement protection. Use tiny disposable libraries and independent expected rows. Implement only ticket 3.10.

**Never:** Derive bindings from display names, silently widen or substitute stale selections, rewrite history, overwrite reports, reimplement durable semantics, restore removed compatibility/upgrade scaffolding, access user libraries, or push. User explicitly defers full regression to epic end; run only necessary story checks. Installed human and actual both-model acceptance remains 3.12; deterministic packaged helper fixtures must not be called model conversations.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Four tasks | Published exact raw binding, session, pair and mapped signal | Actual emitted SQL uses readable relations/columns/keys, explicit projection/order/limits; executes independent equivalent oracle | Missing/ambiguous binding lists candidates or refuses; never guesses |
| Desktop draft | Catalog selection, raw/analytical action, edited buffer | Selection alone leaves SQL/result unchanged; explicit action prepares exact editable SQL; cancel replacement retains edits | Running/failed/empty/cancel states retain normal Previous result behavior |
| History/reports | Supported ID SQL and readable SQL, existing output | SQL read/export unchanged; explicit rerun adds linked current execution; reports retain precision/context and old files | No overwrite or silent rerun |
| Concurrent discovery | Held query while names, mappings/import change | Held labels/bindings/results stable; fresh explicit query sees committed state | Invalid stale binding advises refresh without substitution |
| Packaged/native consumers | Both installed skill packages and fresh offline native client | Same published four-task examples; ambiguity/null/alignment guidance; native read-only discovery/raw/analytical parity | Version/path/setup failures explicit; no automatic migration/registration or false app history/limits claims |

</intent-contract>

## Code Map

- `src/core/names.rs`: Discovery/Binding/AnalyticalBinding and raw/full_history/session/comparison/rename examples already authoritative. Reuse quoting and Snapshot::readable_names; do not add another naming engine.
- `src/desktop/model.rs`: Catalog::load uses a snapshot but lacks readable discovery; field_sql/session_sql currently emit opaque bindings/SELECT *. Load names in that same snapshot and generate all tasks from exact published bindings.
- `src/desktop/catalog.rs`, `src/desktop/signal_ui.rs`: adjacent catalog actions and technical details. Reuse `src/desktop.rs` use_sql/use_history_sql and replacement state; query_ui already preserves previous results.
- `src/cli.rs`: names discover already emits examples. `src/core/query.rs` prepare errors lack actionable stale-discovery guidance; preserve error classification/read-only behavior.
- `skills/hawk-scope/scripts/run_query.py`: bounded helper lacks names discover routing. Shared `skills/hawk-scope/{SKILL.md,query-contract.md,setup.md}` is packaged for both agents; remove ordinary legacy examples and stale memory references.
- `scripts/package_agent_skills.py`, `scripts/verify_agent_skills.py`, `tests/test_agent_skills.py`: shared packaging and bounded workflow harness. `tests/test_agent_journeys.py` supplies report precision/no-overwrite checks.
- `tests/cli.rs`, `tests/readable_sql.rs`, `tests/readable_signals.rs`, `tests/common/query_consistency_fixture.rs`: reuse tiny discovery and interpretation fixtures, actual generated-example execution and exact manifests.
- `docs/external-raw-development.md`, `scripts/probe_external_raw.py`: verified pinned native runtime recipe and discovery. Current HEAD requires metadata 11, layout 1, contract/generator 2 and archive 5; only repair exists. Historical predecessor upgrade support is superseded by current code; do not reintroduce it.

## Tasks & Acceptance

**Execution:**
- [x] `src/desktop/model.rs`, `src/core/names.rs` as needed -- share published bindings and actual four-task generators, exact predicates and raw/analytical semantics.
- [x] `src/desktop/catalog.rs`, `src/desktop/signal_ui.rs`, `src/desktop.rs` -- expose standard adjacent actions and readable details through existing edit protection; add focused rendered interaction tests.
- [x] `src/core/query.rs`, `tests/cli.rs`, focused readable consumer fixture -- actionable stale errors and actual adapter four-task parity, history/rerun and held-versus-fresh discovery acceptance.
- [x] `skills/hawk-scope/` helper and guidance, package scripts/tests -- bounded published discovery, ambiguity resolution and same four examples in both install layouts; retain executed-only evidence and report guarantees.
- [x] `docs/external-raw-development.md`, `docs/agent-skills.md`, packaged direct-client companion -- correct obsolete lifecycle claims and give executable pinned offline attachment/discovery instructions; test fresh native process with application closed.
- [x] Focused desktop/Rust/Python tests and evidence -- independently inspect name-to-identity and expected-row manifests, execute every matrix row, record exact commands/counts/source fingerprints.

**Acceptance Criteria:**
- Given four-task fixtures, when desktop actions and CLI discovery emit SQL, then snapshots and executed results prove readable exact bindings, explicit projections and oracle parity, with no UUID/robot_hex/f_id/_hs/catalog join/SELECT * in ordinary templates.
- Given a rendered catalog and edited editor, when selecting data, choosing raw/analytical samples and cancelling replacement, then SQL changes only after explicit accepted action, copied/editor SQL agrees and exact source plus result-state behavior is preserved.
- Given repository and both installed packages, when bounded helper workflows discover ambiguous labels and run the four tasks, then they consume identical published bindings, retain interpretation/context guidance and report only executed results.
- Given old supported ID SQL and new readable SQL, when exporting history and explicitly rerunning or reporting, then exact SQL/precision/context and old files remain unchanged and a new linked execution uses current inputs.
- Given held desktop/CLI snapshots and another writer, when names, mappings or imports change, then held results remain stable, fresh runs observe commits and stale errors offer refresh without widening.
- Given packaged instructions and pinned preinstalled extensions, when a fresh native process attaches read-only with Hawk Scope closed, then durable SQL discovery agrees with app discovery and both surfaces execute without application registration; transaction freshness and maintenance limitations are accurate.

## Implementation Notes

- Catalog loads `Snapshot::readable_names` alongside catalog rows/signals in the same snapshot. Raw fields consume their exact published example; shared discovery prepares exact raw/analytical sessions and exact-source analytical samples. Published examples now carry explicit `LIMIT 1000`.
- Catalog actions use existing replacement protection. Mapped fields show their mapped analytical binding; unmapped fields show their individual binding. Added adjacent raw/analytical/comparison/rename actions, readable relation/column/session/source details and standard Copy SQL. No naming allocation or semantic calculation is duplicated.
- Bind failures retain `invalid_sql` and include explicit rediscovery guidance. Nothing substitutes a stale field or broadens SQL.
- The bounded shared helper routes `names discover`. Both install layouts are exercised by actual helper subprocesses using identical published examples; ambiguity lists are retained. These are deterministic fixtures, not agent conversations.
- The packaged native companion loads only pinned local Windows binaries, refuses unsupported setup/versions, attaches read-only without migration, uses one transaction for durable SQL discovery/query, and imports no application code. Its limits/history responsibilities are explicitly separate. Updated lifecycle documentation removes obsolete pending-upgrade claims.
- Tiny literal fixtures independently check field-to-session/source binding and expected four-task rows. Native discovery is checked against every application identity/alias and raw field/source identity. Current-run history checks preserve exact supported ID and readable SQL and link explicit reruns. Existing report precision/no-overwrite tests remain acceptance evidence.


## Plan Change Log

## Review Triage Log

### 2026-11-17 — Quick review pass
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Comparison omitted the selected third session — confirmed the field action copied the default discovery example, whose sorted session list takes only the first two. Added a crate-private selected-field helper using the same extracted SQL formatter; the exact selected/other pair remains visible. Rendered three-session execution and unchanged two-session oracle both passed.
  - `[medium]` `[patch]` Native output emitted invalid JSON for nonfinite floats — confirmed `exact()` passed floats directly to permissive `json.dumps`, unlike core `float_json`. Added recursive core-compatible strings and strict serialization; the packaged fresh-process scalar/nested fixture passed with a strict parser.

No findings rejected or deferred. Patched entries: high 0, medium 2, low 0. Follow-up review recommended false: both identified risks have targeted executed regression evidence and the parent inspected the complete fixes; no specific unverified patch risk remains.

## Design Notes

Full route exceeds 100 lines and crosses desktop, packaged helpers, docs and integration fixtures. Reuse existing durable publication and snapshot machinery. Predecessor continuity: retain publisher-only semantics, all six origin fields, reader-retention guards, current version checks, explicit repair and staged archive reconstruction. No provider redesign or performance rerun is needed for consumer adoption.

## Verification

Implementation subagent is sole Cargo coordinator until return. No full regression or full crate suite. Use `--locked`, bounded test threads and isolated timing-sensitive tests. Record exact final selectors and actual nonzero counts with logs under `_bmad-output/verification/story-3.10/`; baseline plus tracked/untracked executable-input fingerprints and runtime identity are required. Reuse unchanged evidence after documentation-only edits.

- `cargo test --locked --lib readable_consumer -- --test-threads=1 --nocapture`: actual rendered actions/editor/copy and generated SQL oracle; record resolved selectors.
- `cargo test --locked --no-default-features --test cli readable_consumer -- --test-threads=1 --nocapture`: emitted examples, exact ledger/export and linked current rerun.
- Add focused integration selector(s) in `tests/readable_consumers.rs` or existing fixture for concurrent name/mapping/import and native packaged recipe parity; run only those targets/selectors.
- Run affected Python helper/package tests and bounded actual packaged-helper fixture through both install layouts. Run exact report precision/no-overwrite selectors if unchanged behavior supplies acceptance.
- `cargo fmt --all -- --check`; `git diff HEAD --check`.

Name new acceptance tests with the readable_consumer selector; record any additional exact selectors used in the evidence ledger. Windows development acceptance only; full regression and installed release acceptance remain deferred to epic completion.

### Implementation verification ledger (Windows development)

Full commands, nonzero counts and supporting logs are in `../../../../verification/story-3.10/commands.json` (workspace `_bmad-output/verification/story-3.10/`). Baseline is `34f9933d9ecd983629affebc98b7b138ccaa6c73`. `source-final.json` records every tracked/untracked executable and fixture input under src/tests/scripts/skills plus Cargo/build configuration, individual SHA-256 values, aggregate `bfb07b4be7ce9e27c0723fa80b2a56e4233abd78e7b2976b3de535748678bdf7`, Rust/Python/OS identity and exact native engine/extension hashes. The subsequent click-only catalog allocation change has its own `source-click-final.json` manifest. No executable/core/helper input changed for reused native, CLI, concurrency or Python evidence.

Environment: Windows x86_64 MSVC, OS 10.0.26200, rustc 1.96.0 (ac68faa20), Python 3.14.2, DuckDB 2.0.0 d54cbbe3df and the pinned Windows extensions recorded in the source manifests. All Cargo commands used `--locked`, ran sequentially and used one test thread. No live helper executable was rebuilt.

| Exact selector / command | Executed | Result / supporting log |
| --- | ---: | --- |
| `cargo test --locked --lib readable_consumer -- --test-threads=1 --nocapture` | 2 | Passed; `desktop-final.log` |
| `cargo test --locked --lib failed_and_cancelled_reruns_keep_previous_result_provenance -- --test-threads=1 --nocapture` | 1 | Passed; `previous-result.log` |
| `cargo test --locked --lib states_do_not_render_failure_as_empty_success -- --test-threads=1 --nocapture` | 1 | Passed; `result-states.log` |
| `cargo test --locked --no-default-features --test cli readable_consumer -- --test-threads=1 --nocapture` | 1 | Passed; `cli-final.log` |
| `cargo test --locked --no-default-features --test readable_consumers readable_consumer -- --test-threads=1 --nocapture` | 1 | Passed; `concurrent-first.log` |
| `python -m unittest tests.test_readable_consumers -v` | 1 | Passed; `python-installed.log`; actual subprocesses through both install layouts, eight four-task executions, duplicate-label candidate verification |
| `python -m unittest tests.test_agent_skills tests.test_reports.Reports.test_exact_embedding_positions_and_offline_assets tests.test_reports.Reports.test_collision_concurrency_and_old_hash tests.test_agent_journeys -v` | 25 | Passed; `python-unit-final.log` |

The installed-helper evidence is reused after a documentation-only LIMIT clarification; no helper/fixture/core/runtime behavior changed. Earlier desktop attempts exposed test-harness mistakes (an overbroad forbidden-token match and the modal's initial layout frame); the preserved logs are not passing evidence. The final selectors above contain executed passing tests.

Full regression/full crate suites are deliberately not run, per the user's epic-end deferral. Installed human and actual both-model acceptance remains Story 3.12. The native companion pins Windows development runtime; Linux/macOS release acceptance is pending. No physical network-disconnection experiment is claimed: native automatic installation/loading is disabled and pinned preinstalled extension paths are used.

Final click-only check: `cargo test --locked --lib readable_consumer_rendered_drafts_copy_and_oracle -- --test-threads=1 --nocapture` passed 1 executed test (`desktop-click-final.log`, 48.67s). Its complete source-input fingerprint is `1139e87251b49997d7cddc6ca147a0f2d84f86d13569d9d02246da8b86675569` in `source-click-final.json`. The held-query test, CLI/native tests and Python fixtures are reused because their relevant behavior/inputs were unchanged by this allocation-only UI adjustment.

`cargo fmt --all -- --check` and `git diff HEAD --check` both exited 0; logs are `fmt-check.log` and `diff-check.log` (the latter contains Git's line-ending conversion notices only). Implementation verification is complete; independent workflow review and its subsequent affected-check gate remain with the parent coordinator.


### Review fixes and focused verification

Both requested defects are fixed. The desktop comparison now retains the selected field's session and chooses the lexicographically first other mapped session, sorting that exact pair in SQL. A crate-private discovery helper and the existing default examples share one private aggregate SQL formatter and central identifier/literal quoting. No public API or SQL rewriting was added; original two-session example assertions remain unchanged.

Native `exact()` now recursively maps nonfinite floats to the same strings as core `float_json`: `NaN`, `Infinity`, `-Infinity`. Both success/error serialization use `allow_nan=False`. The new fixture checks scalar and nested list/tuple/dict values, finite values, nulls, booleans and an exact large integer; it also executes the actual newly packaged native script in a fresh process and parses output with rejection of bare non-JSON constants.

Tested state: baseline `34f9933d9ecd983629affebc98b7b138ccaa6c73` plus all tracked/untracked executable/fixture inputs in `source-review-fixes.json`, aggregate SHA-256 `9a24a9c5bfbb3b181ae4c9136fcef336a9f5c8a51cbd4262d3c21600a0dec540`. The manifest retains the Windows/Rust/Python/native-runtime identities above and records the existing debug CLI binary used only to initialize the native fixture's empty library. Every recorded input fingerprint was checked again after the runs and remained unchanged.

| Exact command | Executed | Result and supporting output |
| --- | ---: | --- |
| `cargo test --locked --lib readable_consumer_rendered_comparison_keeps_third_selected_session -- --test-threads=1 --nocapture` | 1 | Passed, `review-comparison.log` (43.19s) |
| `cargo test --locked --lib readable_consumer_rendered_drafts_copy_and_oracle -- --test-threads=1 --nocapture` | 1 | Passed, `review-two-session.log` (45.22s) |
| `cargo test --locked --lib session_fields_keep_exact_source_bindings_and_sql_is_explicit -- --test-threads=1 --nocapture` | 1 | Passed, `review-exact-source.log` |
| `python -m unittest tests.test_readable_consumers.ReadableConsumers.test_readable_consumer_native_nonfinite_scalar_nested_and_packaged_execution -v` | 1 | Passed, `review-native-nonfinite.log` (5.132s) |

`cargo fmt --all -- --check` returned exit 0 with no output after these fixes. One Cargo coordinator ran all invocations sequentially. No broader suite was run: unchanged history, held-snapshot, report, install-layout and finite native-result evidence is reused; native finite conversion branches are unchanged and the new fixture also confirms finite nested values. The unchanged two-session assertions exercise the shared comparison formatter's default discovery caller. Parent owns final staged-log EOF cleanup and final fmt/diff gate. Full regression and installed human/actual model acceptance remain deferred as previously recorded.

## Final Verification Audit

Parent inspected the entire staged diff, all review patches and supporting output. Final executable-input manifest `source-review-fixes.json` matches all current input hashes, aggregate `9a24a9c5bfbb3b181ae4c9136fcef336a9f5c8a51cbd4262d3c21600a0dec540`. Only plan and evidence formatting changed afterward. Log trailing blank EOF lines were removed after staging exposed diff-check warnings; test output and results are unchanged. Final `cargo fmt --all -- --check` and `git diff HEAD --check` exited 0, recorded in `fmt-check.log` and `final-diff-check.log`.

Matrix audit: four tasks are covered by desktop and CLI literal expected-row fixtures; desktop draft behavior by rendered selection/replacement/copy and previous-result checks; history/reports by literal export/linked current rerun and precise no-overwrite Python checks; concurrent discovery by held desktop and independent CLI writer fixtures; packaged/native consumers by both installed helper layouts, native discovery parity and strict nonfinite output. Review added the three-session rendered comparison case. The previously modified exact-source test also executed successfully. No required story-specific check remains pending.

Reused 32 original distinct passing results, superseding the affected desktop draft test with its passing review rerun. Added three distinct passing checks: selected third session, native nonfinite output, and the previously omitted modified exact-source test. Total: **35 distinct tests passed (8 Rust, 27 Python)**. No full regression ran. Shared comparison formatter extraction is exercised by unchanged two-session discovery assertions and the new third-session UI caller; finite serialization branches remain unchanged and finite nested values are also checked by the new native fixture. Other history, concurrency, report and install-layout paths remain unchanged, so their evidence remains applicable.

## Auto Run Result

Status: built. Desktop, CLI and packaged consumers now use published readable SQL bindings. Explicit desktop actions prepare editable raw/analytical/session-comparison/rename SQL, protect edits and retain exact source selection. Both agent install layouts include bounded discovery and an executable pinned native read-only recipe. History SQL, explicit linked reruns, reports and snapshot consistency retain their existing guarantees.

Files changed:
- `src/core/names.rs`, `src/core/query.rs`: shared readable draft generation, explicit limits and refresh guidance for stale bindings.
- `src/desktop/{model,catalog,signal_ui,query_ui}.rs`: snapshot discovery, adjacent explicit actions, selection-preserving comparisons and Copy SQL.
- `skills/hawk-scope/`, `scripts/verify_agent_skills.py`, `docs/agent-skills.md`, `docs/external-raw-development.md`: shared agent guidance/helper routing, packaged native client, exact encoding and current lifecycle documentation.
- `src/desktop/tests.rs`, `tests/cli.rs`, `tests/common/readable_consumer_fixture.rs`, `tests/readable_consumers.rs`, `tests/test_agent_skills.py`, `tests/test_readable_consumers.py`: focused rendered, adapter, history, concurrent writer, package and native acceptance.
- This plan and story-3.10 verification artifacts: exact commands, output, source/runtime fingerprints and review decisions.

Quick review: two medium findings patched, none deferred or rejected. Follow-up review recommended false; targeted regressions close both findings and no specific unverified patch risk remains. Final verification: 35 distinct focused tests and formatting/diff checks passed. No user library was accessed. Commit locally; do not push.

Residual limits: Windows development runtime only; actual human/both-model installed acceptance remains 3.12, Linux/macOS release verification remains pending, and full regression is deferred to epic completion as requested. Native clients own limits/cancellation/history; retained historical files can grow without a bound. Physical network-isolation testing is not claimed.
