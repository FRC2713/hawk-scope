---
title: 'Query two sessions through one interpretation contract'
type: 'feature'
ticket: 1
created: '2026-11-13'
status: built
baseline_revision: '20bd221d5e85320b88c601170c461c05f4a72e53'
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
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/tickets/story-query-two-sessions-through-one-interpretation-contract.md'
  - 'C:/Users/wtoth/Src/hawk-scope/docs/catalog-handoff.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Raw SQL cannot yet compare sessions using discoverable, typed sample-driven values with trustworthy continuity and observation origins.

**Approach:** Extend the shared snapshot query service with robot-scoped analytical views, explicit local-reference metadata, shared discovery, and desktop details. Preserve exact raw observations and existing query guarantees.

## Boundaries & Constraints

**Always:** One analytical event per supported source observation; decoder sequence orders equal times; carry only within robot/session/recording/source/segment. Preserve exact integers, arrays and opaque values, raw time, SQL selection, run identities, read-only enforcement, cancellation, truncation and previous-result behavior. Reference-local zero offset never subtracts file starts. Unknown measured uncertainty remains null. Use existing egui components and short familiar labels. Windows is the development target.

**Never:** Infer cross-source synchronization from file grouping; merge field identities by name; append columns to user projections; introduce expiry, periodic sampling, time deduplication, charts, mapping/alignment editors, automatic query reruns, cloud access or an independent durable cache. Mapping and automatic alignment remain later stories.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Two sessions | Named A/S1 six and B/S2 two observations from contract | Eight exact raw and analytical events, distinct bindings and attribution, integer 9007199254740993 preserved | No error |
| Carry and time filter | x=42 at 10, y update at 20; filter time=20 | x=42, origin time=10 and age=10 | No default expiry |
| Reset/session/source boundary | A time regresses 20 to 2; new session; extra unknown source | Empty carry at boundary; local segment identity; unknown shared placement after reset/on extra source | No invented synchronization |
| Missing/repeated/other robot | Missing predecessor, identical repeated update, incompatible x on robot B | Null value/origin before predecessor; multiplicity preserved; isolated types | Missing binding fails explicitly |
| Snapshot | Hold reader, import later, lazily create analytical view | Old fields, rows and reference interpretation; new explicit run sees commit | Run/snapshot identity retained |
| Failure/limits | Invalid or mutating SQL, cancellation, no rows, row truncation | Explicit failures/empty success/truncation remain distinct; previous result and SQL retained in desktop | No committed mutation; resources released |
| Recovery | Reopen, regenerate, backup and restore separate library | Stable reference/source/field associations and exact raw/analytical rows | Unsupported schema/archive/evidence versions fail |
| Hoot | Public synthetic-two-double.hoot imported normally | Exact raw access, explicitly unknown alignment; no asserted established analytical continuity | No fabricated reference |

</intent-contract>

## Code Map

- `src/core/query.rs`: Snapshot transaction, raw-view registry, AST relation visitor, generated identifiers, payload lookup, execute encoding/limits/watchdog. Extend lazy view preparation on the SAME connection; configuration is locked after schemas are created.
- `src/core/storage.rs`: schema validation/initialization, discover(fields), declared-type mapping. Shared discoverable identifiers should also serve desktop.
- `src/core/import.rs`: source publication transaction around source/recording insertion; decoder constants identify WPILog/Hoot; data sequence preserves order. Controls have separate record sequence; field lifecycle controls are not clock resets.
- `src/core/import/regenerate.rs`: preserves identities while replacing telemetry; source.modified_sequence changes and must not select reference.
- `src/core/backup.rs`: table enumeration plus schema/layout/relationship validation and restore checks; new tables need explicit validation/version coverage.
- `src/cli.rs`: schema delegates to fields discovery; query delegates to shared service.
- `src/desktop/model.rs`, `src/desktop/catalog.rs`, `src/desktop/query_ui.rs`, `src/desktop/tests.rs`: snapshot-loaded field/source models, technical details, existing query/result state and rendered-frame tests. Preserve Catalog/SQL layout and exact inspector.
- `tests/common/fixture.rs`, `tests/cli.rs`, `tests/backup.rs`, `tests/regeneration.rs`, `tests/concurrency.rs`: small normal-import fixture and adapter/lifecycle patterns.

