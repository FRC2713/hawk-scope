---
title: 'Remove pre-release backward compatibility'
type: 'refactor'
ticket: ''
created: '2026-11-17'
status: 'built'
baseline_revision: '474a95765aa49edb96c53380033903bf89042689'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Hawk Scope has never shipped and has no active libraries, projects, or customers, but carries SQL compatibility wrappers, metadata migrations, old archive readers, and fallback behavior for earlier development formats. These add unnecessary branches and maintenance obligations.

**Approach:** Support only the current application format and durable SQL implementation. Remove backward compatibility machinery and update every maintained caller, test, example, and operational document to use the current contract.

## Boundaries & Constraints

**Always:** Preserve current query values, ordered columns, provenance, alignment/carry semantics, snapshot isolation, cancellation, ownership validation, safe repair, current backup/restore, and lifecycle protections. The baseline remains metadata 11, archive 5, payload 1, SQL contract 2, generator 2; do not gratuitously renumber it. Reject unsupported formats explicitly without mutation. Preserve supported input log formats and their decoding.

**Never:** Implement migration, rewrite historical SQL, or retain adapters for unshipped clients. Do not delete active durable raw/analytical computation just because existing text calls it legacy. Do not rewrite historical evidence, unrelated BMAD tooling, vendored dependencies, or the archived GPUI experiment merely to eliminate word matches. No user libraries need conversion.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Current library | Fresh metadata 11 library | Import, discovery, query, history and knowledge work directly | Existing operation errors retained |
| Historical SQL | Explicit memory.raw/analytical/observations/signals relation | No wrapper is synthesized | Normal missing-relation query error |
| Old library | Earlier metadata version | Refused before reads or writes proceed | Unsupported schema; no migration |
| Current archive | Archive 5 with current metadata/public versions | Restore validates and publishes a new destination | Invalid inputs leave no published destination |
| Old archive | Archive 4 or earlier metadata in archive 5 | Refused | Incompatible backup; no conversion |
| Damaged publication | Current metadata and supported ownership records | Explicit repair reconstructs durable definitions atomically | Unknown ownership/version remains refused |

</frozen-after-approval>

## Code Map

