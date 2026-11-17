---
title: 'Publish readable analytical signal views'
type: feature
ticket: 9
created: '2026-11-16'
status: built
baseline_revision: '9f4f6bbb543eb812f4f50bb10bec7eee83b86609'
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

**Problem:** Persistent raw names exist, but analytical SQL still requires opaque relations and field identifiers. Analysts need readable mapped signals without changing interpretation.

**Approach:** Add native snapshot-local `signals.<robot>` projections over existing analytical relations and additive authoritative discovery. Prove semantic parity and measure bounded registration strategies. This build invocation authorizes implementation; planning-only restrictions describe the earlier refinement action.

## Boundaries & Constraints

**Always:** Preserve robot isolation, exact values/types/nulls/multiplicity, six per-value origins, reset and ambiguity rules, source ordering, predecessor carry, immutable keys, direct retained aliases, snapshot consistency, read-only validation, limits and cancellation. Preserve all legacy schemas and raw discovery fields. Use existing locks and transactions. Maintain one Cargo coordinator.

**Never:** Rewrite user SQL, infer mapping equivalence or alignment, resample, copy telemetry, silently migrate storage, create per-session/global wide views, change legacy mappings, or implement desktop/agent adoption and installed acceptance belonging to later stories. No push.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Mapping and aliases | Old/new paths explicitly mapped, sparse values, distinct unmapped same-path fields | Readable and legacy values, types, nulls, multiplicity and origins agree; aliases share one mapped identity | Unknown evidence requires explicit equivalence; known incompatible type/unit/meaning rejected even with assertion |
| Names and scope | Metadata collision, nested reserved prefixes, quotes, same-named robot fields | Stable discoverable public alternatives; robot views stay separate; legacy columns unchanged | Stale edits fail; no silent retargeting or coercion |
| Time boundaries | Equal-time updates, reset, unknown alignment, ambiguous origins, unsupported signals | Same analytical events and source order; filtered rows retain predecessors; unknown stays null | Existing errors and decoder behavior retained |
| Lifecycle | Held eager/lazy snapshots plus mapping/name/alignment commits; cancellation | Held schemas/results unchanged; later runs see commits; cancelled readers release | Existing control/limit/read-only errors retained |
| Registration | One/several sessions, wide schema, many robots | Measured native strategy with bounded requested dependencies; legacy lazy path remains | Unsupported measurement reported with justified alternative, never invented |

</intent-contract>

## Code Map

- `src/core/query.rs`: Snapshot caches and RawRelations visitor around lines 178–290; prepare_raw_views around 353–458 resolves native dependencies. Extend for signals with separate cache and memory.signals search path. Reuse snapshot-local names and direct alias registration. Keep prepare_analytical_view (460–558) and carry semantics unchanged; project readable metadata with one-to-one joins after interpretation.
- `src/core/names.rs`: readable discovery around 425–710; reuse registry, session_title_sql, literal and identifier quoting. Add analytical relations, fields/mappings/aliases/types/origins and executable examples without altering raw outputs. Share deterministic public-name helper with view registration.
- `src/core/mappings.rs`: existing validation and snapshot bindings own equivalence, aliases, six origin suffixes and reservations. Preserve legacy names and incompatibility behavior; do not build a new mapper.
- `tests/common/interpretation_fixture.rs`, `tests/common/query_consistency_fixture.rs`: normal tiny imports, exact reset/order oracle and held snapshot/alignment helpers. Reuse existing mapping/alignment/readable tests, not large private data.
- `tests/readable_signals.rs` and `tests/fixtures/readable-signals-expected.json`: new independent literal name/row manifest and public core/discovery acceptance. `tests/cli.rs`: execute actual emitted discovery examples.

## Tasks & Acceptance

**Execution:**
- [x] `tests/fixtures/readable-signals-expected.json`, `tests/readable_signals.rs` — establish literal expected identities/rows before views; cover every matrix row through public queries/discovery.
- [x] `src/core/names.rs` — share injective public analytical name transformation and additive discovery including precise mapped/unmapped bindings, types, aliases, origins, limitations and executable analytical examples.
- [x] `src/core/query.rs` — register native signals aliases and dependencies from the starting snapshot; add memory.signals schema/search path; reuse analytical semantics and one-to-one metadata joins.
- [x] `tests/readable_signals.rs`, `tests/cli.rs` — implement full matrix parity, conflict/isolation, lifecycle and emitted SQL checks, including unsupported decoder/Hoot, exact values and legacy SELECT * stability.
- [x] `src/core/query.rs` test module — measure preparation, planning, execution, EXPLAIN ANALYZE, scans and memory for bounded one-session/multiple-session/wide/many-robot fixtures. Compare legacy/readable and verify unrelated robot caches stay empty. Record evidence and select strategy.

