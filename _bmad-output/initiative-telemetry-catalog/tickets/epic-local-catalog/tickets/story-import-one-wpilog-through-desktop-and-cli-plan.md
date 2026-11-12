---
title: 'Import one WPILog through desktop and CLI'
type: 'feature'
ticket: 1
created: '2026-11-11'
status: built
acceptance: accepted
baseline_revision: '644d7a986ebb3a845a9e6aed23ecae92c608c058'
route: 'full'
route_source: 'auto'
risk: 'high'
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 1
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/tickets/story-import-one-wpilog-through-desktop-and-cli.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/storage-contract-proposal.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/query-cli-contract-proposal.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/fixture-inspection.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Hawk Scope has only a synthetic GPUI/SQLite prototype. Analysts need the first real, offline WPILog import/discovery/raw-query journey in CLI and egui.

**Approach:** Implement shared Rust application services with retained originals, one DuckLake catalog backed by SQLite-WAL, faithful pinned wpilog-polars decoding, process coordination, read-only analytical SQL, exact structured CLI output, and an egui catalog shell. All nine requirements of the context story are binding acceptance.

## Boundaries & Constraints

**Always:** Explicit season-specific robot identity; newest-created default; durable IDs, source provenance and change sequence. Original bytes retained and external files untouched. Source rows and telemetry publish atomically; final duplicate check and publication serialize across processes. Query snapshots retain membership and files. Offline minimal packaged extensions; shared enforced read-only service, bounded cancellable waits and queries. Pin and record actual dependency/runtime builds, SQLite WAL mode and WAL-reset fix. Preserve historical GPUI evidence. GUI-free core/CLI builds.

**Never:** Aggregate equal-time observations, forward-fill, align, silently reassign cross-robot duplicates, claim hostile-SQL sandboxing, publish partial imports, replace DuckLake with another backend, commit private logs, or claim missing platform/human checks passed. Hoot, REV, charts, saved analysis/history, full batch/resolution UX, regeneration, backup and cleanup operations are later work.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Real import | Empty library, explicit robot, Q5/practice | Byte-identical originals, Q5 match metadata, one practice session, persistent associations | Actionable import failure |
| Decoder fidelity | Repeated timestamps, entry reuse, scalars/arrays/custom/schema records, supported incomplete tail | Same observation values/types/order/timestamps as pinned record API; payload/schema retained | Decoder error remains unpublished |
| Publication failure | Existing source, injected read/decode/write fault or cancellation/termination | Existing data usable; no successful partial source | Reconcile uncertain commit by durable identity before retry or indeterminate |
| Duplicates | Renamed same bytes, same name changed bytes, cross-robot same bytes | Same-robot skip; changed bytes eligible; cross-robot required-choice without publication | Serialized fresh check prevents racing duplicates |
| Raw queries | Reads, invalid SQL/IDs, exact integer/blob/list/null, result limit/timeout/cancel | Shared discovery and exact typed results, explicit truncation | Actionable invalid/busy/cancel/timeout errors, never empty success |
| Query mutation | Direct DML/DDL, external writes, reachable indirect helpers | Reject through shared actual runtime; data/schema unchanged | Structured rejection |
| Concurrent processes | Held reader and distinct publishing writer; held writer | Original reader snapshot stable; later query sees new source; no file reclamation | Bounded cancellable writer busy result |

</intent-contract>

## Code Map

- `Cargo.toml`, `Cargo.lock`: current single package mandates GPUI and SQLite; split dependency graph into independent core/CLI and optional egui desktop. Preserve old code in historical package/examples with its existing evidence.
- `src/data.rs`: synthetic in-memory SQLite; cancellation concept only is reusable, not storage or read-only enforcement. `src/main.rs`: replace prototype command dispatch. `src/ui.rs`, `src/chart.rs`, `src/telemetry_plot.rs`: GPUI evidence to preserve.
- `tests/cli.rs`, `tests/windows_interrupt.py`: existing process/cancellation patterns. `.github/workflows/build.yml`: existing three-OS matrix needs production checks.
- `../wpilog-polars/src/datalog.rs`: public DataLogReader record API preserves order, typed values and incomplete-tail behavior. Pin clean revision fb2a65bae3a825692f5dfb43dd1f102385208977 from https://github.com/willtoth/wpilog-polars. High-level DataFrame converter groups timestamps: do not use it as multiplicity oracle.
- Real Q5: `C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q5/akit_26-03-14_16-24-15_marea_q5.wpilog`; practice: `C:/Users/wtoth/Downloads/2713_logs/Practices/2024-W38/Log_24-09-18_14-06-58.wpilog`. Configure private fixture paths through environment.