## Design Notes

Full route: estimated several hundred lines across query, persistence, adapters and tests, exceeding 100 lines. Risk high: silently wrong carry/attribution changes conclusions.

Record SQL shape before implementation: `memory.analytical.robot_<32-hex-id>`; six existing attribution columns retain VARCHAR IDs and BIGINT sequence/time. Add `_hs_segment_id BIGINT`, nullable `_hs_session_time_us BIGINT`, `_hs_offset_us BIGINT`, `_hs_alignment_method VARCHAR`, `_hs_uncertainty_us BIGINT`. Preserve typed `f_<field-id>`; add `f_<field-id>_origin_sequence BIGINT`, `f_<field-id>_origin_time_us BIGINT`. Event source and discovered field ID complete origin identity; equal event/origin sequence means observed. Discovery exposes exact relation/column names and logical types, never guesses from display names.

Continuity representation: metadata schema 3 and archive format 2, explicit rejection of unsupported old versions with existing reimport guidance. Add application table `catalog.session_references(session_id VARCHAR, source_id VARCHAR, method VARCHAR, version INTEGER)`. First successfully imported WPILog in a session transactionally becomes its declared local reference if none exists, method `source_reference`, version 1. This defines a local reference convention, not synchronization evidence. Hoot does not establish a reference. Later imports/regeneration never replace it. Validate uniqueness, source/session association, supported decoder/version and evidence version. Backup/restore includes and validates the table; no defaults/constraints/views requiring separate archive objects.

WPILog source order establishes local continuity; regression detected before the regressing event starts a fresh segment. No supported decoder explicit reset marker exists today; field start/finish controls are not resets. Reference segment zero has session_time=source_time and offset=0; uncertainty unknown. Other WPILog sources and reset segments may have source-local carry, but session time/offset/method remain null. Hoot remains raw and unknown rather than claiming an analytical clock. Windows over complete source order, partitioned by all continuity keys, precede outer SQL filters. Typed last-value windows or carried identity lookup must preserve nested payload nulls.

## Tasks & Acceptance

**Execution:**
- [x] `tests/common/interpretation_fixture.rs`, `tests/fixtures/interpretation-expected.json`, `tests/interpretation.rs` — create named tiny fixtures and literal independent expected rows from the contract BEFORE views; cover the matrix through normal imports. Keep the oracle independent of analytical implementation and arrange independent review.
- [x] `src/core/storage.rs`, `src/core/import.rs`, `src/core/backup.rs`, `src/core/import/regenerate.rs` — implement declared reference metadata, version policy and lifecycle validation/preservation.
- [x] `src/core/query.rs` — add lazy robot analytical relations with sequence windows, segments, origins and snapshot-bound metadata; leave raw relation shape unchanged.
- [x] `src/core/storage.rs`, `src/cli.rs`, `src/desktop/model.rs`, `src/desktop/catalog.rs` — expose shared exact names/types and actual reference/unknown status beside affected session/source, with provenance in details.
- [x] `tests/cli.rs`, `src/desktop/tests.rs`, `tests/interpretation.rs` — run same explicitly ordered comparison SQL through both adapters; assert exact expected rows and visible details, SQL preservation, selection independence, failure/previous-result handling. Include held snapshot lazy creation after import and lifecycle round trips.
- [x] `scripts/verify-interpretation.ps1`, `README.md`, `docs/catalog-handoff.md` — document query/version/reference convention and add bounded CLI verification with real 30-second command deadlines; record native Windows agent-operated smoke for discovery, two-session result and exact inspector. Preserve historical handoff evidence.

