---
title: 'Find practice sessions and locate managed data'
type: feature
ticket: 6
created: '2026-11-11'
status: done
baseline_revision: '08f4bf8053246a1f633a154c7957a77300747a8e'
route: full
route_source: auto
risk: medium
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md']
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** Catalog discovery lacks practice names/tags editing and search, full contributing-source provenance, and total managed storage/folder recovery.

**Approach:** Extend the shared core, existing compact Catalog inspector and headless CLI with durable practice metadata, consistent discovery and managed-library visibility.

## Boundaries & Constraints

**Always:** Preserve robot/session/recording/source identities, retained bytes, hashes and provenance. Use shared offline mutation/search rules, atomic sequence changes and existing publication locks. Keep fixed Catalog/SQL and ordinary egui controls; perform filesystem and mutation work off the UI thread. Keep small deterministic tests.

**Never:** Permit competition metadata editing, silently merge robots, change import grouping or query authority, edit ticket entries, mark this plan done, or invoke tickets.py mark. The orchestrator owns completion. No human-only external actions are required.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Practice edit | Imported practice name/tags | Reopen and search finds same identity, sources, fields and provenance | Invalid input retains editor draft and reports validation |
| Protected identity | Competition or wrong robot/session | No mutation; distinct robots remain distinct | Shared structured rejection; no competition editor |
| Discovery | Robot/event/match/practice search and source details | Desktop and CLI expose matching sessions, source-bound fields and run provenance | Missing/failed load never becomes empty success |
| Managed usage | Library with originals and other managed files | Actual canonical path and total managed bytes, cancellable bounded traversal | Access failures reported; links cannot escape or loop |
| Folder recovery | System opener fails then succeeds | Actual path remains copyable and Retry works | Explain opener failure without claiming missing data |

</intent-contract>

## Code Map