## Tasks & Acceptance

**Execution:**
- [x] `Cargo.toml`, `Cargo.lock`, `historical/gpui/` -- preserve prototype, establish production core/CLI and optional desktop, resolve latest stable compatible dependencies and reproducible decoder pin.
- [x] `src/core/storage.rs`, `src/core/locking.rs` -- implement DuckLake application records, per-robot typed telemetry, raw attribution views, SQLite-WAL initialization, lifecycle-then-writer OS locks, stable IDs/revisions and snapshot lifetime. Durable records stay in DuckLake; transient UI preferences separate.
- [x] `src/core/import.rs` -- copy/hash/decode staging with record-level wpilog-polars, entry lifecycle/schema retention and event metadata; flush/promote original before atomic publication; reconcile uncertain outcomes and serialize duplicate checks.
- [x] `src/core/query.rs`, `src/core/mod.rs` -- implement shared discovery, read-only separate query runtime with parsed single result query, minimal extensions/config lockdown, cancellation/timeouts and typed values.
- [x] `src/main.rs`, `src/cli.rs` -- expose robot creation/list, import, sessions/recordings/sources/fields/schema discovery and raw query with versioned structured success/error output and exact values.
- [x] `src/desktop.rs` -- implement accepted egui catalog/navigation/import/field inspection/editable raw SQL journey using shared services and accurate outcomes.
- [x] `tests/catalog.rs`, `tests/cli.rs`, `tests/concurrency.rs`, `tests/fixtures/` -- test every matrix row through CLI/shared actual runtime, pinned decoder oracle, two processes and publication process termination; synthetic tests supplement real logs.
- [x] `scripts/verify-story-2-1.ps1`, `.github/workflows/build.yml`, `README.md`, `docs/runtime-baseline.md` -- package runtime/extensions offline, verify all matrix tests and real fixtures, document effective limits/commands/exact versions/OS and native human evidence gaps.

Execution and acceptance are complete. The final Windows gate was closed by the user confirmation recorded at the end of this plan.

**Acceptance Criteria:**
- Given the real Q5 and practice files and an empty library, when desktop/CLI import and reopen, then robot identity, match/practice metadata, recordings/sources/fields and faithful exact values persist and agree with the pinned decoder.
- Given a committed library, when failures, cancellation, termination, duplicates and simultaneous writers occur, then matrix outcomes hold and previous sources remain usable with no partial success.
- Given packaged offline query runtime, when analytical reads or direct/indirect mutation attempts execute through desktop/CLI, then reads work and mutations fail without changing managed data/schema; SQL alone selects data.
- Given two processes, when a writer publishes while a reader holds its starting snapshot, then the reader remains stable and a subsequent query sees new membership; lock waits are bounded/cancellable.
- Given installed desktop on Windows x64, when a human performs native import/browse/raw-query and CLI runs offline, then the accepted shell works, core/CLI omit GUI dependencies, shutdown releases resources, SQLite-WAL and its packaged WAL-reset fix are evidenced. Missing Windows evidence is incomplete acceptance. Linux/macOS checks are release-preparation work and do not gate development.

## Initial Implementation Notes (historical)

- Added shared core/CLI, optional egui shell, retained-source DuckLake publication, lifecycle/writer locks, record-level pinned decoding, snapshot queries, typed results and read-only SQL validation/runtime restrictions. Preserved the original GPUI package and lockfile under `historical/gpui`.
- Stock DuckDB 2.0 SQLite extension reported SQLite 3.38.1 and DELETE mode. Rebuilt its pinned source with SQLite 3.54.1; application probes now verify that version and WAL. Bundled rusqlite only initializes journal mode. Runtime binaries are local ignored artifacts, with reproducible packaging source and recorded hashes.
- Corrected Windows path/flush/lock mapping, stack allocation, and sparse appender memory problems encountered by executable tests. Publication uses one live telemetry appender and 8192-observation narrow buffers. Imports default to 30 minutes, analytical queries to 120 seconds.
- Full implementation diff was staged and inspected, including new files. Generated dependency lockfiles accompany the production dependency graph; historical source files preserve their original Git blob identities. No commit was created.
- Final local suite: 6 catalog, 2 CLI, 4 process tests passed; desktop compile and formatting passed. Full real Q5/practice oracle passed before two narrow output/provenance corrections, whose focused public checks subsequently passed. Detailed evidence and limits: [runtime baseline](../../../../../docs/runtime-baseline.md).