- `src/core/query.rs`: RawRelations visitor, four view caches, prepare_* methods, and memory schemas implement compatibility; retain read-only AST validation and durable snapshot validation.
- `src/core/names.rs`: public legacy discovery fields and older naming preparation; analytical legacy_column remains a publisher dependency and needs an internal source-column name.
- `src/core/publication.rs`: raw/analytical are current computation dependencies of observations/signals; remove old-version branches, retain publisher generation and validation.
- `src/core/storage.rs`, `knowledge.rs`, `history.rs`: schema acceptance, optional-table fallbacks, and first-write migrations.
- `src/core/recovery.rs`, `backup.rs`: migration and archive branching are interleaved with current repair/restore safety.
- `src/cli.rs`, `src/desktop/{model,signal_ui,catalog}.rs`, `src/core/mappings.rs`: maintained callers still generate memory-qualified SQL or expose old-format actions/errors.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/query.rs` — delete compatibility registration, caches and visitor; retain direct durable query execution and SQL validation.
- [x] `src/core/names.rs`, `publication.rs`, `mappings.rs`, `storage.rs` — remove compatibility discovery fields, rename active publisher column bindings, and advertise durable relation names.
- [x] `src/core/storage.rs`, `knowledge.rs`, `history.rs`, `names.rs`, `publication.rs`, `import/regenerate.rs` — require the current schema; remove auto-migrations, prepare_names API/CLI plumbing, and absent-old-table fallbacks. Fresh initialization must create all required tables.
- [x] `src/core/recovery.rs`, `backup.rs`, `src/cli.rs` — remove upgrade API/command and old archive/schema support; simplify current repair and restore while preserving ownership, transaction, hash, runtime and destination checks.
- [x] `src/desktop/model.rs`, `signal_ui.rs`, `catalog.rs` — switch generated SQL and simplify obsolete compatibility error handling. Keep useful unsupported-format errors.
- [x] `src/**` unit tests and `tests/{readable_sql,readable_signals,external_raw,external_analytical,external_recovery,backup,cli,catalog}.rs` — replace old-format-success tests with focused rejection coverage; preserve substantive current-format assertions and external-reader parity. Update shared fixtures and other affected integration callers.
- [x] `examples/`, `scripts/`, `docs/catalog-handoff.md`, `docs/external-raw-development.md` — update maintained SQL, recovery instructions, and supported-format documentation; remove obsolete recovery-only helpers if no current use remains.
- [x] Audit maintained application sources for residual compatibility behavior; record why any remaining version checks or aliases serve current functionality.

**Acceptance Criteria:**
- Given a newly created library, when desktop, CLI and direct external clients query the same durable relations, then values, types, ordering and starting-snapshot behavior match existing current-format expectations.
- Given current discovery output, when consumers construct SQL, then it references durable relations and exposes no legacy compatibility fields.
- Given each matrix input, when its operation runs, then its stated outcome and non-mutation guarantees are demonstrated by focused tests.
- Given a supported current library or archive, when repair or restore encounters corruption, cancellation or an uncertain commit, then existing rollback/reconciliation and ownership protections remain effective.
- Given CLI help and maintained documentation, when a user follows the supported workflow, then no upgrade command or historical memory wrapper is advertised.

## Implementation Notes

- Approved 2026-11-17. Implementation removed compatibility wrappers, migrations, older archive support, and obsolete recovery tooling. Current durable raw/analytical relations and current rename aliases remain functional dependencies.
- Verification scheduling: the initial serial desktop run was interrupted after 11 completed tests, with no passing-suite claim. Final broad checks use at most four independent tests concurrently; names containing `cancel`, `interrupt`, `deadline`, or `writer_wait` run in serial filtered passes. This follows AGENTS bounded-parallelism guidance while isolating timing-sensitive tests. Default desktop all-targets covers the required desktop library and focused integration targets without redundant full-suite reruns.

## Plan Change Log

## Review Triage Log

Quick review, 2026-11-17: two medium findings, both routed to patch; no other findings.

| Finding | Verdict / route | Evidence and action |
|---|---|---|
| Partial variable renames in readable_sql integration tests | medium / patch | Inspected both functions: `legacy.columns` and `durable.rows` referenced undeclared locals. Fix the variable references without changing parity assertions. |
| Maintained handoffs advertise removed migrations | medium / patch | README links interpretation as current; interpretation, history and knowledge handoffs still promised old-schema reads/upgrades and archive 4. Correct the operational version statements and links. |
| Archive manifest retained old optional fields | medium / patch | Current archive 5 always emits public_versions and history_recovery; historical defaults were unnecessary compatibility parsing. Require both fields and test missing-field rejection. |
| Backup error text and duplicate desktop test case | low / patch | Correct schema-11 guard's old-version message and remove duplicated unsupported_schema case created by the error-code replacement. |
| Readable SQL corruption fixture expected removed per-query derivation | false as regression / fixture correction | Untouched baseline 474a95765aa49edb96c53380033903bf89042689 fails the same assertion (one test executed), recorded in baseline-readable-corruption evidence. Current durable definitions remain valid after the fixture's manual catalog edit. Explicitly damage the owned observation view to exercise missing-publication rejection; retain the missing-field rename check. No production validation was weakened or semantic regeneration added to reads. |
| Three manual query fixtures omit durable publication | medium / patch | Broad unit run reports missing f_<id> columns: fixtures inserted fields after create_robot published empty views, then only published names. Publish their durable views inside the existing fixture transaction; retain all value/type/snapshot assertions. |
| Wrapper rejection test expects wrong error code | low / patch | Binding errors are mapped to invalid_sql by execute_identified; actual output confirms that code. Correct the assertion, preserving rejection of all four memory relation families. |
| Storage corruption test expects read-time derivation | false as regression / fixture correction | Exact untouched baseline test also fails (baseline-storage-corruption: one executed, one failed). Preserve metadata browsing and assert publisher validation and repair refuse missing raw_columns without changing browsing rows or snapshot. |
| CLI discovery test still invokes removed names prepare | medium / patch | Integration output confirms unrecognized subcommand before discovery assertions. Delete only the obsolete preparation call; preserve emitted SQL, values and rename coverage. |
| External old-metadata test inspection invokes current-only preflight | medium / patch | Probe correctly refused old metadata before before/after assertions. A read-only test helper limited to catalog.library now inspects the fixture directly; production preflight and application rejection remain unchanged. Exact test passes. |
| Discovery cancellation shadow catalog is incomplete | medium / patch | Diagnosed database error is missing catalog.name_aliases while binding validation UNION. Forward the other required tables to lake in the test fixture so its expensive scan executes. Exact serial test passes with unchanged cancelled/timeout and under-one-second assertions. |

## Design Notes

Compatibility removal is broader than a symbol rename: application callers currently rely on memory wrappers. Move them together. Durable raw/analytical relations remain the shared implementation; readable projections intentionally expose a simpler interface. Preserve useful naming aliases for current rename operations, which are not development-version adapters.

## Verification

Run Cargo commands sequentially with one coordinator. Capture command output, exact source-state hashes, executed counts and results under `_bmad-output/verification/remove-legacy-compatibility/`. A zero-match run is not evidence.

- `cargo fmt --all -- --check` and `git diff --check` — clean formatting and whitespace.
- `cargo test --locked --features desktop --all-targets -- --test-threads=4 --skip cancel --skip interrupt --skip deadline --skip writer_wait` — required desktop library, focused integration targets, and broader acceptance; shared SQL fixtures and storage acceptance changed.
- `cargo test --locked --features desktop --all-targets FILTER -- --test-threads=1` — one serial pass per FILTER: `cancel`, `interrupt`, `deadline`, `writer_wait`; verify each executes tests.
- `cargo test --locked --no-default-features -- --test-threads=4 --skip cancel --skip interrupt --skip deadline --skip writer_wait` — required headless suite, independent fixtures.
- `cargo test --locked --no-default-features FILTER -- --test-threads=1` — the same four serial timing filters for headless coverage.
- `python -m unittest discover -s tests -p "test_*.py"` — maintained agent/release consumers remain consistent with changed CLI and discovery contracts.

Do not rerun broad checks after unrelated documentation edits. Any unavailable runtime or external fixture must be reported explicitly rather than counted as a passing acceptance check.


## Final verification and user scope update

The user instructed "only run the tests which are needed" on 2026-11-17. This supersedes the remaining broad headless verification schedule above. The active headless integration run was stopped; it is explicitly recorded as incomplete, not as a passing full suite. No further broad reruns were performed.

Final source hash: `f2a6937a18c122f39c5c77d0b8acb73250bc06a8f0407b6eadc6f7d8feb75a0c`. Exact commands, counts, source-file hashes and output are in `../verification/remove-legacy-compatibility/`. See `coverage-summary.json` and `summary.md` there.

- 273 distinct desktop library/integration tests passed across recorded runs and focused corrections; two private-fixture tests were ignored.
- 138 distinct headless tests completed successfully, including all 62 independent library tests after an unchanged isolated history retry, plus binary/CLI and other completed integration tests. The full headless suite is not claimed.
- 47 Python consumer tests passed. Python/skill sources remain unchanged since that evidence.
- Formatting and whitespace checks passed on final source state.
- Two test-only fixtures failed identically on the untouched baseline; their corrected cases and all review fixes passed focused checks. No production assertions or timing bounds were weakened.
- Writer-lock contention and a Windows access-denied failure passed unchanged in isolated reruns. Those diagnostics remain recorded.

Evidence reuse: production code, dependencies and runtime have not changed since the broad desktop run. Later source changes were confined to the failed test fixtures in query/storage/names and CLI/external-recovery tests; every changed case was rerun. Unaffected passing tests retain their original source manifests. No findings remain unresolved or deferred.
