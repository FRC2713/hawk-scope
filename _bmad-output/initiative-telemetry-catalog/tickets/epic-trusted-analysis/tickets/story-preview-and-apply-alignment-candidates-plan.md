---
title: 'Preview and apply alignment candidates'
type: 'feature'
ticket: 4
created: '2026-11-14'
status: 'built'
baseline_revision: '01f60c5cdffeb45f935452a1fdc2908eae7937bc'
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
  - 'C:/Users/wtoth/Src/hawk-scope/docs/catalog-handoff.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Analysts cannot preview and explicitly accept correlation or manual corrections to existing segment alignment.

**Approach:** Generate a self-contained offline before/after HTML candidate through shared core/CLI, bind its exact interpretation and source inputs, and apply only the explicitly identified reviewed candidate atomically.

## Boundaries & Constraints

**Always:** Preserve raw timestamps, source order, robot/session isolation, independent source segment boundaries and starting query snapshots. Preview writes only the requested external artifact, never catalog metadata. Explicit application retains unknown measured uncertainty; correlation score is similarity, not confidence. Use existing locks, transactions, limits and cancellation. Keep desktop status/warnings accurate. Carry forward story 3.3's independent continuity metadata, strict auto-evidence rules, exact provenance, recovery associations and bounded sequential Windows verification. Master branch is the established epic lane, initially clean and index writable.

**Never:** Add drift, cross-session timeline merging, implicit signal identity, desktop correction editor, network-dependent report resources or automatic application. Manual/correlation placement cannot grant cross-source carry or new continuity. Never silently regenerate an altered candidate at apply.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Preview | Manual offset/event or unique shared-signal correlation | Offline before/after overlays and tables, exact candidate identity, unchanged metadata/raw rows | Invalid scope/types/inputs fail without writes |
| Apply | Exact artifact and explicitly supplied digest, unchanged library | Only selected segment placement changes; next query sees exact offset; held reader stays unchanged | Tampered/malformed/wrong-library/digest rejected |
| Stale | Import, mapping edit, reference/recompute or previous apply after preview | Prior alignment remains intact | Explicit stale error; regenerate preview |
| Continuity | Overlapping manual/correlation placements and reset segments | Session times update, measured uncertainty/residual unknown, source-local carry only | Never bridge unestablished continuity |
| Correlation | Unique varying numeric signals versus periodic/flat/insufficient/nonfinite/incompatible data | Unique bounded lag candidate with similarity evidence or explicit rejection | Ambiguity/invalid range/overflow/cancel safely rejected |
| Persistence | Ordinary new-source import, explicit recompute/reference change, regeneration/restore | Preserve correction when original segment bounds/reference remain unchanged; explicit recompute/reference change clears corrections; recovery retains accepted placement | Invalid associations rejected atomically |

</intent-contract>

## Code Map

- `src/core/alignment.rs::recompute`, `Library::establish_alignment`, `validate`: reuse serialized write transaction and revision checks; existing recompute deletes placements. Extend methods/validation without changing automatic thresholds. Preserve valid applied corrections on import only; explicit recompute resets them.
- `src/core/query.rs::Library::snapshot`, `Snapshot::execute`, `prepare_analytical_view`: one starting snapshot for candidate inputs. Expose narrowly scoped crate-private connection access if necessary. Gate both endpoints of external carry by established automatic/reference methods; all placements still compute session time.
- `src/core/storage.rs`: library UUID/revision, source hashes/decoder metadata, field/mapping ownership and alignments; existing evidence_json supports applied candidate evidence without new tables. Discovery already returns alignment details.
- `src/cli.rs::Alignment`, `read_text`: retain existing CLI syntax; add preview/apply commands with JSON envelopes and bounded artifact IO.
- `src/desktop/model.rs`: method CASE needs manual/correlation labels and warning even with offset. Existing catalog UI is sufficient.
- `src/core/backup.rs`, `src/core/import/regenerate.rs`, `src/core/import.rs`: recovery retains alignment tables; publication calls recompute. Preserve accepted correction safely on ordinary import.
- `tests/common/alignment_fixture.rs`, `tests/common/interpretation_fixture.rs`, `tests/alignment.rs`, `tests/cli.rs`, `src/desktop/tests.rs`: reuse tiny normal-import fixture and adapter harnesses.