## Plan Change Log

- 2026-11-11 review amendment: repair demonstrated input/cancellation/result-boundary defects and add independent persistence assertions under the existing nine requirements. KEEP the committed catalog-tree/compact desktop, exact typed results and duplicate labels, retained-source publication, pinned runtime and decoder, and Windows-only incremental acceptance policy. The baseline contains accepted committed user work; do not revert those commits or rederive the product. Apply bounded corrections to the demonstrated defects and preserve the successful implementation. Clean-host acceptance stays explicit; unsupported future library upgrades remain later story work.

- 2026-11-11: User explicitly resumed Story 2.1 to resolve the recorded Windows verification blockers and complete thorough review. Preserve the original implementation baseline. Implementation is now committed in `4d96f6a2034b4ff28e26c18610b3480b9ff52dec`, followed by catalog-tree refinement in `c647084b0d6e6ef53ac3539f055997671035298a`; the working tree was clean at resume. Earlier staged/uncommitted statements below describe the prior auto run only.

## Resume work - 2026-11-11

- Reconcile implementation with the existing story and current compact Catalog/SQL desktop. Preserve accepted user changes in the committed catalog tree and plain table selections.
- Exercise the conventional Windows extension packaging path in `scripts/package_runtime.py` without `--existing-sqlite`; correct reproducible packaging defects, verify packaged runtime/WAL, and create a relocatable application package for an installed offline import/discovery/query check. An isolated build/package on this development machine is not an independent clean-host claim. Record exact evidence and any unavailable clean-host validation in `docs/runtime-baseline.md`.
- Verify the existing production code and any fixes with the plan's commands and desktop tests. Retain prior expensive real-fixture evidence when untouched; rerun the required fixture command when changes affect import/runtime behavior. Use the named private fixtures via environment variables, never commit private logs or runtime binaries.
- Prepare the current Windows executable and disposable library for native interaction verification. Prior agent-operated native checks in `docs/desktop-redesign-verification.md` are evidence, not human acceptance; the new catalog tree and final result-scroll fix still need native recheck. Explicit human acceptance remains pending until supplied by the user.
- Finish all feasible implementation and packaging work, then report concrete remaining evidence gaps. The parent will run the independent thorough review over the full story diff from the preserved baseline, fix findings and reconcile the final plan state. Do not erase unresolved acceptance requirements or represent unavailable human/clean-host checks as passes.

## Review Triage Log

Resume review begins after implementation edits stabilized. The conventional CMake packaging build and fresh-runtime verification continue separately; entering review does not claim their acceptance. The user confirmed the required human Windows journey passed on 2026-11-11.

