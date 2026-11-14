---
title: 'Establish alignment from clock evidence'
type: 'feature'
ticket: 3
created: '2026-11-14'
status: 'built'
baseline_revision: '86bcc230d64be23aa56b5d47fceeeca3a2d3b2de'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 1
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/AGENTS.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md'
  - 'C:/Users/wtoth/Src/hawk-scope/docs/catalog-handoff.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Only the first WPILog has known local session placement; independently recorded telemetry cannot yet be safely compared on an established common clock.

**Approach:** Establish constant offsets from valid clock anchors, then unambiguous repeated state transitions. Persist evidence with interpretation metadata, compute session time in shared query views, expose reference choice and discovery through CLI/core, and show actual status and warnings in desktop.

## Boundaries & Constraints

**Always:** Preserve raw timestamps, exact values, source order, robot/session isolation and recording/reset identities. Keep interpretation and telemetry in the existing transaction snapshot. Use serialized writes and stale checks for explicit reference/recompute operations. Unknown evidence stays unknown. Preserve mappings and every source observation, including equal times. Backup and regeneration preserve interpretation associations. Existing master authorization is recorded in preceding 3.2 plan; initial tree is clean and index writable.

**Never:** Infer synchronization from file starts, filenames, Hoot headers alone, field-name similarity or recording membership; invent probabilistic confidence; silently bridge resets; add drift correction, correlation/manual candidates or previews (3.4), or charts. No large private-log scan.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Clock anchors | Multiple valid stable epoch-minus-source observations on paired segments | Correct signed offset; clock-anchor preference; actual measured residual | Invalid/jumping/contradictory anchors remain unknown |
| Repeated transitions | At least three genuine direction-matched edges with unique offset | Constant offset and method; initial state is not an edge | Insufficient, periodic ambiguous, inconsistent evidence remains unknown |
| Reference | WPILog or supported Hoot reference; explicit alternate choice | Zero relative offset for chosen reference segment, unknown measured absolute uncertainty; other placements recomputed atomically | Foreign/stale choice rejected |
| Continuity | Staggered sources, reset, unknown source, end of overlap | Cross-source values only inside established overlapping segment intervals; reset starts empty | No carry through unestablished boundary |
| Equal times | Same-source updates and simultaneous external observations | Same-source sequence preserved; no inferred external causality; ambiguous competing origins absent | No arbitrary UUID precedence |
| Recovery/snapshot | Held reader, recompute, regenerate, restore | Old reader stable; next reader and restored interpretation agree; raw unchanged | Corrupt relationships rejected |

</intent-contract>

## Code Map

- `src/core/query.rs::prepare_analytical_view`, `ANALYTICAL_COLUMNS`: existing ordered/segmented/carried SQL, lazy views inside Snapshot. Extend supported Hoot and metadata joins; add carried source/session-time provenance, including mapped aliases. Keep filters outside carry.
- `src/core/storage.rs`: schema 4, initialize/validate, session reference validator and discover source status. `src/core/import.rs:838`: atomic reference publication, currently first WPILog 1.0. Metadata includes Hoot SignalInfo and source provenance.
- `src/core/mappings.rs`: reuse serialized transactional mutation and revision patterns. Introduce `src/core/alignment.rs` for evidence, shared operations and validation.
- `src/core/backup.rs`, `src/core/import/regenerate.rs`, `src/core/maintenance.rs`: current archive 3/schema 4 compatibility gates and relationship validation; keep version changes consistent.
- `src/cli.rs`: shared command/discovery adapters. `src/desktop/model.rs` and `src/desktop/catalog.rs`: replace reference-only labels and blanket warnings; retain current controls and background loading.
- `tests/common/interpretation_fixture.rs`, `tests/interpretation.rs`, `tests/mappings.rs`, `tests/cli.rs`, `src/desktop/tests.rs`: tiny normal-import fixtures and rendered UI harnesses.

## Tasks & Acceptance