## Tasks & Acceptance

**Execution:**
- [x] `tests/common/alignment_fixture.rs`, `tests/alignment_candidates.rs` -- create tiny numeric paired fixtures and literal expected offsets/session rows before implementing candidate logic; cover matrix cases.
- [x] `src/core/alignment_candidates.rs`, `src/core/mod.rs` -- shared typed manual offset/event and bounded correlation preview, canonical payload digest, offline escaped HTML/SVG/table renderer, strict exact-candidate transactional apply.
- [x] `src/core/alignment.rs`, `src/core/query.rs`, `src/core/import.rs` -- validate candidate methods, preserve imports versus explicit reset semantics, keep manual/correlation source-local continuity and old query snapshots.
- [x] `src/cli.rs`, `src/desktop/model.rs`, `tests/cli.rs`, `src/desktop/tests.rs` -- expose CLI preview/apply and actual desktop method/warning; test exact post-apply rows through adapters.
- [x] `tests/alignment_candidates.rs`, `tests/alignment.rs` -- test stale/tamper/failure/cancellation, raw invariance, reset/carry safety, import preservation and recovery.
- [x] `README.md`, `docs/catalog-handoff.md` -- document commands, artifact identity, correlation limits, confidence/continuity distinction and persistence/reset behavior. Record compatibility policy before changing accepted durable method semantics.

**Acceptance Criteria:**
- Given tiny paired numeric sources, when CLI previews manual offset, manual event and unique correlation candidates and an offline browser opens a report, then before/after overlays and exact table values identify the sources and proposed offset while library revision, metadata and raw rows remain unchanged.
- Given a reviewed candidate, when CLI applies its explicit digest, then ordered subsequent SQL returns literal expected session times and method with unknown uncertainty, a held query retains its starting rows, and the desktop displays the actual method/warning.
- Given stale, edited, wrong-library or invalid candidates, when CLI/core attempts apply, then it returns an actionable error and prior alignment remains byte-for-byte equivalent.
- Given reset/overlap fixtures, when accepted manual/correlation placements are queried, then provenance and literal rows prove no external carry or reset crossing was introduced.
- Given accepted placement, when ordinary imports or regeneration/restore run, then valid placement survives; explicit recompute/reference change removes it atomically and subsequent queries reflect the new interpretation.

## Implementation Notes

Implemented external canonical HTML candidates with SHA-256 identity, library revision and complete catalog metadata fingerprint. Manual offset/event uses explicit numeric field observations; correlation additionally requires an existing equivalent-field mapping. Pearson scores exact timestamp pairs without interpolation: at least four pairs and half the smaller series, at most 4096 samples per segment and 1001 lags; tied maxima within 1e-9 reject. Similarity never becomes measured timing uncertainty or residual.

Apply checks canonical HTML and explicit digest, library/revision/fingerprint and reconstructed inputs in the existing serialized transaction, then updates only the reviewed segment. Manual/correlation methods cannot grant external carry. Ordinary imports preserve accepted placement with unchanged target bounds/reference; explicit recompute/reference clears it. Schema/archive remain 5/4 with documented older-version rejection of new methods. Recovery validates accepted associations without telemetry scans.

Targeted implementation tests passed: four candidate tests (119.02s), CLI candidate journey (44.81s), rendered desktop candidate journey (38.88s). The final suite includes additional stale mutation assertions added after that run. The first implementation test exposed unavailable DuckDB JSON extension usage; Rust value encoding replaced it. A recovery fixture initially used an invalid backup destination inside the library; corrected to a separate temporary root.

Parent opened target/alignment-candidate-review.html through a local file URL in Zen Browser: before/after overlays, unsynchronized-before warning, unknown current times and exact proposed 10–60 us rows were visible. Visual inspection prompted plain method labels, omission of absent similarity statistics, and collapsed source/metadata details; these rendering changes receive final verification below.

## Plan Change Log