| Finding | Verdict | Evidence and disposition |
|---|---|---|
| B1: cancellation in BeforeCommit | high | The final control check precedes the callback; a callback can cancel and return success. Patch a control check immediately before COMMIT and prove rollback at that boundary. Same cause as E1. |
| B2: blocking/unbounded SQL input | medium | CLI reads file/stdin to EOF before validation and checks no Control while stdin is open. Repair bounded, cancellable acquisition; test an open pipe past its deadline and oversize input. Same cause as E2. |
| B3: snapshot preparation misses cancellation | medium | The watchdog begins only in execute; connect/robot-view preparation happens beforehand without an active interrupt guard. Extend operation control over native snapshot preparation and each view loop, preserving the caller deadline. |
| B4: incomplete byte accounting | medium | Accounting excludes JSON separators and result metadata. Bound the serialized QueryResult data payload, explicitly excluding the CLI envelope, and test its actual serialized size and byte-specific truncation. |
| B5: future schema version | false | All current application writers create schema version 1; no supported path produces a newer version. Unsupported upgrades/deletion/version policy are explicitly story 2.9. Direct third-party catalog writers are outside the supported contract. Do not invent an upgrade mechanism in this story. |
| B6: unrelated metadata suffix collision | medium | Any field ending /MatchNumber or /EventName can override session identity. Restrict metadata recognition to the established DriverStation/FMSInfo topics and reject conflicting authoritative identity instead of constructing a fabricated match. |
| B7: packaged runtime directory fallback | medium | Removing the whole adjacent runtime permits the compile-time workspace fallback, unlike removing one file. Restrict implicit fallback to actual development executable locations; test missing directory and missing file independently. |
| B8: timeout overflow | medium | CLI accepts all u64 values before unchecked Instant addition. Validate the representable timeout and return the structured invalid-arguments envelope. Same cause as E3. |
| B9: shared conversion oracle | medium | Expected private-fixture values call production decode_value/encode, so adapter defects can agree on both sides. Derive expected JSON from the pinned record API independently and add literal opaque/schema/array assertions. Same cause as V1 and I3. |
| B10: termination assertions only count sources | medium | The test permits a visible source without verifying complete observations or retained bytes. Assert previous and visible-new source integrity before and after retry. Same evidence gap as I4. |
| E1: BeforeCommit cancellation | high | Verified duplicate of B1; final callback is followed directly by COMMIT. Fix with B1. |
| E2: stdin EOF wait ignores control | medium | Verified duplicate of B2; flag-only Ctrl-C handler cannot interrupt read_to_string. Fix with B2. |
| E3: timeout overflow | medium | Verified duplicate of B8. Fix with B8. |
| E4: extended UNC normalization | medium | Stripping the extended prefix from an extended UNC path makes it relative. Preserve the absolute network prefix (without claiming network filesystem support) and test normalization without a live share. |
| E5: result is materialized before truncation | medium | Pinned duckdb-rs query calls execute_prepared; row limits are checked afterward. Use its supported streaming execution while preserving existing exact Value conversion and duplicate labels; verify a huge range returns the bounded prefix. |
| E6: truncated fixture field discovery | medium | The oracle never asserts fields.complete before its loop. Add the assertion so a partial field inventory cannot count as a complete fixture pass. |
| V1: opaque payload assertion absent | medium | Pre-verified gap: fixtures contain opaque bytes but tests only compare integer values; the shared oracle cannot independently catch adapter loss. Add literal AP8B, source sequence/time, declared type and schema-byte assertions. |
| V2: byte truncation branch untested | medium | Pre-verified gap: existing test reaches only the row limit; desktop injects a result. Add an actual query exceeding its byte budget with fitting rows retained and correct reason. |
| V3: populated desktop Catalog::load untested | medium | Pre-verified gap: existing desktop fixtures bypass the SQL-to-model mapping. Import a synthetic log and load the real desktop catalog, checking source/session/field associations and import-session resolution. |
| I1: clean-host package evidence missing | medium | The diff accurately reports that local relocation is narrower than a fresh host. Complete feasible package/build/runtime checks and retain independent clean-host validation as an external acceptance gap; no code rollback would supply a host. |
| I2: real files exercised through core, frontends synthetic | low | Shared services, real decoder/storage oracle, exact CLI integration, native UI inspection and user-confirmed journey provide compositional evidence, but not one recorded full real-file comparison across both frontends. Retain the scope of each check accurately; use a real Q5 in the final relocated CLI smoke journey. |
| I3: partly shared oracle | medium | Same verified evidence gap as B9/V1; strengthen the independent expected-value path. |
| I4: failure checks narrower than full integrity/uncertain commit | medium | Counts alone miss partial telemetry; the reconciliation branch also lacks induced outcomes. Strengthen integrity assertions and test reconciliation against actual committed/missing source identities and an unavailable catalog through a private helper, without a new CLI test hook. |
| I5: native restrictions not independently exhausted | false | Requirement 6 is the shared application SQL boundary, not a hostile-SQL sandbox or a requirement that every defense layer independently enforce every prohibition. The live-runtime service rejects the listed mutations before execution as intended. Keep claims limited to exercised public inputs. |
| I6: held snapshot checks only membership | medium | The process test holds a real snapshot but asserts catalog count only. Add held raw observation/value checks and confirm a later snapshot sees both sources. |
| S1: installed verifier coerces numeric values | medium | Focused package review showed PowerShell -ceq can coerce the expected string to a rounded numeric left operand. Fixed by requiring string values and ordinal string equality before claiming exact BIGINT preservation. |
| S2: installed verifier accepts development fallback | medium | The verifier required only an executable, so target/debug could use the development runtime. Fixed by requiring the adjacent extensions, runtime manifest and package manifest, and checking extension hashes before creating evidence. A development-directory negative check now fails without creating its evidence directory. |