**Acceptance Criteria:**
- Given explicit old/new field mappings and aliases, when equivalent readable and legacy queries execute, then exact typed rows, origins, nulls and event counts agree, while unmapped fields remain distinct.
- Given metadata-name and robot/type/unit/meaning conflicts, when discovery and mapping operations execute, then qualified names are discoverable, legacy columns remain unchanged, incompatible mapping fails and only explicit compatible cross-robot projections combine results.
- Given reset/equal-time/unknown/ambiguous/unsupported fixtures, when raw and analytical queries apply identical session/time selection, then expected rows preserve ordering, predecessor carry and continuity boundaries without invented values or extra rows.
- Given four bounded fixture shapes, when equivalent legacy/readable preparation and execution are measured separately, then retained plans, scans, memory and timings justify a bounded native strategy and demonstrate unchanged legacy lazy access.
- Given a held snapshot and concurrent mapping/name/alignment commits, when held and later queries execute or readers cancel, then starting schemas/results stay fixed, later queries observe changes, and readers release under existing limits/errors.

## Implementation Notes

- Native snapshot-local `memory.signals` registration resolves requested robot aliases through the starting registry and prepares only that robot's existing analytical dependency. Retained robot aliases are direct views over the same projection; no raw views are needed by signals.
- The shared `analytical_bindings` helper publishes injective mapped/field names, exact alias origins, original field IDs (joining existing raw discovery), logical/declared types, relation aliases, metadata types and executable session/comparison/rename examples. Raw discovery fields and legacy interpretation SQL are unchanged.
- New mappings continue rejecting metadata names under existing reservation rules. The internal fixture represents a valid pre-existing `session_key` mapping to exercise its published `signal:session_key` alternative; public fixtures exercise nested prefixes and quotes.
- Public tests reuse normal imports and the existing alignment/publication fixture. The independent literal manifest was created before production views. Measurement fixtures also use normal imports; private mutations only model a legacy metadata-name mapping and a source with an unsupported decoder and no continuity evidence.
- Exploratory measurement runs caught fixture construction errors (missing continuity records, invalid synthetic signal identity, identical-file deduplication, and invalid reference metadata after an unsupported-decoder mutation). Fixtures were corrected without weakening production validation or acceptance assertions. Those runs are not passing verification evidence.

## Plan Change Log

- The exploratory 24-field legacy query exceeded its own fresh 30-second execution deadline (129.74s total harness run); retained in `../../../evidence/readable-signals/wide-24-timeout.log.gz`. This is a pre-existing interpreter scalability limitation, before readable comparison. The plan specifies a bounded wide shape, not 24 fields: the comparative wide fixture is 12 fields with the same 30-second per-operation bounds, exact parity/count assertions and full profiling. The 24-field probe is explicitly not accepted. Interpreter changes and latency claims remain out of scope.

## Review Triage Log