**Execution:**
- [x] `tests/common/alignment_fixture.rs`, `tests/fixtures/alignment-expected.json`, `tests/alignment.rs` -- create named paired fixtures and literal expected offsets, rows and provenance before query implementation. Include exact, one-microsecond disagreement, ambiguous cycles, valid-clock gating, reset and staggered overlap.
- [x] `src/core/alignment.rs`, `src/core/mod.rs` -- recognize explicit supported anchor/state evidence; estimate offsets; persist shared reference/evidence with atomic automatic recomputation on import and explicit stale-checked CLI operations.
- [x] `src/core/storage.rs`, `src/core/import.rs`, `src/core/backup.rs`, `src/core/import/regenerate.rs`, `src/core/maintenance.rs` -- integrate publication, compatibility and validation; record schema/archive policy before adding tables.
- [x] `src/core/query.rs`, `src/core/mappings.rs` -- extend analytical views and discovered provenance with safe cross-source carry and alias namespace validation, preserving local behavior and raw relations.
- [x] `src/cli.rs`, `src/desktop/model.rs`, `src/desktop/catalog.rs`, `tests/cli.rs`, `src/desktop/tests.rs` -- expose actual alignment, reference choice via CLI, same ordered SQL through both adapters and rendered status/warnings beside affected records.
- [x] `tests/alignment.rs`, `tests/backup.rs`, `tests/regeneration.rs` -- exercise all matrix rows, pinned query, raw invariance and restore/regeneration associations.
- [x] `docs/catalog-handoff.md`, `README.md` -- document evidence recognition, conservative acceptance limits, SQL discovery/provenance and CLI use; record thresholds and fixture evidence here.

**Acceptance Criteria:**
- Given named paired staggered/anchor/repeated-cycle fixtures, when imported and queried through CLI and rendered desktop, then exact expected offsets, methods, session times and origins appear, with explicit unknown for rejected evidence and raw observations unchanged.
- Given resets, source ends and simultaneous external observations, when ordered analytical SQL runs, then literal expected rows prove no value crosses unestablished continuity and no tie invents cross-source causality.
- Given alternative references and stale callers, when CLI changes the reference, then valid changes publish atomically, stale/foreign changes fail, and desktop refresh shows the committed status beside affected recordings.
- Given stored alignment and a held reader, when interpretation changes and the library is regenerated or restored, then the held query keeps its starting interpretation and subsequent/restored queries reproduce the committed expected rows.

## Implementation Notes

Implemented schema 5 / archive 4 compatibility policy in `docs/catalog-handoff.md`
before adding `alignment_settings` and `alignments`. These are ordinary application
tables included by existing archive enumeration. Settings retain the reference
segment; placements retain source/segment bounds, signed offset, method, residual,
unknown absolute uncertainty, warning and literal anchor/edge evidence. Explicit
reference/recompute uses the catalog snapshot ID as its stale revision and the
existing lifecycle/writer locks. Import recomputes within its publication transaction.

Added discovered `_hs_residual_us` and each generated/shared name's
`_origin_field_id`, `_origin_source_id`, `_origin_sequence`, `_origin_time_us`, and
`_origin_session_time_us`. Lateral observation selection preserves same-source
sequence and rejects tied competing external origins. External observations and
the event both lie inside established overlap; external observation time is strictly
earlier than the event. Supported Hoot 19 now contributes local analytical events
and may be a relative reference. Regeneration retains metadata associations.

The first periodic fixture run exposed an initial-state boundary incorrectly
eliminating alternative cycle offsets. Matching now excludes edges exactly at
the overlap's initial boundary, because an initial state cannot prove an edge.
Opposite directions at the same timestamp cannot establish transition alignment.
The corrected exact/ambiguous-transition fixture passes.

Existing interpretation SELECT-* width expectation intentionally changes from
17 to 24 columns (residual plus full observation provenance). Its Hoot expectation
intentionally changes from raw-only to supported source-local analytical events.
Neither change alters raw data or grants unsupported cross-source placement.

## Plan Change Log
### 2026-11-14 — Independent continuity metadata
The Quick review demonstrated non-reference segment-ID and bounds corruption accepted by validation. The initial persistence design stored only alignment placement and therefore could not validate this relationship without violating metadata-only startup. Add immutable-derived `catalog.source_segments` continuity metadata (source, segment, raw start/end) generated from source order in the same import/recompute transaction. Alignments reference the corresponding segment and must have exactly matching boundaries; startup and recovery validate this relationship without scanning telemetry. Include this table in schema 5/archive 4 requirements and backup/restore. Recompute replaces continuity records atomically from telemetry; interpretation changes must not invent segment boundaries. Validate missing, duplicate, foreign, non-reference nonexistent and widened/narrowed bounds. Query placement remains joined to validated continuity.