Grouped implementation corrections: cancellation and input limits (B1/B2/B3/B8/E1/E2/E3); result materialization/accounting (B4/E5/V2); match identity (B6); runtime/path resolution (B7/E4); independent fidelity/integrity checks (B9/B10/E6/V1/V3/I3/I4/I6). These are bounded implementation/test amendments under settled intent. No new product approval is needed. Every reported finding remains visible above before grouping.

Follow-up review, 2026-11-11: the edge-case reviewer inspected the complete resume diff after corrections and found no concrete unresolved or new defects. It independently checked the pinned streaming execution/row-conversion lifetime, interrupt-worker cleanup, compatible authoritative metadata combination, input bounds and cancellation, timeout overflow, UNC normalization and serialized result limits. The focused package verifier review's two findings (S1/S2) were corrected and its real installed smoke plus missing-runtime negative case passed. Full verification is recorded separately below; inspection alone is not a test pass.

## Design Notes

Full route: a new cross-layer production slice substantially exceeds 100 changed lines. High risk follows durable publication and mutation boundaries. Physical observations carry source ID, signed microseconds and source sequence; generated field columns retain explicit binding metadata. Lifecycle shared locks protect readers/imports; writer exclusive locks cover duplicate recheck through settled commit. No cleanup operation is introduced.

Only Windows x64 is locally available; no Git remote is configured to dispatch CI. Under the 2026-11-11 user decision, Linux/macOS evidence is deferred to release preparation and cannot block development. The user confirmed the Windows native human journey passed during resume. The conventional runtime build and installed checks are recorded separately in the runtime baseline; the subsequent user confirmation closes the independent clean-host acceptance gate.

## Verification

**Commands:**
- `cargo fmt --all -- --check` -- formatting passes.
- `cargo test --no-default-features` -- production core/CLI and complete matrix suite pass without GUI dependencies.
- `cargo check --features desktop` -- egui shell compiles.
- `powershell -NoProfile -File scripts/verify-story-2-1.ps1` -- runs real Q5/practice decoder comparisons, offline import/reopen/discovery/query, mutation probes, two-process snapshots/exclusion and interrupted-publication checks; fails rather than silently skips missing fixtures/runtime.

**Manual checks:**
- Native desktop launch/import/browse/query on Windows x64; record tested OS/build, runtime and WAL fix evidence separately. Linux/macOS equivalents are deferred release-preparation checks, not story or epic handoff gates.

## Prior Auto Run Result (historical)

Status: blocked.

Blocking condition at that time (updated by user decision 2026-11-11): Windows native human desktop journey and Windows clean-host packaging remained unverified. Linux/macOS execution, native journeys and packaging checks were deferred to release preparation and no longer blocked this or later development. This workspace had only Windows x64 and wasm Rust targets and no configured Git remote. Human checks cannot be substituted with compilation or agent assertions. The resume evidence supersedes this historical status.

Implemented code remains staged and uncommitted. The ticket source was not edited. Step 3 verification halted before the independent step-4 review; no review approval or full story acceptance is claimed. Execution task checkboxes remain open until complete acceptance and review.