**Acceptance Criteria:**
- Given the named fixtures and incompatible robot, when CLI and desktop discover and run identical ordered raw/comparison SQL, then exact manifest values/types/origins/attribution agree and bindings stay isolated; Catalog selection does not modify SQL.
- Given sparse, repeated and regressing observations, when analytical SQL filters or projects them, then every supported observation remains an event, predecessors survive filtering only within its segment and reference/unknown placement matches the matrix without extra user-result columns.
- Given a held snapshot before an import, when analytical views are created afterward, then old schema/membership/reference remain fixed and a later explicit run sees the new state with its own identity.
- Given a failed/cancelled/truncated run, when desktop and CLI report results, then existing distinct outcomes and exact-value inspection remain usable, SQL is preserved and committed state is unchanged by read-only violations.
- Given durable references, when reopen/regenerate/separate restore completes, then identities and exact queries remain consistent and unsupported versions fail explicitly.
- Given a native Windows app using the fixture library, when field details, comparison results and exact integer inspection are exercised, then discovered identifiers and alignment status are visible and standard navigation works; record agent-operated evidence without claiming human installed acceptance.

## Implementation Notes

- Implemented metadata schema 3 / archive format 2 and transactional local-reference declarations. Regeneration preserves the existing declaration; opening and restoring validate evidence version, uniqueness, decoder/version and session/source associations.
- Analytical relations carry observation structs (typed payload plus sequence/time), preserving nested payload nulls. Source-order lag/sum detects regressions; carry windows include all continuity keys and run before user predicates. Hoot has raw rows only.
- Shared field discovery supplies exact relations, types and origins to CLI/desktop. CLI schema also supplies event-column types. Source alignment status is shown beside the affected source in the selected desktop session; detailed identifiers use existing collapsing details.
- Parent agent independently reviewed the literal analytical oracle against fixture order before views, and separately reviewed the eight literal raw rows. Both reviews passed; equal-time carry, reset emptiness and reference-local timestamps were explicitly checked.
- Initial run: native Windows smoke was blocked: parent read the computer-use skill, but this session has no required `node_repl` tool for the mandated sky automation. No native or human-installed acceptance is claimed. The CLI verifier preserves a library and comparison SQL for later native testing.

## Plan Change Log

## Review Triage Log

| Finding | Verdict | Evidence and route |
|---|---|---|
| Quick: non-1.0 WPILog publishes an invalid reference (`src/core/import.rs`) | high | Verified pinned reader accepts versions >= 0x0100, publication accepted every non-Hoot source, and reference validation requires 256. A first 0x0101 import could poison subsequent library access. Route: patch; restrict reference publication to version 256, matching existing analytical/validation eligibility. No new public surface; preserve raw import behavior. Add regression for reopen/raw access/no analytical rows and subsequent valid reference publication. |

## Verification

Run sequentially; tiny fixture operations use 30-second Controls/CLI deadlines and record durations. Compilation is separate from tiny-operation budgets.