KEEP: preserve exact integer offsets and raw invariance; clock validity and contradictory-anchor gates; unique repeated-transition matching with cancellation and ambiguity rejection; supported Hoot relative reference; snapshot/stale behavior; strict external-time overlap carry and local tie order; full provenance and mapped aliases; CLI/rendered acceptance; regeneration/restore and compatibility policy. All existing passing tests remain and must pass. Do not add startup telemetry scans. Prior implementation is preserved in the review diff for these KEEP portions at `C:/Users/wtoth/AppData/Local/Temp/hawk-story-3-3-4098139e52ea46c3a1e24b8b1d38bfbb.diff`; re-derive the candidate against this amended design, retaining sound code from that diff as appropriate, excluding its older plan content.

## Review Triage Log
### 2026-11-14 — Review pass
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[bad_plan]` Non-reference alignment segment identities and bounds are not validated against independent source continuity metadata — verified the target segment can change to 99 or bounds can widen while all validator predicates pass. Query joins then silently lose placement or permit extra carry. Metadata-only startup prevents deriving actual boundaries there. Amend persistence design to retain source continuity boundaries independently and validate alignment references/bounds against them; preserve all passing behavior listed in the Plan Change Log.


### 2026-11-14 - Repair review pass
- verdicts: 1 finding - high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Adapter acceptance asserted only the first exact-anchor row, leaving repeated transitions, rejected evidence, staggered overlap and populated provenance core-only - verified both tests lacked these assertions. Added shared named fixtures and literal complete ordered rows/provenance to the existing CLI and rendered desktop journeys, plus the visible unknown-alignment warning. No production behavior or public surface changed. Both targeted tests passed (CLI 72.98s, desktop 54.76s execution).
## Design Notes

Review repair requirement: source continuity metadata is independent of mutable placement. Persist and validate source_segments as specified in Plan Change Log; include non-reference corruption regression. This supersedes the initial single-table boundary validation design.

Full route: estimated well over 100 lines across persistence, query, adapters and tests. High impact if alignment silently changes conclusions.

Conservative first implementation acceptance policy: require at least two valid epoch anchors per segment with zero spread in epoch-minus-source; require at least three genuine matching state transitions and a unique zero-residual constant offset. Zero microseconds is an acceptance tolerance, not a claim of absolute clock accuracy. Store measured residual separately from unknown absolute uncertainty. One-microsecond disagreement must reject rather than round away. Paired Q5 rio/canivore recorded transition evidence supports this strict zero-residual case; no nonzero real WPILog-to-Hoot accuracy is claimed. Unequal-cycle and periodic-ambiguity synthetic fixtures validate uniqueness. Record actual fixture outcomes before claiming established alignment.

Recognize WPILog `/SystemStats/EpochTimeMicros` int64 only with preceding valid `/SystemStats/SystemTimeValid` boolean in source order. Clock discontinuities/contradictory valid anchors block unsafe placement, not a transition fallback that conceals contradiction. Recognize `/DriverStation/Enabled` boolean and exact supported Hoot RobotEnable metadata; current Phoenix decoder emits Enabled/Disabled strings, not historical boolean export. Initial state does not count as an edge. Preserve reset-local evidence. A reference segment is relative identity only, not measured synchronization.

Cross-source carry may use strictly earlier aligned observations within overlapping established segment intervals only; own-source ties follow source sequence. Competing mapped observations with indistinguishable latest external times remain absent. Provenance includes source, field, sequence, raw and aligned observation times. Unknown sources keep local independent interpretation. Sessions never merge.

Historical Q5 transitions: `_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/fixture-evidence/q5-hoot-enable.json`; first false is initial state. Historical WPILog inspection has only first/last enabled values and cannot prove paired WPILog-to-Hoot offsets. Header dates disagree in some captures, so never use them alone.

## Verification

Implementation verification log: `target/alignment-verification.log` (local,
untracked). Initial `cargo check --locked --no-default-features` passed in 78s.
The first focused test run passed clock-anchor/reference/snapshot assertions and
failed periodic ambiguity; the correction above resolved it. The second run
passed 3 alignment tests in 76.34s, including interval/tie/reset, regeneration and
restore assertions; interpretation found the obsolete column-count assertion.
After that assertion update, the expanded alignment suite passed 4 tests in
89.41s, including Hoot reference identity. Final sequential checks are recorded
below when complete. All fixture imports and queries use fresh 30-second Controls;
CLI acceptance invokes `--timeout-seconds 30`. No private logs were scanned.

- `cargo test --locked --no-default-features --test alignment --test interpretation --test mappings -- --test-threads=1`: passed 11 tests, 284.97s including compilation (4 alignment / 89.41s, 4 interpretation / 76.62s, 3 mappings / 70.44s).
- The combined CLI/backup/regeneration command passed all 5 backup tests (65.82s)
  and 13 existing CLI tests, then failed the new alignment discovery assertion.
  The SQL parser reserves `settings`; changing that discovery alias to `cfg`
  fixed the failure. `cargo test --locked --no-default-features --test cli cli_alignment_discovery_reference_and_stale_request -- --test-threads=1 --nocapture`
  then passed (24.45s compile, 14.63s test). Passing unrelated CLI/backup evidence
  was reused rather than rerun.
- `cargo test --locked --no-default-features --test regeneration -- --test-threads=1`:
  passed 2 tests, 52.70s including compilation (41.27s test execution).
- `cargo test --locked --no-default-features --lib -- --test-threads=1`: 35 passed
  and one obsolete maintenance assertion expected schema 4 rather than 5 (160.03s
  execution). Updating that expectation and rerunning
  `cargo test --locked --no-default-features --lib core::maintenance::runtime_tests::unsupported_and_malformed_schema_refuse_before_mutation -- --test-threads=1`
  passed (21.44s total / 9.13s test). The remaining 35 passing tests were reused.
- Final targeted alignment reruns passed after adding cancellation checks and
  offset deduplication to transition matching, plus explicit populated source/field
  and alias provenance assertions: `cargo test --locked --no-default-features --test alignment transitions_require_real_edges_and_unique_offset -- --test-threads=1`
  (44.44s total / 19.98s test), and `cargo test --locked --no-default-features --test alignment overlap_reset_equal_times_and_competing_mapped_origins -- --test-threads=1`
  (43.35s total / 41.82s test).
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`:
  passed all 50 tests, 152.27s including compilation / 121.67s execution. Includes
  rendered alignment status, ordered SQL, alternate-reference refresh and existing
  rendered interpretation/shared-name journeys.