## Review Triage Log
### 2026-11-14 — Quick review
- verdicts: 1 finding — high 0, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Finite extreme samples can overflow Pearson variance and yield an accepted zero score — verified four target values [-1e200, 0, 1e200, 2e200] against reference [-1, 0, 1, 2] produce infinite xx and finite xy; old guard accepted finite zero. Added finite intermediate/denominator checks and exact four-sample single-lag regression. Targeted regression passed (11.39s). Reviewer reinspected the patch and returned no findings. Final full verification follows.

## Design Notes

Full route exceeds 100 lines across core, adapters and recovery tests. No product intent gap found; mechanical encoding and conservative numerical limits are implementation decisions.

External HTML contains canonical candidate JSON as escaped nonexecuting data, inline SVG overlays plus tables, labels/units and source/segment attribution, raw/current/proposed time, method/evidence/warnings and digest. No scripts or remote assets required. Apply takes artifact and explicit SHA-256 digest; payload binds library UUID/revision, full relevant source membership/hashes/decoders, segment bounds/reference, field/mapping interpretation, scoring inputs and exact proposed offset. Verify these under writer lock and transaction, including overflow and ownership, before updating exactly one alignment. Limit artifact/input sizes and reject unknown/malformed payload fields. A digest provides exact artifact selection/integrity, not authentication.

Manual event offset uses checked reference session event time minus target raw event time. Correlation uses explicit compatible numeric source/segment/field inputs and bounded lag range/step; require sufficient varying finite overlap samples and reject tied best offsets. Document actual scoring, overlap thresholds and caps; never infer equivalence from names. Store similarity separately from unknown timing residual/uncertainty. Keep preview samples and scoring evidence in the report. All selection remains explicit SQL/data identifiers; no hidden global scope.

Accepted candidate methods remain in existing alignments/evidence_json; no new durable table is needed. Cross-source carry requires BOTH endpoints use source_reference/clock_anchor/state_transitions. Ordinary import preserves accepted correction only if immutable target bounds and reference source/segment/bounds/placement are unchanged; explicit reference/recompute intentionally clears corrections. Do not preserve a stale correction by silently rebasing. Regeneration and backup preserve associations.

## Verification

Run sequentially on Windows; each tiny import/query uses a fresh 30-second Control/CLI timeout, compilation outside that deadline. Record durations and concrete results. Prefer small focused tests; no private logs.

- `cargo fmt --all -- --check`
- `cargo test --locked --no-default-features --test alignment_candidates --test alignment --test interpretation --test mappings -- --test-threads=1`
- `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1`
- `cargo test --locked --no-default-features --lib -- --test-threads=1`
- `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1`
- `cargo build --locked --features desktop`
- `git diff --check`

Open one generated report in an offline browser (no external resource dependencies), inspect rendered before/after plots, exact tables, labels, warnings and identity; record artifact path and observed evidence. A persistent tiny report fixture under target is suitable. Automated rendered desktop tests verify status; human installed acceptance remains story 3.7.

### Parent verification — 2026-11-14

All 124 distinct planned tests passed, sequentially on Windows. Durations below are reported test execution times, plus compilation where shown.

- Formatting: `cargo fmt --all -- --check` passed.
- Alignment/candidate/interpretation/mapping command: 15 passed (4 alignment 124.08s, 4 candidates 142.79s, 4 interpretation 95.85s, 3 mappings 86.65s; compile 55.68s).
- CLI/backup/regeneration command: 22 passed (15 CLI 252.37s, 5 backup 81.40s, 2 regeneration 49.27s; compile 46.61s).
- Core library command: 36 passed, 205.84s; compile 16.48s.
- Desktop command: 51 passed, 228.32s; compile 14.56s.
- Desktop build: passed, 23.69s.
- `git diff --check`: passed.
- After the report wording correction, `cargo test --locked --no-default-features --test alignment_candidates preview_apply_exact_rows_and_snapshot -- --test-threads=1`: passed, 73.47s; compile 20.56s. CLI and desktop suites above also ran against the corrected renderer.
- Final report reloaded from a local file URL in Zen: readable plain method/uncertainty wording, collapsed source details, visible 10–160 us before and 10–60 us after axes and overlaid traces. No remote resources or scripts exist; CSP denies network resources. This is agent-operated visual acceptance, not human installed acceptance.