- `cargo fmt --all -- --check` — formatting passes.
- `cargo test --locked --no-default-features --test interpretation -- --test-threads=1` — all matrix/oracle/snapshot/lifecycle checks pass.
- `cargo test --locked --no-default-features --test cli --test regeneration --test backup --test concurrency -- --test-threads=1` — adapter and existing recovery/failure guarantees pass.
- `cargo test --locked --no-default-features --lib -- --test-threads=1` — storage/query/version validation checks pass.
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1` — desktop adapter/result/discovery checks pass.
- `cargo build --locked --features desktop` — native executable builds.
- `powershell -NoProfile -File scripts/verify-interpretation.ps1` — named fixture CLI comparison/discovery under per-operation deadlines; record command/evidence durations.
- Native Windows smoke using the generated fixture library: discovery, two-session result, exact integer inspector and navigation; screenshots/log under target and concise evidence in plan. Read computer-use skill before controlling the application.

### Agent verification record, 2026-11-13

- Initial interpretation suite: 2 passed; compile 24.13s, runtime 36.57s. Earlier run exposed the remaining regeneration schema-2 gate; corrected to schema 3 and reran successfully.
- Existing adapter/recovery invocation: backup 5 passed (43.16s), CLI 11 passed (52.96s), concurrency 5 passed (41.54s), regeneration 2 passed (25.72s); compilation 39.17s. Additional explicit CLI oracle and raw/lifecycle assertions added afterward receive separate final verification.
- Core library suite: 33 passed, 1 existing maintenance assertion failed (112.59s; compile 12.66s) because the expected supported metadata version remained 2. Assertion updated to 3; targeted rerun recorded below. New reference-corruption and nested-null carry tests passed.

- Targeted maintenance assertion rerun: passed; compile 10.84s, runtime 8.14s. All 34 core cases now have passing evidence (33 in full run, corrected case in targeted rerun).
- Final `cargo test --locked --no-default-features --test interpretation -- --test-threads=1`: 3 passed; compile 11.41s, runtime 40.94s. Covers literal raw/analytical rows, reference snapshot membership, exact arrays/opaque values, lifecycle boundaries, normal-import Hoot unknown status and recovery. Every test operation uses a fresh 30-second Control.

- Explicit new CLI oracle test: passed; compile 10.15s, runtime 9.15s. Both raw and analytical SQL match the independent literal manifest.
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`: 47 passed; compile 27.92s, runtime 62.82s. New test operates Run through rendered egui frames for both comparisons, verifies visible local-reference status, exact integer inspector, SQL selection independence and failed-rerun previous-result retention.
- `cargo fmt --all -- --check` and `git diff --check`: passed (Git reports only configured LF/CRLF conversion notices).

- `cargo build --locked --features desktop`: passed in 23.22s.
- `powershell -NoProfile -File scripts/verify-interpretation.ps1`: passed, 7 CLI commands, maximum 1.456s, total script 9.224s. Final evidence: `target/interpretation-20261113-205413/operations.json`, `verification.json`, `comparison.sql`, `raw-comparison.sql`, and `library/`. Both eight-row manifests matched exactly. Each child process has a real 30-second termination deadline; no runtime default was raised.
- Initial verifier trials exposed the existing CLI option name (`--file`, corrected from `--sql-file`) and Windows PowerShell dictionary measurement behavior (measure numeric values explicitly). Both were corrected; final verifier passed. Earlier trial artifacts remain under target without being claimed as passing.
- Initial run: native smoke remained unperformed because the mandated computer-use runtime is unavailable in this session. The final execution checkbox intentionally remains open for this acceptance item; no screenshot, agent-operated native run, or human installed acceptance is claimed.

## Previous Auto Run Result (superseded by resumed verification)

Status: blocked at implementation verification. Required native Windows smoke cannot run: the computer-use skill and runtime guidance require node_repl with @oai/sky; neither tool-name nor description discovery exposes node_repl in this session. No native actions were attempted. Formal step-04 review has not run; do not treat implementation as accepted or done.

Implementation and automated verification are retained, staged and uncommitted. Parent read the full baseline diff, independently verified both expected-row manifests, corrected the README archive-format label, and confirmed formatting and staged whitespace checks. Matrix coverage passed through the three interpretation tests (rows, carry/filter, boundaries, isolation/multiplicity, snapshot, recovery, Hoot and query failures/limits), core reference/nested-null tests, CLI oracle and desktop query-state tests; native interaction remains a separate unmet acceptance item.

Resume with the prepared library and SQL under `target/interpretation-20261113-205413/` in a session providing computer-use, complete native discovery/comparison/exact-inspector verification, then run formal review. Existing library schema 1/2 and archive format 1 are intentionally unsupported by this increment; recovery guidance is documented. No user library was opened, migrated or replaced.

## Resumed native Windows verification, 2026-11-13

User explicitly resumed the blocked verification with the prepared library. The Windows computer-use runtime is available in this session. No implementation or automated tests were repeated.