- `cargo build --locked --features desktop`: passed, 24.48s.
- Final `cargo fmt --all -- --check`: passed, 0.90s.
- `git diff --check`: passed; only normal LF/CRLF informational warnings.

All 118 distinct tests across the planned suites have passing evidence, including
the corrected targeted reruns. No deferred implementation item remains. Evidence
is bounded Windows development/automated rendered acceptance, not human installed
acceptance or large-log performance validation.

Run sequentially; tiny import/query operations use fresh 30-second Controls/CLI deadlines, compilation outside those deadlines. Record actual commands, durations and outputs; reuse passing evidence unless affected by edits.

- `cargo fmt --all -- --check`
- `cargo test --locked --no-default-features --test alignment --test interpretation --test mappings -- --test-threads=1`
- `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1`
- `cargo test --locked --no-default-features --lib -- --test-threads=1`
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`
- `cargo build --locked --features desktop`
- `git diff --check`

Rendered desktop interaction is automated UI acceptance; no human installed acceptance is claimed (3.7). Do not substitute internal helper tests for CLI/rendered status and query acceptance.

### 2026-11-14 - Independent continuity repair verification

Restored the sound implementation from the preserved review diff, excluding its
older plan. Added independent `catalog.source_segments` metadata, generated from
source order and replaced atomically during import/recompute. Placement validation
requires exact source/segment/boundary matches, complete one-to-one associations,
valid source ownership, nonnegative contiguous segment IDs, and continuity for
supported sources with observations. Query placement joins those continuity rows
and exact bounds. Schema 5/archive 4 require and preserve the table; regeneration
retains its associations.

Expanded the corruption regression to reject missing, duplicate, foreign,
nonexistent and widened/narrowed continuity/placement relationships, including
non-reference placements. An explicit no-startup-scan assertion drops the telemetry
relation after populating continuity and successfully opens both readonly and
writable connections. Recovery tests compare continuity rows before regeneration
and after restore; archive validation rejects a missing continuity table.

Sequential Windows verification (local logs `target/alignment-repair-*.log`):

- `cargo test --locked --no-default-features --test alignment --test interpretation --test mappings -- --test-threads=1`: 11 passed; compile 41.95s; alignment 109.70s, interpretation 87.43s, mappings 79.06s.
- `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1`: 21 passed; 291.25s total; backup 72.37s, CLI 131.36s, regeneration 45.82s.
- `cargo test --locked --no-default-features --lib -- --test-threads=1`: 35 passed; one old manually constructed payload fixture omitted session/continuity metadata and was correctly rejected. Updated that fixture to publish its session and invoke normal recomputation. Targeted `core::query::tests::analytical_carry_preserves_nested_null_payloads` rerun passed (11.00s compile, 3.72s test); the other 35 passing results are retained. The full initial command took 211.38s (199.27s tests).
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`: all 50 passed, 155.97s total / 139.49s tests, including rendered alignment and ordered SQL.
- `cargo build --locked --features desktop`: passed, 16.65s.
- `cargo fmt --all -- --check`: passed, 0.90s.
- `git diff --check`: the first run flagged pre-existing trailing blank lines in this amended plan. Trimmed them while adding this verification record; final check passed.