Matrix audit: preview/apply/stale/persistence covered by preview_apply_exact_rows_and_snapshot plus CLI candidate journey; failures/cancellation/wrong library by invalid_stale_cancelled_and_wrong_library_are_atomic; rejected correlation by correlation_rejects_periodic_flat_insufficient_and_nonfinite_samples; continuity by corrected_reset_segment_keeps_empty_local_history and both-direction external-origin absence in the lifecycle test. All ran and passed. Rendered desktop verifies all three accepted methods, warning and complete ordered session-time rows. No matrix row lacks executed coverage.

## Auto Run Result

Status: built. Implemented manual offset/event and bounded correlation candidates through shared core and CLI, offline before/after HTML with exact tables, explicit digest-checked application, source/interpretation binding, stale rejection and source-local carry. Raw observations and reset boundaries remain unchanged. Desktop shows accepted methods and warnings; import and recovery preserve valid corrections.

Files changed:
- `src/core/alignment_candidates.rs`: typed request, pinned preview, canonical HTML/digest, bounded Pearson scoring, transactional apply and accepted association/preservation logic.
- `src/core/alignment.rs`: recognize and validate accepted candidate methods.
- `src/core/query.rs`: share the pinned connection internally and require automatic evidence on both ends of external carry.
- `src/core/import.rs`: retain valid accepted corrections during ordinary import.
- `src/core/mod.rs`: expose candidate API.
- `src/cli.rs`: bounded request/artifact IO and preview/apply commands.
- `src/desktop/model.rs`: accepted method labels and visible warnings.
- `tests/alignment_candidates.rs`: literal rows, snapshot/raw invariance, stale/failure/cancellation, continuity, correlation rejection and recovery; numerical overflow regression.
- `tests/common/alignment_fixture.rs`: tiny paired numeric fixtures and adapter requests.
- `tests/cli.rs`, `src/desktop/tests.rs`: actual adapter acceptance for all three methods and exact results.
- `README.md`, `docs/catalog-handoff.md`: commands, limits, persistence and compatibility.
- This plan: intent, implementation, review and verification record.

Review: one medium finding patched (Pearson intermediate overflow), no deferred or rejected findings. Patch counts: high 0, medium 1, low 0. Reviewer reinspected and reported no remaining findings. Follow-up review recommendation: false; no remaining unverified review risk was identified.

Parent inspected the complete baseline diff and patch. Final sequential verification after the patch passed without failures. Local log: `target/story-3-4-final-verification.log`.

| Command | Final result, including compilation |
| --- | --- |
| `cargo fmt --all -- --check` | Passed, 1.17s |
| `cargo test --locked --no-default-features --test alignment_candidates --test alignment --test interpretation --test mappings -- --test-threads=1` | 16 passed, 489.45s |
| `cargo test --locked --no-default-features --test cli --test backup --test regeneration -- --test-threads=1` | 22 passed, 399.91s |
| `cargo test --locked --no-default-features --lib -- --test-threads=1` | 36 passed, 216.54s |
| `cargo test --locked --features desktop --lib desktop:: -- --test-threads=1` | 51 passed, 241.01s |
| `cargo build --locked --features desktop` | Passed, 14.73s |
| `git diff --check` | Passed |

All 125 distinct tests passed in this final run. The matrix audit above remains satisfied; the added overflow test verifies finite-input arithmetic overflow rejection. Offline browser inspection verified both overlays, exact table, warnings, plain labels, collapsed details and axes; the numerical patch did not change rendering.

Limits: candidates currently select numeric fields and at most 4096 observations per segment; correlation requires explicit equivalent mapping, exact timestamp matches and at most 1001 lags. These are bounded candidate generation policies, not real mixed-capture timing accuracy or performance claims. Measured timing uncertainty remains unknown and accepted candidates do not establish external carry. Schema/archive layout remains 5/4; older applications reject the added methods. Evidence is automated Windows plus agent-operated offline visual acceptance; human installed acceptance remains story 3.7. No implementation items are deferred. Commit locally, no push.