- Launched `target/debug/hawk-scope.exe --library C:/Users/wtoth/Src/hawk-scope/target/interpretation-20261113-205413/library` on the development host; operated the native egui window using the computer-use skill.
- Field discovery passed: session B x details show the exact raw/analytical robot relations, field column, BIGINT type, origin columns and source ID. Both sessions visibly show Local reference (first segment).
- Ran the unchanged prepared `comparison.sql`: 8 rows, 14 columns, UI duration 0.90s. Inspected all rows across horizontal scrolling: equal-time order, x=42 carry through time 20 with origin time 10, reset segment 1 with null placement and cleared x, and independent S2 values/origins match the literal manifest.
- Exact inspector passed: row 1 x displays BIGINT / decimal-string and `9007199254740993` without rounding.
- Catalog session change and return to SQL retained the query, eight-row result and exact inspector, without a rerun. Editing SQL subsequently displayed SQL changed since this result.
- Ran unchanged `raw-comparison.sql`: 8 rows, 5 columns, UI duration 0.84s; all raw observations match the manifest, including equal timestamps and sparse nulls.
- Six screenshots retained under `target/interpretation-20261113-205413/native-smoke/`: field discovery, analytical boundaries, exact integer, origins, navigation retention, raw result. This is agent-operated development-host smoke, not human installed acceptance.

Formal Quick review completed with one high finding patched; reviewer reinspection reports no findings. Nothing deferred. Post-patch verification passed. The previous missing-runtime blocker is resolved.

### Post-review verification

- Native executable used for initial smoke: SHA-256 `788252771C51DE26F083329641ABBCD5C9221AF9B92D5F1BF22C1BC0D74B52A2`.
- Fixed reference eligibility to match the existing WPILog 1.0 analytical contract. The pinned reader also accepts newer headers for raw access, which must not create invalid reference evidence.
- `cargo test --locked --no-default-features --test interpretation -- --test-threads=1`: 4 passed; compile 12.64s, runtime 53.10s. Includes newer-version/reopen/subsequent-reference regression.
- First compile attempt could not replace the executable while the smoke app was open; closed the app and reran successfully. Initial log wrapper treated Cargo stderr as a PowerShell terminating error; corrected the evidence wrapper and restarted checks. Neither interrupted attempt is counted as passing.
- Post-patch adapter/recovery command passed: backup 5 (46.93s), CLI 12 (67.31s), concurrency 5 (44.99s), regeneration 2 (28.39s); compile 44.58s.
- Post-patch core library suite: 34 passed; compile 13.76s, runtime 122.95s.
- Post-patch desktop suite: 47 passed; compile 26.44s, runtime 70.59s.
- Reviewer reinspection of the guard and regression: no findings; original issue resolved, nothing deferred.
- Post-patch native build passed in 19.73s; bounded CLI verifier passed in 11.196s (7 operations, maximum 1.771s), evidence `target/interpretation-20261113-212209/`.
- Rebuilt native executable SHA-256: `434861CF2C64A72C92097A5E497BB338FD543B5C1599F52634C012A84C411B2F`. Reopened the originally requested `target/interpretation-20261113-205413/library`; local-reference status remained visible. Ran its unchanged comparison SQL: 8 rows / 14 columns / 0.90s, expected reset boundaries, carried values/origins and exact BIGINT inspector value `9007199254740993`. Screenshots `07-rebuilt-comparison.png` and `08-rebuilt-exact-inspector.png` supplement the original six. App left displaying the result.
- Formatting and final staged/unstaged whitespace checks passed. Total post-patch tests: 109 passed. Full command output/durations retained in `target/interpretation-20261113-205413/native-smoke/post-review-checks.log`; interpretation invocation is recorded above.

## Final result

Built. Native Windows agent-operated smoke and formal Quick review complete. One high review finding fixed and independently reinspected; no outstanding findings or deferrals. All execution checkboxes complete. Historical blocked notes above describe the earlier session only. This does not claim human installed acceptance.
