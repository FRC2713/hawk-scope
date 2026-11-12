---
title: 'Import Hoot runs and preserve replay boundaries'
type: feature
ticket: 3
created: '2026-11-11'
status: done
baseline_revision: 'f5d80479ad9d782ade207ac73cc51d7967b2c73a'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: true
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md']
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** The shared importer only accepts WPILog. Analysts need Hoot-only sessions, native multi-bus run membership, separate replay recordings and retained provenance without collapsing raw updates.

**Approach:** Add a pinned Hoot raw decoder to shared preparation/publication and expose Hoot file/run intake and explicit session create/attach through CLI and existing desktop import controls. A selected run directory explicitly establishes a run boundary; loose files require manual destination resolution with filename/time suggestions.

## Boundaries & Constraints

**Always:** Preserve supported update timestamps, types, exact values, duplicate multiplicity and source order using HootReader::updates plus schema. Preserve recording clocks and header time separately; grouping does not align clocks. Retain original bytes, folder/run/bus provenance, decoder identity and unsupported/recovered-record diagnostics. Reuse safe serialized publication, robot-scoped deduplication, additional-robot choices, cancellation and uncertain-commit recovery. Multi-bus files in one declared run share a recording; separate run imports remain separate recordings even when attached to one match session. Validate session ownership. Keep tests small and fast as explicitly requested; larger real-fixture acceptance and thorough review follow later.

**Never:** Use sparse exports as lossless raw observations, silently merge replays by match identity, infer native runs from arbitrary parent folders, alter timestamps for alignment, remove originals, change the sibling hoot-polars repository, or repeat the earlier large decoder/row-count investigation.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Hoot-only run | Explicit directory with two small bus logs | One recording in chosen/new session; both source bytes and run/bus provenance retained | Invalid files reported through shared outcomes |
| Replay boundary | Second declared run attached to same session | Separate recording and clocks; same session association | Reject session from another robot |
| Loose file | Ambiguous Hoot path | Explicit create/attach and evidence suggestions; no silent association | Unresolved choice publishes nothing |
| Raw observations | Duplicate/changed updates at same timestamp, typed values | Exact values/types/times/multiplicity/order in public raw query, including across batches and projection | Unsupported signals and recovered tails diagnosed |
| Duplicate/retry | Repeated source in same robot or additional robot | Existing duplicate and explicit additional-robot behavior preserved; no orphan successful recording | Preserve previously committed successes |

</intent-contract>

## Code Map

- `src/core/import.rs`: WPILog monolith combines decode with staging/hash, locking and transaction. Share publication and reuse flush_field/reconcile_commit; replace hardcoded format/clock/recording creation only as needed. Sequence each raw update, never deduplicate by timestamp.
- `src/core/storage.rs`, `src/core/mod.rs`: additive durable run/source/header/diagnostic records and session association; avoid breaking existing positional queries. runtime_info currently reports only one decoder.
- `src/cli.rs`: existing multi-file import and ImportOptions; expose explicit run-folder and destination choice, with structured evidence/results.
- `src/desktop.rs`, `src/desktop/import_ui.rs`: WPILog-only validation/picker; reuse dialogs, buttons, ComboBox and background job for Hoot and create/attach.
- `../hoot-polars`: committed revision 9e61d0695fd5b401fec48f2626d124a1d74bd984, MIT OR Apache-2.0, origin git@github.com:willtoth/hoot-polars.git. HootReader::with_options(bytes, DecodeOptions with Lenient tail), infer_schema(), updates(&schema); SignalInfo.original_type, raw values as BLOB. Header start is provenance, not alignment. Unconditional Polars dependency can make builds costly; prefer minimal vendoring of committed raw reader if needed, preserve notices/source identity.
- `tests/catalog.rs`, `tests/cli.rs`, `tests/real_fixtures.rs`: small fixture/public query patterns. Upstream synthetic-two-double.hoot is 127 bytes. Smallest real Q48 rio 00-19-51 is 81,920 bytes/6,551 updates. Existing fixture-inspection.md in epic architecture-local-catalog provides paths and handoff evidence if needed.
- `scripts/package_application.py`, `Cargo.toml`, `README.md`: package decoder license/notices and pin identity; document new import choices and raw completeness limits.

## Tasks & Acceptance