Observed automated results:

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --no-default-features`: 12 passed; private oracle explicitly ignored in this ordinary suite, then executed separately below.
- `cargo check --locked --features desktop`: passed.
- `powershell -NoProfile -File scripts/verify-story-2-1.ps1`: exited 0; real Q5 1,228,819 and practice 7,529,124 observations matched ordered decoder values/timestamps/sequence, retained bytes, Q5 metadata and one practice session. Private oracle duration: 1439.41 seconds.
- Actual packaged runtime diagnostics: DuckDB v2.0.0, rebuilt SQLite 3.54.1, journal_mode WAL. Final public logs and runtime JSON are under `target/`; the private-fixture evidence file is explicitly labeled observed excerpts, not continuous stdout.
- `git diff --cached --check`: passed.

Matrix evidence: real import/fidelity map to `private_fixtures_match_pinned_record_api` and `retained_faithful_duplicate_and_reopen`; failure/cancellation to `failed_decode_preserves_existing`, `injected_failures_and_cancellation_are_atomic`, and termination/retry; duplicates to retention/reopen and simultaneous-import process tests; raw queries/mutation to catalog exact-output/rejection, timeout and CLI tests; concurrency to held snapshot and bounded writer process tests. This coverage is not a claim that native/manual acceptance or exhaustive failure recovery has passed.

Additional limitations: clean full-CMake extension packaging has not been independently verified (local Windows build reused the matching Cargo native library); process termination does not establish power-loss durability. Desktop design fidelity, interaction and shutdown need native verification. Fixed SQL ARRAY and nested UHUGEINT results are explicitly rejected because the binding cannot encode them losslessly; WPILog LIST arrays are supported. See the runtime baseline for exact versions, hashes and evidence scope.

## Platform policy amendment - 2026-11-11

User explicitly removed Linux/macOS incremental verification gates across development while retaining support and builds. Updated acceptance, manual checks and blocked reason accordingly. Previous cross-platform halt rationale is superseded. Windows checks and independent review were still outstanding at that point; see the resume result for their current state. No missing check was marked passed.

## Resume result - 2026-11-11

Implementation and thorough review are complete. All actionable code/test findings in the triage log were corrected; the follow-up edge review found no remaining concrete defect. The relocated real-Q5 CLI journey supplies the additional frontend evidence requested by I2. I1 remained an external acceptance gap at delivery because this session had no independent clean Windows host. The plan stayed blocked until the subsequent user confirmation below supplied the remaining acceptance. No scope or safety requirement was waived.

- `powershell -NoProfile -File scripts/verify-story-2-1.ps1`: **exit 0**, continuous log `target/story-2-1-final-verification.log`; total 1883.53 seconds. Formatting, **18 core/CLI/process tests**, desktop type-check and **23 desktop-enabled library tests** passed. The separately required private oracle passed in **1614.74 seconds**, comparing Q5 **1,228,819** and practice **7,529,124** observations independently against the pinned record API, including complete field inventories, ordered values/types/timestamps/sequence, retained originals and session identity.
- `cargo build --locked --features desktop`: **exit 0**; log `target/story-2-1-desktop-final-build.log`. Executable SHA-256 `29ff33745be7bcc1cf436e3d13dc841ecbda0e3b876d48392d48bbc3b0986dcf`.
- Conventional `python scripts/package_runtime.py`: **exit 0**; log `target/package-runtime-resume-confirmed.log`. The rebuilt SQLite extension reports **3.54.1 / WAL**, with hash `21767701412cf4be828ddc8c2ae6c07f122024b4c31616d8ee79c19852748be9`.
- Relocated final-code package synthetic verification: **passed**, `target/story-2-1-installed-candidate/verification.json`. Real-Q5 CLI import/reopen/schema/raw-query/retention: **passed**, `target/story-2-1-packaged-q5/verification.json`; **606 field bindings**, one MAREA match-5 session, exact **1,228,819** raw rows and ordered source attribution. These use the adjacent packaged runtime with the runtime override cleared.
- User-confirmed human Windows import/browse/SQL/close/reopen: **passed**. The prior agent-operated catalog-tree and result-scroll recheck also passed. The optional additional native check of the new package stopped immediately when Computer Use reported physical Escape, before window state was observed; no new native pass is claimed.

The final relocatable delivery uses the tested executable/runtime bytes, current documentation and committed source revision in its manifest. Delivery paths: `target/story-2-1-windows-final` and `target/HawkScope-Windows-x64-story-2.1.zip`. The bundle includes `verification/verify-installed.ps1` and README instructions for repeatable independent offline Windows verification. Private logs and generated telemetry remain outside the bundle and Git. Linux/macOS checks stay deferred to release preparation; no push or remote CI run was performed.

## Final acceptance - 2026-11-11

After receiving the bundle and the explicit remaining clean-host Windows verification instructions, the user replied **"yes it works, are we done with 2.1"**. Record this as user-reported acceptance of the remaining Windows gate, alongside the earlier explicit human desktop pass. It is not a new agent-operated check or an independently collected host report. Requirement 9 and review finding I1 are closed; implementation, review, verification and acceptance are complete. The plan is now `built` with acceptance `accepted`.

Accepted implementation: `02108ef3d24ee0fe55b024409759404998fc0784`. This closing update changes status and evidence only, so the already-passed tests were not repeated. Story 2.2, **Publish concurrent imports without duplicates or partial success**, is the next draft to refine; its allowed cross-robot resolutions and request/result contract remain to be settled before implementation.