All 118 distinct planned tests have passing evidence after the continuity repair.
No implementation item is deferred. Evidence remains bounded automated Windows
acceptance; no human installed acceptance or large-log performance claim is added.

## Auto Run Result

Status: built. Implemented constant-offset alignment from validated clock anchors and unique repeated transitions, explicit reference selection, reset/overlap-safe analytical carry with full provenance, and actual CLI/desktop status. Raw observations remain unchanged.

Files changed:
- `src/core/alignment.rs`, `src/core/mod.rs`: shared evidence recognition, transactional recomputation/reference changes, independent continuity and relationship validation.
- `src/core/storage.rs`, `src/core/import.rs`: schema 5 continuity/alignment tables, discovery and atomic import publication.
- `src/core/query.rs`, `src/core/mappings.rs`: snapshot-bound aligned views, bounded carry and discovered field/alias origins.
- `src/core/backup.rs`, `src/core/import/regenerate.rs`, `src/core/maintenance.rs`: archive 4 compatibility, continuity recovery validation and version checks.
- `src/cli.rs`: discovery and stale-checked alignment/reference operations.
- `src/desktop/model.rs`, `src/desktop/catalog.rs`, `src/desktop/signal_ui.rs`: actual source alignment status/warnings and provenance details.
- `tests/alignment.rs`, `tests/common/alignment_fixture.rs`, `tests/common/mod.rs`, `tests/fixtures/alignment-expected.json`: named tiny paired fixtures, literal oracles, reset/tie/ambiguity/reference/recovery coverage.
- `tests/cli.rs`, `src/desktop/tests.rs`, `tests/interpretation.rs`: complete ordered adapter results and provenance, rendered warnings, existing compatibility expectations.
- `README.md`, `docs/catalog-handoff.md`: evidence policy, commands, provenance and recovery limitations.
- This plan: implementation, review decisions and verification evidence.

Review: first Quick pass found one medium persistence-design gap, resolved through one bad-plan repair with independent source continuity metadata. Second Quick pass found one medium adapter-verification gap, patched by extending existing tests only. The second reviewer reinspected the patch and confirmed the finding resolved, with no defect introduced. No rejected or deferred findings. Current pass patch counts: high 0, medium 1, low 0. Follow-up review recommendation: false; no remaining unverified review finding identified.

Parent inspected the baseline diff, continuity repair and test-only patch, and ran the complete final verification sequentially. Every command passed without failures in this final run; log: `target/story-3-3-final-verification.log`.

| Command | Final result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed, 1.04s |
| `cargo test --locked --no-default-features --test alignment --test interpretation --test mappings -- --test-threads=1` | 11 passed, 304.27s including compilation |
| `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1` | 21 passed, 322.29s including compilation |
| `cargo test --locked --no-default-features --lib -- --test-threads=1` | 36 passed, 197.92s |
| `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1` | 50 passed, 182.92s |
| `cargo build --locked --features desktop` | Passed, 12.88s |
| `git diff --check` | Passed, 0.10s |

Matrix audit: clock anchors/reference/snapshot/raw invariance are covered by `anchors_exact_rejected_and_reference_snapshot`; repeated edges/ambiguity by `transitions_require_real_edges_and_unique_offset`; continuity/ties/mapped origins/recovery by `overlap_reset_equal_times_and_competing_mapped_origins`; Hoot reference by `supported_hoot_reference_has_only_relative_identity`; corrupt relationships and metadata-only startup by `corruption_of_alignment_associations_is_rejected`. Both adapter tests run all four literal anchor/rejected/overlap/transition scenarios with full origin columns; desktop asserts the visible unknown warning. All these tests ran and passed in the final 118-test run.

Limits: strict zero-residual acceptance deliberately leaves disagreeing evidence unknown; absolute clock uncertainty remains unknown. Schema 5/archive 4 reject older formats and require original-log recovery with a compatible application. Verification is bounded Windows automated acceptance, not a claim of large-log performance, real mixed-capture timing accuracy, or human installed acceptance (3.7). Reviewed changes are committed locally; no push.