**Execution:**
- [x] `Cargo.toml`, decoder module and notices -- integrate pinned raw Hoot reader without requiring external executable.
- [x] `src/core/import.rs`, `src/core/storage.rs`, `src/core/mod.rs` -- implement shared decoding, explicit grouping/session association and durable provenance/diagnostics while preserving publication safety.
- [x] `src/cli.rs`, `src/desktop.rs`, `src/desktop/import_ui.rs` -- expose run/file imports and manual create/attach using shared rules.
- [x] `tests/catalog.rs`, `tests/cli.rs`, decoder/desktop unit tests -- exercise every matrix row with small fixtures and public observations; run one small named real Hoot through import/query against updates/schema.
- [x] `scripts/package_application.py`, `README.md` -- ship notices and document contracts, decoder identity and verification limits.

**Acceptance Criteria:**
- Given a Hoot-only intake in CLI or desktop, when explicit run/destination choices complete, then sources and fields are discoverable in the chosen session and reopened library with retained folder/bus identity.
- Given two runs for one match, when explicitly attached to one session, then public catalog/query results retain distinct recording IDs and unchanged recording timestamps.
- Given selected supported signals, when raw SQL projects imported observations across batch boundaries, then exact timestamps/types/values/multiplicity/order match the pinned reader; diagnostics accurately limit completeness.

## Implementation Notes

- Vendored only the raw Hoot reader from committed revision `9e61d0695fd5b401fec48f2626d124a1d74bd984` under `vendor/hoot-reader`; excluded Polars/CLI/facade helpers and upstream test modules, retained MIT/Apache licenses and third-party notices. No sibling repository edits or external executable required.
- Existing staging, hashing, writer lock, source transaction, appenders and uncertain-commit reconciliation now serve both formats. Hoot uses schema plus raw updates, preserving source sequence and BLOB values.
- Additive `catalog.source_provenance` stores explicit run directory/relative path, bus, header JSON and full schema diagnostic JSON. Existing catalog column positions remain unchanged. Runtime reports both decoders.
- `ImportSelection` requires explicit create/attach for Hoot. Session ownership is validated before publication. Only selected run directories share a recording; loose sources and subsequent declared runs get separate recordings. Session/recording rows are created only alongside a new committed source.
- CLI options: `--run-directory`, `--new-session`, `--session`. Desktop reuses dialogs and ComboBox controls, exposes More ? Import Hoot run, filename/header evidence, per-file errors and catalog refresh after partial success.
- New focused integration coverage lives in `tests/hoot.rs` rather than expanding `tests/catalog.rs`. Synthetic fixture generation is reproducible via `scripts/generate_hoot_test_fixture.py`; the 66,927-byte typed fixture has 8,211 observations to cross the existing 8,192-value appender boundary. Original upstream two-double fixture is 127 bytes. No private recording is copied into the repository.

## Plan Change Log

## Review Triage Log

### 2026-11-11 - Quick review pass
- verdicts: 2 findings - high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Partial-run retries allocated new recording/session IDs while skipping committed buses. Confirmed fresh Assignment IDs and duplicate early-return in the surrounding importer. Fixed by recovering matching committed content/provenance anchors before publication, including repaired files ordered before anchors; create/attach retry regression passes.
  - `[medium]` `[patch]` An earlier decode error hid later additional-robot choices in desktop run batches. Confirmed first-error selection and required_choice-only button gate. Fixed error prioritization and ownership aggregation while retaining all per-file outcomes and stop/indeterminate precedence; focused rendered regression passes.

## Design Notes

Full route because this cross-layer feature exceeds 100 changed lines. Current clean master contains preceding epic implementations and is not an obvious intent mismatch; metadata refresh succeeded. No matching story-specific run document found. User explicitly requests fast tests and larger review later; use quick review. Real Q5/Q48 files are flattened; constructed run layouts using real/synthetic bytes prove grouping behavior but must not be called intact native captures or authoritative replay fixtures. Defer large multi-million-row and intact-native/replay provenance acceptance to follow-up and report this limitation explicitly.

## Verification

Executed 2026-11-11:

- `cargo test --locked --no-default-features`: 26 passed, 2 private-fixture tests ignored (3 library, 11 catalog, 5 CLI, 5 concurrency, 2 Hoot). Includes new CLI explicit destination/run journey. Hoot tests finished in 13.57 seconds.
- `cargo test --locked --features desktop --lib`: 27 passed, including Hoot destination/evidence rendering and existing import controller behavior.
- `$env:HAWK_SCOPE_SMALL_HOOT='C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q48/MAREA_Q48_rio_2026-03-15_00-19-51.hoot'; cargo test --locked --test hoot small_real_hoot_matches_raw_reader -- --ignored --nocapture`: passed in 5.03 seconds against every raw supported update/field, retained original bytes, reopened library, header and diagnostic JSON. Input is 81,920 bytes; larger fixtures were not run.
- `typed_collisions_and_projection_cross_flush_boundary`: all eleven supported value families, exact values/types/timestamps, duplicates/changed collisions, timestamp regressions, source order and per-field public SQL projection across the flush boundary.
- `explicit_runs_replays_destinations_duplicates_and_cancellation`: two-bus declared run, separate replay recording attached to same session, ownership rejection, unresolved destination, duplicate and additional-robot imports, precommit cancellation, invalid source and retained prior successes.
- Formatting and whitespace checks passed. Remaining scope limits: no intact-native/replay capture acceptance, no large decoder sweep, no cross-platform package installation check, and no manual desktop interaction session. Constructed runs prove application grouping only. Hoot schema discovery itself is synchronous; cancellation resumes at the raw-update or preparation boundary.

Required commands:

- `cargo fmt --all -- --check` -- formatting passes.
- `cargo test --locked --no-default-features` -- small core/CLI/process tests pass; large preexisting private oracle stays ignored. New small real Hoot check runs explicitly if private and ignored by default; record its exact command here.
- `cargo test --locked --features desktop --lib` -- desktop import rendering/controller and shared library tests pass.
- `git diff --check` -- whitespace clean.

## Auto Run Result

User accepted completion and requested status `done` after the built report. Deferred broader review and verification limits below remain recorded; this status change does not claim additional testing.

Planning: ticket 2.3 resolved; predecessor story 2.2 continuity read. No code changes before baseline capture. Intact-native/replay provenance and large decoder sweeps are follow-up verification limitations under the user's fast-test instruction.

Implemented built-in raw Hoot imports with explicit run/session choices in core, CLI and desktop. Original bytes, folder/bus/header evidence and decoder diagnostics survive reopening; raw timestamps, values, types, multiplicity and sequence are preserved. Declared runs share recording identity and separate runs retain separate identities.

Files delivered:
- `Cargo.toml`, `Cargo.lock`, `vendor/hoot-reader/`: pinned raw reader and notices, with no Polars dependency or sibling edits.
- `src/core/import.rs`, `src/core/mod.rs`, `src/core/storage.rs`: shared decoding/publication, run recovery and provenance discovery.
- `src/cli.rs`, `src/desktop.rs`, `src/desktop/import_ui.rs`: explicit destination/run controls, per-file results and ownership choices.
- `tests/hoot.rs`, `tests/cli.rs`, `tests/fixtures/`, `scripts/generate_hoot_test_fixture.py`, `.gitignore`: small reproducible fixtures and public import/query regressions.
- `scripts/package_application.py`, `README.md`: packaged notices and documented contracts/limits.
- This plan: implementation, review and verification evidence.

Quick review: two medium patches applied, zero high/low patches, zero deferred findings, zero rejected findings. Follow-up review recommended because two medium issues were corrected. Specific remaining unverified risk: simultaneous partially completed run retries may interact with assignment recovery; the current focused retry regression is sequential. Broader review remains deferred as requested.

Post-patch verification: `cargo test --locked --no-default-features` passed 27 tests (3 library, 11 catalog, 5 CLI, 5 concurrency, 3 Hoot), with two private tests ignored by default. The named small private Hoot oracle was explicitly rerun and passed in 5.51 seconds. `cargo fmt --all -- --check` and both staged/unstaged whitespace checks passed. Matrix rows are covered by the passing Hoot grouping/raw tests, CLI journey and desktop ownership/control tests; the retry correction adds create/attach and repaired-first ordering coverage.

Final desktop verification: `cargo test --locked --features desktop --lib` passed all 28 tests in 5.87 seconds. Simple punctuation corrections in new UI labels and README navigation were included before this final check.

Residual limits: constructed directory layouts are not authoritative intact-native/replay captures; large-log sweeps, manual desktop interaction and cross-platform installed packages were not verified. Synchronous Hoot schema discovery delays cancellation until its next preparation/update checkpoint. No alignment is inferred. Finalization commits locally without pushing.