### 2026-11-16 — Quick review pass
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` `src/core/names.rs:513–567` generated examples choose the first robot sessions instead of sessions containing the binding's fields. Confirmed the shared `sessions` query ignores `field_ids`; the two-session fixture cannot expose unrelated earlier sessions. Fixed by loading field/source/recording session associations once and deriving sorted, deduplicated keys per binding. The regression adds two earlier unrelated sessions and executes mapped/unmapped examples. Parent inspected the patch and verified the five focused plus two CLI passing cases below. No new public surface or interpretation behavior changed.

## Design Notes

Full route: over 100 lines across core, fixtures and evidence; high-risk ticket floor. Read-only investigation inspected current code, not stale research assumptions. Initial master tree was clean and metadata refresh passed; existing master authorization carries from predecessor 3.8. That built plan's naming, reservation, quoting, snapshot and lazy dependency contracts remain binding. Its test runs are historical evidence, not validation of changed query/discovery behavior.

Avoid a new registry schema: use a total injective analytical projection. Mapped names equal to public metadata or starting case-insensitively with `signal:`/`field:` gain `signal:`; field aliases starting either prefix gain `field:`; other names stay unchanged. Escaped categories occupy disjoint namespaces; existing registry protects ordinary names. Transform base names before appending existing origin suffixes, validate the full resulting namespace in tests, and publish exact alternatives. Prefix nesting is intentional and stable under future allocation. Raw observations and legacy analytical names do not change. If code investigation disproves this invariant, report a concrete plan problem before implementing a conflicting allocation.

Choose the registration strategy only after comparative measurements. Candidate is lazy per-requested-robot native view registration (like observations); do not assert a speedup. An internal test can access private connection/preparation without adding a production profiling API. Record fixture dimensions, runtime/build/source identity and unavailable metrics honestly; use documented memory/scan alternatives where needed.

## Verification

All Cargo commands sequential, serial test execution for cancellation safety; imports/queries use bounded existing controls. Capture exact commands, source baseline plus tracked/untracked input hashes, nonzero test counts and supporting logs. Review independent name/row manifests separately from parity comparisons. No acceptance timeout/assertion weakening.

Focused during implementation:
- `cargo test --locked --no-default-features --test readable_signals -- --test-threads=1`
- `cargo test --locked --no-default-features --test cli cli_readable -- --test-threads=1`
- Run the concrete internal measurement test with an exact fully qualified name and `--exact --test-threads=1 --nocapture`, recording its name here and confirming one test executed.

Required broader checks after review fixes settle (query/discovery changes affect these callers):
- `cargo test --locked --no-default-features --test readable_sql --test interpretation --test mappings --test alignment --test concurrency -- --test-threads=1`
- `cargo test --locked --no-default-features --lib -- --test-threads=1`
- `cargo test --locked --features desktop --lib -- --test-threads=1`
- `cargo fmt --all -- --check`
- `git diff --check`

Reuse only unchanged, supported execution evidence; rerun affected behavior/callers after fixes. Installed human/agent acceptance and other operating systems remain later delivery gates.

### Implementation verification evidence (2026-11-16)

- Baseline: `9f4f6bbb543eb812f4f50bb10bec7eee83b86609`. Final implementation-input SHA-256: `e2b76dea52a84b14af499e0f44fc46595eb8b5644c543e4f6f921c487f50105b`; 71 tracked/untracked source, fixture, Cargo and build-configuration inputs are individually hashed in [source-inputs.json](../../../evidence/readable-signals/source-inputs.json). Evidence/plan documents are excluded from implementation inputs.
- Windows 11 10.0.26200, `x86_64-pc-windows-msvc`, Rust/Cargo 1.96.0, unoptimized test profile, `--no-default-features`, serial tests, default shared `target`. DuckDB runtime v2.0.0; packaged runtime fingerprint `f5740104e10dc00a408e228ef7c2d7624c6a65c27f2940ec6e56e48b77a4c674`. [Environment](../../../evidence/readable-signals/environment.json) and [runtime inputs](../../../evidence/readable-signals/runtime-inputs.json) include exact extension hashes. Query connections use 4 DuckDB threads and the existing 2 GiB memory limit; operation deadlines remain 30 seconds.
- `cargo test --locked --no-default-features --test readable_signals -- --test-threads=1`: 5 executed, **4 passed / 1 failed**, 200.45s, on fingerprint `ad3ce540fdd8b580e9fd4922b3b80cf5c2b2171562916d56ba6a278a02bc9ab4`. The failure was an extra expectation that a canceled DuckDB transaction could be reused; required cancellation and snapshot assertions had passed. The four unchanged successful cases are reused, not represented as a successful combined run. [Output](../../../evidence/readable-signals/integration-initial.log), [source fingerprints](../../../evidence/readable-signals/integration-initial-source-inputs.json), [exact initial test source](../../../evidence/readable-signals/integration-initial-test-source.txt).
- `cargo test --locked --no-default-features --test readable_signals readable_signals_manifest_mapping_origins_and_snapshot -- --exact --test-threads=1`: **1 executed / 1 passed**, 4 filtered, 40.21s, final implementation fingerprint. It retains cancellation checks, drops the aborted snapshots and proves a subsequent write and fresh readable query succeed. This matches existing transaction lifecycle; no production behavior, deadlines or required acceptance assertion changed. [Output](../../../evidence/readable-signals/integration-cancellation-rerun.log), [only test-source adjustment](../../../evidence/readable-signals/cancellation-test-adjustment.diff). The previous source was reconstructed and its byte hash verified before preserving the diff; the other four test bodies and all production code are unchanged.
- `cargo test --locked --no-default-features --lib core::query::tests::readable_signal_registration_measurements -- --exact --test-threads=1 --nocapture`: **1 executed / 1 passed**, 58 filtered, 133.37s, final implementation fingerprint. All four shapes compare exact rows and assert only the requested analytical/readable caches are populated; legacy queries leave all readable/raw caches empty. The test also checks the old metadata-name mapping and unsupported decoder exclusion. [Complete output and EXPLAIN ANALYZE plans](../../../evidence/readable-signals/measurement.log.gz), [parsed measurements](../../../evidence/readable-signals/measurement-summary.json).

- `cargo test --locked --no-default-features --test cli cli_readable -- --test-threads=1`: **2 executed / 2 passed**, 24 filtered, 77.71s, final implementation fingerprint. The CLI executes emitted raw and analytical session/comparison/rename SQL and retains name aliases. [Output](../../../evidence/readable-signals/cli.log).
- `cargo fmt --all -- --check`: exit 0. [Output](../../../evidence/readable-signals/fmt.log). `git diff --check`: exit 0. [Output](../../../evidence/readable-signals/diff-check.log). All 71 final source-input hashes were rechecked after these commands and remained unchanged.

### Registration decision and measured limits

Use lazy per-requested-robot native registration. The retained profiles show a single telemetry scan for each query, identical telemetry read bytes, and no unrelated robot registrations, including seven other populated robots. Metadata projections add measurable cost; there is **no speedup claim**. No per-session view fleet, copied telemetry, SQL rewriting or interpreter change was introduced.

Each shape is a single bounded normal-import fixture measurement, not a throughput benchmark. One: 1 session / 2 fields / 2 observations. Several: 3 sessions / 6 distinct fields / 6 observations. Wide: 1 session / 12 fields / 12 observations. Many robots: 8 populated robots, 2 fields and 2 observations each; the query requests one robot. Each requested robot also has one legacy mapped identity. Timings below are milliseconds. Planning is measured independently by native prepare; public execution includes the public service's own binding/planning and result collection, so these columns must **not** be summed as disjoint engine phases. View preparation is excluded from public execution because registrations are already cached. Full engine phase timings remain in each retained profile.

| Shape | Surface | View preparation | Native planning | Public execute (including planning) | Peak engine buffer bytes | Read bytes | Telemetry scans / emitted rows |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| One | Legacy | 313.861 | 64.450 | 295.222 | 15,568,743 | 2,191 | 1 / 2 |
| One | Readable | 862.337 | 113.714 | 533.910 | 18,934,911 | 2,191 | 1 / 2 |
| Several | Legacy | 380.673 | 356.017 | 1,045.846 | 33,723,079 | 6,573 | 1 / 6 |
| Several | Readable | 1,146.250 | 667.448 | 1,812.652 | 37,370,127 | 6,573 | 1 / 6 |
| Wide (12) | Legacy | 498.409 | 2,159.459 | 4,811.331 | 51,819,401 | 2,761 | 1 / 12 |
| Wide (12) | Readable | 1,386.140 | 3,905.229 | 8,466.019 | 58,091,777 | 2,761 | 1 / 12 |
| Many robots | Legacy | 321.484 | 63.817 | 366.634 | 18,118,453 | 2,191 | 1 / 2 |
| Many robots | Readable | 869.669 | 114.842 | 606.088 | 32,779,917 | 2,191 | 1 / 2 |

Engine `rows_scanned` counters report zero for these DuckLake scans, so zero is **not** treated as actual scan volume. The supported alternatives above are profiler I/O read bytes, telemetry TABLE_SCAN count and emitted cardinality, all retained in JSON. Peak memory is the engine's `peak_buffer_memory`, not process RSS; retained `duckdb_memory()` before/after values are also saved. No spill is reported. The failed 24-field legacy probe and its [source inputs](../../../evidence/readable-signals/wide-24-source-inputs.json) remain a scalability limitation; no 24-field acceptance is claimed.

Required broader checks remain pending for the post-review verification gate: the five integration caller suites, no-default-feature lib suite and desktop lib suite listed above. Formatting and diff checks passed; rerun them if review edits change inputs. Installed human/agent and non-Windows acceptance remain later gates.

### Review fix: bind analytical examples to relevant sessions

- Corrected the review finding in `analytical_bindings`: session, comparison and rename examples now derive their sorted, deduplicated keys from the sessions containing that binding's `field_ids`, rather than the robot's entire session list. The field/session association is loaded once from the same snapshot. Native projections, metadata names and interpretation SQL are unchanged.
- Extended the existing rename regression with two unrelated sessions whose keys sort before the two mapped sessions. It checks that all three mapped examples exclude those keys and return the expected old/new values, and executes all three examples for every unmapped field against its own session.
- Original plan baseline remains `9f4f6bbb543eb812f4f50bb10bec7eee83b86609`; tested HEAD is the concurrent documentation-only commit `abc5d6946f15aaf67487efb240bdb3b37870e29f`. Review-fix input fingerprint: `2c287d1097ce0871c38aad8e897cba2cb105ad3cf2e8baacf86264430ceb3b04`, covering 71 tracked/untracked implementation inputs. [Input hashes](../../../evidence/readable-signals/review-session-source-inputs.json), [environment](../../../evidence/readable-signals/review-session-environment.json). Runtime, target, feature configuration and serial execution remain as documented above.
- The focused readable-signals suite and CLI discovery callers are rerun because they exercise the changed shared discovery/preparation helper. Earlier timing measurements remain historical evidence; refresh them through the required final library gate because preparation code changed. The original 24-field timeout remains an explicitly recorded limitation.

- `cargo test --locked --no-default-features --test readable_signals -- --test-threads=1`: **5 executed / 5 passed**, 0 filtered, 259.58s on review-fix fingerprint `2c287d10…`. [Supporting output](../../../evidence/readable-signals/review-session-examples.log). This replaces the earlier split integration evidence for the changed helper and includes the new session-binding regression.

- `cargo test --locked --no-default-features --test cli cli_readable -- --test-threads=1`: **2 executed / 2 passed**, 24 filtered, 82.88s on the same review-fix fingerprint. [Supporting output](../../../evidence/readable-signals/review-session-cli.log).
- `cargo fmt --all -- --check` and `git diff --check`: exit 0. [Formatting output](../../../evidence/readable-signals/review-session-fmt.log), [diff output](../../../evidence/readable-signals/review-session-diff-check.log). All 71 source hashes and the packaged-runtime hashes were verified unchanged during this review-fix verification.
- Pending final gate: required broader `readable_sql`/`interpretation`/`mappings`/`alignment`/`concurrency` suites and both no-default-feature/desktop library suites. The library suites refresh the internal registration measurements after the shared helper change. Earlier checks on unrelated unchanged behavior remain reusable under their recorded source states; no unaffected broad suite was repeated in this fix turn.

### Final verification gate

Parent is the sole Cargo coordinator after implementation/review returned. Source/runtime remain the review-fix state: original baseline `9f4f6bbb543eb812f4f50bb10bec7eee83b86609`, tested HEAD `abc5d6946f15aaf67487efb240bdb3b37870e29f`, fingerprint `2c287d1097ce0871c38aad8e897cba2cb105ad3cf2e8baacf86264430ceb3b04`. Parent independently verified all 71 input hashes before these runs. The concurrent HEAD commit changes planning documents only and is preserved separately. Broader checks are required because shared query registration/discovery changed; focused review-fix 5/5 and CLI 2/2 results are reused without redundant execution.

| Exact command | Executed/result | Supporting output |
| --- | --- | --- |
| `cargo test --locked --no-default-features --test readable_sql --test interpretation --test mappings --test alignment --test concurrency -- --test-threads=1` | 24 passed: alignment 4 (138.90s), concurrency 6 (145.48s), interpretation 4 (113.83s), mappings 3 (105.34s), readable_sql 7 (229.24s); no filtered/ignored tests | [Caller suites](../../../evidence/readable-signals/final-callers.log) |
| `cargo test --locked --no-default-features --lib -- --test-threads=1 --nocapture` | 59 passed, no filtered/ignored tests; 926.96s. Includes the refreshed four-shape measurement test. | [Headless suite and full profiles](../../../evidence/readable-signals/final-headless-lib.log.gz) |

The refreshed [measurement summary](../../../evidence/readable-signals/final-measurement-summary.json) preserves all eight profiles' timings, memory, I/O and scan-node details. Same fixtures and 30-second operation deadlines; exact parity and requested-only registration assertions passed. Readable versus legacy preparation (ms): one 902.911/314.954; several 1108.314/389.681; wide 1449.545/510.079; many robots 917.480/325.142. Public execution including planning (ms): one 541.184/292.705; several 1865.361/1064.573; wide 8785.608/5033.745; many robots 634.638/365.580. Peak engine buffer bytes, readable/legacy: 19,215,487/16,459,623; 38,177,039/33,494,007; 53,381,265/52,343,689; 34,348,685/19,732,277. Telemetry read bytes match within each pair (2,191; 6,575; 2,758; 2,189). Earlier measurements are historical; these refreshed measurements support the same lazy per-robot strategy and overhead limitation. Small byte differences across independent fixture builds are not performance claims.

Matrix audit: mapping/alias/exact-origin rows are covered by readable_signals manifest and rename tests plus mappings compatibility/evidence tests; name/scope rows by readable_signals prefix/isolation tests, internal old-metadata-name fixture and readable_sql collision/retirement tests; time rows by manifest, competing-origin, Hoot/unsupported tests plus interpretation/alignment suites; lifecycle by held eager/lazy name/mapping/alignment tests, cancellation release and concurrency suites; registration by the four-shape internal measurement test. Every named covering test has executed passing evidence. Independent literal names/rows were inspected with the diff; legacy parity is supplemental, not the sole oracle.

### User-directed verification scope change

During the final desktop suite, the user instructed: "lets do less testing so we can get the rest of these done, only do tests necessary for this story, we will deal with regressions later". This overrides the earlier broad-regression gate. Stopped the running desktop test process; no additional broad suites or reruns are required for this story. Preserve this testing preference for subsequent work.

`cargo test --locked --features desktop --lib -- --test-threads=1` completed 92 named passing tests before deliberate termination during `desktop::tests::rendered_accepted_alignment_methods_and_warnings`. The process exited `0xffffffff` because it was stopped; this is a partial run, not a full suite pass. [Output](../../../evidence/readable-signals/final-desktop-lib.log). The 29 remaining/in-progress cases have no passing evidence from this invocation and are deferred by the user's instruction. The required story-specific five integration cases, two CLI cases and four-shape measurement test already passed on final source. Previously completed broad evidence is retained, not rerun.

Large profile logs are stored losslessly as gzip files. Each was decompressed and compared byte-for-byte before removing its uncompressed duplicate; [compressed evidence hashes](../../../evidence/readable-signals/compressed-evidence.json) record both original and compressed SHA-256 values. Compact measurement JSON remains directly readable. This changes evidence packaging only.

## Auto Run Result

Status: built. Added native snapshot-local `signals.<robot>` projections with readable metadata and direct mapped/unmapped names, preserved exact analytical semantics and legacy schemas, additive discovery and executable examples. Lazy per-requested-robot registration is supported by measured parity, scan and memory evidence.

Files changed:
- `src/core/names.rs`: shared injective analytical names, types/aliases/origins and session-correct executable discovery examples.
- `src/core/query.rs`: native signals dependency registration and bounded comparative measurement fixture; existing carry interpreter unchanged.
- `tests/readable_signals.rs`, `tests/fixtures/readable-signals-expected.json`: independent exact-row/name oracle and mapping, boundary, isolation, lifecycle and discovery regressions.
- `tests/cli.rs`: executes emitted analytical examples through the CLI.
- This plan and `evidence/readable-signals/`: design, review triage, exact source/runtime hashes, logs and comparative profiles.

Review: Quick; one medium finding patched (examples selecting unrelated sessions). High 0, medium 1, low 0; none rejected or deferred from review. Parent inspected the correction and its executed regression. Follow-up review recommended: false; no specific unverified review risk remains.

Final-source evidence: 5 focused integration tests and 2 CLI tests passed; measurement test passed as part of all 59 headless library tests; all 24 broader integration tests passed. Desktop suite deliberately stopped per user after 92 passes and is not claimed complete. Formatting evidence remains applicable because implementation inputs are unchanged. Final source hash and staged-diff checks confirm the committed source matches tested inputs.

Residual limits: readable wrappers add measured preparation/planning/execution overhead; the pre-existing 24-field legacy query exceeded its 30-second execution bound, while the 12-field comparison passed unchanged bounds. No speedup, installed human/agent acceptance or non-Windows verification is claimed. Remaining broad desktop regression coverage is deferred at the user's explicit direction. Concurrent documentation-only commit `abc5d6946f15aaf67487efb240bdb3b37870e29f` is preserved separately. Commit locally; do not push.