- `src/core/storage.rs`: Library::open canonicalizes root; initialize owns application DDL; create_robot illustrates lifecycle/writer locks, transactions and sequence. sessions has name/modified_sequence but no tags. discover exposes entities/provenance; recordings currently reject robot filter.
- `src/core/import.rs`: positional sessions insert must remain compatible with schema changes. Preserve importer and publication semantics.
- `src/core/query.rs`: snapshots use library modified_sequence and stable joins; metadata updates must increment sequences atomically.
- `src/desktop/model.rs`: Catalog::load uses one snapshot and rejects truncation. Session::title strips .wpilog, which must not alter explicit user names. matching_sessions needs shared search semantics and tags; load source provenance.
- `src/desktop/catalog.rs`: tree/adjacent inspector/source copying/field table already exist; add practice editor and missing run provenance disclosure.
- `src/desktop.rs`: Job background work, reload_pending, stable select_session; current Mutation error routing belongs to import, so practice operations need independent local status. Library details has Copy and original-byte sum, not total or opener.
- `src/cli.rs`, `tests/catalog.rs`, `tests/cli.rs`, `tests/common`, `src/desktop/tests.rs`: shared JSON envelopes, short fixtures, real process CLI and rendered egui input/job harnesses.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/storage.rs` and adjacent core module as useful -- implement durable normalized tags/practice update with validation, ownership guard and atomic sequence updates; support existing catalogs safely, including discovery-only reopen. Extend shared discovery/search and managed-size traversal.
- [x] `src/desktop/model.rs`, `src/desktop/catalog.rs`, `src/desktop.rs` -- add practice editing with retained error drafts, tags search, complete provenance, async total measurement and platform folder open/copy/retry. Preserve stable selection and refreshed edit state.
- [x] `src/cli.rs`, `README.md` -- expose/document same practice mutation, search, provenance and storage information through existing structured contracts.
- [x] `tests/catalog.rs`, `tests/cli.rs`, `src/desktop/tests.rs` and focused helper tests -- cover every matrix row, actual rendered save/search/reopen and clipboard/retry actions, actual CLI processes, protected edits, traversal cancellation/error/link boundaries and unchanged provenance/raw observations.

**Acceptance Criteria:**
- Given imported practice and competition data, when an analyst renames/tags practice through desktop and reopens/searches it through desktop and CLI, then its identity, contributing source provenance and exact fields remain unchanged and competition editing is unavailable/rejected.
- Given similarly named data belonging to different robots, when browsing/searching robots, events, matches and practices, then results remain robot-distinct and field/source/run details are inspectable on both surfaces.
- Given managed originals plus other library files, when opening Library details or CLI storage information, then total managed size and the actual library path are shown; after injected folder-open failure the desktop Copy action yields that path and Retry attempts opening again.

## Implementation Notes

Added additive practice_metadata and shared update/search/storage operations; legacy reads detect metadata without migration writes. Desktop has separate save/draft jobs, complete source disclosures and storage/folder controls. CLI adds practice/search/storage and robot-filtered recordings. Independent verification: 62 core/CLI tests passed (2 existing private-fixture ignores), 40 desktop tests passed, formatting/whitespace passed. Full staged diff inspected. Matrix coverage: practice_metadata_preserves_identity_observations_and_provenance and rendered_practice_edit_validation_save_search_and_reopen cover edits and protection; cli_practice_discovery_and_storage and existing desktop search/binding/failure tests cover discovery; managed_storage_* cover total/cancellation/error/junction/depth; rendered_library_path_copy_measurement_and_folder_retry covers clipboard/failure/retry. All Windows covering tests ran and passed; Unix-only symlink test awaits that platform.

## Plan Change Log

## Review Triage Log

### 2026-11-12 — Review pass 1
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Legacy provenance table absence breaks desktop load — verified pre-Hoot schema lacks the table and Library::open does not migrate. Optional table detection now skips unavailable historical provenance without writes; legacy_catalog_load_without_optional_tables_does_not_migrate proves unchanged sources/snapshot and absent tables.
  - `[medium]` `[patch]` Pending refresh can clear renamed practice selection — verified reload_pending skipped search correction before reconcile_selection. Search correction now precedes reconciliation while saved/draft state remains until final refresh; overlapping_refresh_preserves_saved_practice_selection_and_draft covers both refreshes.

Both findings are direct corrections to existing optional-schema and saved-refresh handling, add no public surface, and guard demonstrated states. No findings deferred or rejected. Two medium patch entries; no specific unverified repair risk remains after deterministic regressions and full verification, so followup_review_recommended remains false.

## Design Notes

Full route exceeds 100 lines across core and adapters. Existing clean master contains preceding epic work and metadata refresh passes. Ticket 2.5 continuity: preserve shared batch outcomes, frozen run membership, provenance and nonblocking jobs; never reset uncertain import history. Existing UX companions defer practice editing and size/folder access from story 2.1; this ticket activates them in the existing inspector/Library details. No matching ticket research runs. Managed size is a current filesystem measurement, not a transactionally fixed usage promise; avoid following links outside managed storage.

## Verification

- `cargo fmt --all -- --check` -- clean formatting.
- `cargo test --locked --no-default-features` -- short core and real CLI tests pass; existing private fixture ignores remain.
- `cargo test --locked --features desktop --lib` -- rendered/controller/background-job tests pass.
- `git diff --check` -- clean whitespace.

## Auto Run Result

Status: built. Ticket 2.6 is implemented and verified for orchestrator handoff. The ticket entry was not edited, tickets.py mark was not invoked, and the plan was never marked done. No human-only external action or operator decision remains.

Implemented durable practice naming/tagging and shared search, robot-scoped discovery, expanded contributing-source details, and managed storage size/path/open/copy/retry in the existing desktop and CLI. Identity, raw observations, retained originals and source provenance remain unchanged by metadata edits. Legacy catalogs remain readable without migration writes.

Files changed:
- src/core/storage.rs — additive practice metadata, guarded atomic updates, shared search, recording filters and bounded storage traversal.
- src/cli.rs — structured practice, search and storage commands.
- src/desktop.rs — independent save/draft/storage/opener jobs and refresh reconciliation.
- src/desktop/catalog.rs — practice editor, tag search and source details.
- src/desktop/library_ui.rs — asynchronous measurement and system folder opener with copy/retry recovery.
- src/desktop/model.rs — shared metadata/search loading and optional historical provenance.
- src/desktop/tests.rs — rendered edit/save/search/copy/retry plus legacy and refresh regressions.
- tests/catalog.rs — persistence/identity/raw-data protection and storage traversal tests.
- tests/cli.rs — real-process metadata/discovery/storage journey.
- README.md — public commands, normalization and measurement semantics.
- This plan — implementation, review triage, verification and result evidence.

Quick review found two medium issues, both patched: optional legacy provenance loading and overlapping refresh selection loss. Patch totals: high 0, medium 2, low 0. Deferred 0; rejected 0. Follow-up review recommendation: false. Both concrete failure paths have deterministic passing regressions and no specific unverified repair risk remains.

Final verification after patches:
- cargo test --locked --no-default-features: 62 passed; 2 existing private-fixture tests intentionally ignored.
- cargo test --locked --features desktop --lib with RUST_TEST_THREADS=1: 42 passed, none ignored.
- cargo fmt --all -- --check: passed.
- git diff --check: passed; staged whitespace also checked at commit.
- Full staged implementation diff and subsequent repair diff inspected independently. Every Windows matrix covering test listed under Implementation Notes ran and passed; legacy_catalog_load_without_optional_tables_does_not_migrate and overlapping_refresh_preserves_saved_practice_selection_and_draft also passed.

Residual verification limits: the default parallel desktop run intermittently hits the pre-existing five-second polling deadline in desktop_poll_freezes_reviewed_run_membership_through_refresh_and_execution (41 passed, 1 timed out on the final parallel run); all 42 pass serially without assertion/timeout changes. Folder-open failure/success and clipboard behavior use an injected opener; actual OS file-browser launch and non-Windows opener execution were not manually exercised. Unix-only symlink coverage awaits that platform; Windows junction coverage passed. Large private logs and installed Linux/macOS acceptance remain outside incremental verification. Storage reports current logical file lengths, excludes links, and is not a transactional disk-usage snapshot.

Changes committed locally without pushing. Final completion remains with the orchestrator.