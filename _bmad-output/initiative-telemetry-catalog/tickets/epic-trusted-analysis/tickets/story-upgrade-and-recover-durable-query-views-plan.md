---
title: 'Upgrade and recover durable query views'
type: feature
ticket: 16
created: '2026-11-17'
status: built
baseline_revision: '515ce347ebad5f9193e95aeabb31b03ab8fd80ff'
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
  - C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Existing libraries have no explicit durable-publication upgrade or repair. Archive format 4 rejects current libraries and restore does not reconstruct their durable dependencies.

**Approach:** Provide versioned, atomic explicit upgrade/repair and deterministic archive reconstruction in private staging, with fresh-connection validation before success.

## Boundaries & Constraints

**Always:** Preserve immutable keys, names, aliases, reservations, mappings, alignment and all six origin fields. Retain historical files and 3.15 reader guards. Serialize writers, validate ownership and versions, reconcile uncertain commits, and fail closed on unsupported state. Use tiny disposable libraries only.

**Never:** Implicitly upgrade during queries/discovery, take over unknown objects, delete reader dependencies, change interpretation, touch user libraries, push commits or run full regression. Full regression is deferred to epic completion by the user. No external rollout or unrelated consumer work.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Upgrade | Supported metadata 5–8 or 10 | Explicit atomic upgrade; keys/aliases retained; fresh native raw/analytical reads; repeat is idempotent | Unsupported metadata/layout/publication versions unchanged; old writers reject target |
| Interrupted publication | Cancellation, precommit failure, uncertain commit during upgrade/repair | Complete old or new publication; retry succeeds | No partial success; reconcile full version/definition state |
| Archive restore | Supported old format-4 archives and new archives; moved root; external originals absent | Reconstruct every durable dependency in private staging before no-replace publication; managed-original regeneration works | Invalid archive, cancellation and prepublication failure leave no usable partial destination |
| Repair | Missing/corrupt known robot or discovery definitions | Explicit idempotent rebuild with fresh validation and exact query parity | Unknown public-name objects and unrelated schemas untouched; unsupported ownership/version fails closed |

</intent-contract>

## Code Map

- `src/core/publication.rs`: current contract/generator 2/2, metadata 10; reuse definitions, publish, validate_robot, validate_recorded and fingerprints. Split unconditional discovery initialization from safe reconstruction. Ownership comes from raw_publications/published_columns; absent ownership cannot authorize replacing occupied names.
- `src/core/storage.rs`: initialize/check_schema/connect_inner; accepts metadata 5–8 and 10, rejects 9; layout 1. Existing schema barrier makes a new metadata 11 reject prior writers. Normal connection validates authoritative metadata but recovery must explicitly validate publication health.
- `src/core/names.rs`: publish deterministic identities; legacy names preparation is only metadata <=7 to 8. Reuse existing metadata/knowledge/history schema creation within upgrade transaction.
- `src/core/backup.rs`: format 4 accepts only metadata 5–8; identity, Stage, digest/path/runtime validation and no-replace publication are reuse points. Current restore incorrectly expects current publication tables from legacy archives. Rebuild derived publication records, do not trust archived fingerprints as proof.
- `src/core/import/regenerate.rs`: already atomic publisher and uncertain-commit reconciliation; update version acceptance while preserving managed-original checks.
- `src/cli.rs`, `src/core/mod.rs`: expose explicit upgrade/repair through shared core; replace unavailable-upgrade guidance.
- `tests/backup.rs`, core backup tests, `tests/external_analytical.rs`, `scripts/probe_external_raw.py`: reuse small archive fixtures, exact semantic oracle and ordinary native process helper. Native clients must use no Hawk Scope registration.

## Tasks & Acceptance

**Execution:**
- [x] `src/core/publication.rs`, `src/core/storage.rs`, recovery sibling module if useful -- implement explicit guarded transactional upgrade/repair, ownership validation, fresh validation and fault reconciliation. Record version matrix before edits: target metadata 11, layout 1, contract/generator 2/2 unless a justified public-definition change requires increment; support sources 5–8/10 and reject 9/unknown.
- [x] `src/core/mod.rs`, `src/cli.rs` -- expose explicit commands and actionable diagnostics without implicit writes from reads.
- [x] `src/core/backup.rs` -- introduce archive format 5 with explicit public version information; preserve format-4 metadata 5–8 support; source-version-aware authoritative table validation and deterministic staged reconstruction before atomic destination publication.
- [x] `src/core/import/regenerate.rs` -- accept target version and preserve atomic durable regeneration.
- [x] `tests/external_recovery.rs`, focused core recovery/backup tests and affected existing tests -- prove every matrix row with nonzero executed tests including fault/retry behavior and fresh read-only native queries.
- [x] `docs/external-raw-development.md`, `docs/catalog-handoff.md` -- document exact version matrix, commands, compatibility preflight, retained-reader safety, restore/repair diagnostics and limitations; record evidence in this plan.

**Acceptance Criteria:**
- Given supported old disposable libraries, when CLI upgrade is interrupted and retried, then fresh read-only clients query exact raw and analytical values and aliases under two attach aliases, repeat upgrade preserves identity, and an old schema-checking writer rejects the target format.
- Given unsupported metadata, payload layout or public versions, when upgrade/repair is requested, then diagnostics identify incompatibility and the library remains unchanged.
- Given supported old/new archives with mappings, names and aliases, when restored to a moved root without source library or external logs, then fresh native reads and managed-original regeneration preserve keys, interpretation and per-value origins.
- Given corrupted or missing owned definitions, when explicit repair succeeds, then fresh native queries regain exact results and a repeated repair is idempotent; unknown colliding and unrelated objects remain unchanged.
- Given injected archive, commit or validation failures, when operations return, then no partial library is reported usable and retry either recovers completely or reports a specific unsupported state.

## Implementation Notes

Version matrix recorded before implementation: target metadata 11; typed_payload layout 1; SQL contract/generator 2/2 (definitions retain existing semantics). Explicit upgrade accepts 5-8 and 10; 11 is idempotent. Metadata 9 and unknown versions fail closed. Archive 5 records these dimensions; archive 4 accepts metadata 5-8 only.

- Added `core::recovery` with explicit upgrade/repair APIs and CLI `upgrade`/`repair`. Recovery acquires existing lifecycle/writer locks, checks source versions and ownership, reconstructs in one transaction, increments publication sequence once, and validates generated/stored graph state in a new read-only connection. An after-commit fault hook exercises lost-acknowledgement reconciliation with an independent control.
- Split discovery schema initialization from definition rebuilding. Existing discovery ownership permits repair of the seven known definitions; absent ownership cannot authorize occupied discovery or robot names. Unrelated schemas remain untouched.
- Archive 5 records `(payload layout, SQL contract, generator)` in `public_versions`. Restore validates version-specific authoritative tables, discards derived fingerprints/manifests, regenerates definitions in private staging, validates fresh, and retains existing no-replace destination publication and managed-original handling.
- External tests use ordinary Python DuckDB plus pinned extensions without Hawk Scope registration. Fixtures cover supported source versions, exact raw/analytical rows and origins, aliases, mappings, interrupted upgrade/repair, moved old/new archive restores and regeneration after deleting original external inputs.

## Plan Change Log

## Review Triage Log

### 2026-11-17 — Quick review pass
- verdicts: 3 findings — high 0, medium 3, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Restore failure fired before reconstruction — confirmed the callback occurs twice in `restore_inner`; corrected the fixture to fail on callback 2 and assert boundary arrival, absent destination/staging remnants and successful retry. The affected external test passed.
  - `[medium]` `[patch]` Fresh-validation failure and unpublished native commit lacked failure/retry evidence — confirmed only precommit and successful-commit acknowledgement faults were covered. Extracted the existing reconciliation block unchanged into a private helper; two focused tests now prove fresh-validation refusal, actual failed COMMIT after rollback, preserved unpublished state and retry. Both passed.
  - `[medium]` `[patch]` Old-writer rejection was only a copied allowlist assertion — confirmed no old executable was invoked. Built the exact clean baseline CLI and verified its attempted write rejects metadata 11 while tables, definitions, snapshot history, query rows and data hashes remain unchanged. Actual compatibility check passed; retained the original small assertion as supplemental evidence, not the acceptance proof.

No findings deferred or rejected. Three medium verification patches; follow-up review recommended false because inspection and executed checks close each identified gap and no specific unverified patch risk remains.

## Design Notes

Full route: substantially over 100 lines across versioned publication, archive reconstruction, CLI and integration fixtures. Additive logical publication retains old snapshots/files; no live-directory replacement or unsafe quiescence assertion. Preserve 3.15 maintenance/reset refusals, publisher-only semantic generation, thin legacy query wrappers and exact discovery fingerprints. Distinguish metadata, payload, SQL contract/generator, archive and DuckLake runtime formats.

## Verification

Implementation subagent is the sole Cargo coordinator until return. Only story-specific tests and affected callers; no full library/desktop/epic suite. Store command output and exact counts under `_bmad-output/verification/story-3.16/`, with baseline plus tracked/untracked executable-input fingerprints and runtime identity. Reuse valid evidence after documentation-only changes. Run affected selectors again after fixes; zero-match runs do not pass.

- `cargo test --locked --no-default-features --test external_recovery -- --test-threads=1 --nocapture` -- all upgrade/repair/archive external acceptance and failure/retry rows.
- `cargo test --locked --no-default-features --test backup -- --test-threads=1 --nocapture` -- affected archive callers.
- `cargo test --locked --no-default-features --lib core::backup:: -- --test-threads=1 --nocapture` -- archive validation boundaries.
- Run exact new recovery unit selectors and any changed version-diagnostic test; record actual names/commands/counts here.
- `cargo test --locked --no-default-features --test external_analytical durable_analytical_exact_oracle_origins_bindings_and_regeneration -- --exact --test-threads=1 --nocapture` -- one shared-definition/regeneration oracle, not full analytical regression.
- `cargo fmt --all -- --check`; `git diff HEAD --check`.

No broader regression is required for this run. Windows development only; release-platform and installed epic acceptance remain deferred.

### Implementation verification evidence

All commands run in PowerShell on Windows with `--locked --no-default-features`, one Cargo coordinator and one test thread. Baseline: `515ce347ebad5f9193e95aeabb31b03ab8fd80ff`. The complete tracked and untracked executable-input manifest (100 files, including fixtures, build configuration and pinned runtime) is `_bmad-output/verification/story-3.16/source-state.json`, aggregate SHA-256 `2ef039ba5dfff762b3fee38da09e96078bfcabc5142ab13744bd9cfd66b11d74`. Reproduce with `python _bmad-output/verification/story-3.16/fingerprint.py`. `runtime.json` records actual runtime identity and Python native engine hash. Test command sequence is also preserved in `run-focused.ps1`.

| Exact command | Executed / result | Supporting output under `_bmad-output/verification/story-3.16/` |
|---|---|---|
| `cargo test --locked --no-default-features --lib core::recovery::tests:: -- --test-threads=1 --nocapture` | 3 passed; 0 failed; 242.41s | `recovery-unit-final.log` |
| `cargo test --locked --no-default-features --test external_recovery -- --test-threads=1 --nocapture` | 2 passed; 0 failed; 271.41s | `external-recovery-final.log` |
| `cargo test --locked --no-default-features --test backup -- --test-threads=1 --nocapture` | 6 passed; 0 failed; 193.40s | `backup-integration.log` |
| `cargo test --locked --no-default-features --lib core::backup:: -- --test-threads=1 --nocapture` | 5 passed; 0 failed; 87.84s | `backup-unit.log` |
| `cargo test --locked --no-default-features --test external_analytical durable_analytical_exact_oracle_origins_bindings_and_regeneration -- --exact --test-threads=1 --nocapture` | 1 passed; 0 failed; 40.34s | `analytical-oracle.log` |
| `cargo test --locked --no-default-features --lib core::maintenance::runtime_tests::unsupported_and_malformed_schema_refuse_before_mutation -- --exact --test-threads=1 --nocapture` | 1 passed; 0 failed; 18.38s | `version-diagnostic.log` |
| `cargo test --locked --no-default-features --lib core::import::regenerate::tests::restores_missing_rows_rejects_incompatible_state_and_reconciles_exact_token -- --exact --test-threads=1 --nocapture` | 1 passed; 0 failed; 41.42s | `regeneration.log` |
| `cargo test --locked --no-default-features --lib core::publication::tests:: -- --test-threads=1 --nocapture` | 5 passed; 0 failed; 49.68s | `publication.log` |
| `cargo fmt --all -- --check` | exit 0 | `fmt.log` |
| `git diff HEAD --check` | exit 0 | `diff-check.log` |

The first populated external acceptance run also passed (1 test, 161.50s; `external-recovery.log`) at fingerprint `5b17e828b32522114caccc3f6f1655c931e8173e8580e579e3299b2832abe00b`, recorded in `source-state-initial-external.json`. Later test-only additions expanded native coverage to the other supported source versions; the full expanded suite passed as recorded above. Initial development unit output is retained in `recovery-unit.log` but superseded by the final unit run.

An initial version-diagnostic selector used `core::maintenance::tests` instead of `core::maintenance::runtime_tests` and executed zero tests (`version-diagnostic-zero-match.log`). It is excluded from passing evidence; the corrected exact selector is required below.

Final implementation verification: **24 test functions passed, zero failed** across the scoped final selectors above; the zero-match attempt is excluded. All required listed checks are complete. The final executable-input fingerprint was recomputed after the checks and remains `2ef039ba5dfff762b3fee38da09e96078bfcabc5142ab13744bd9cfd66b11d74`. Later changes only updated documentation and this evidence record, so these results remain reusable.

Limitations for review: old-writer rejection is asserted against the prior writer's supported metadata set `[5,6,7,8,10]`, not by running an older packaged executable. The after-commit hook simulates a lost acknowledgement after successful native commit; it is not a power-loss durability claim. Runtime coverage is Windows development only. Full regression, desktop/installed acceptance and release-platform testing remain deferred as directed. No user libraries were accessed, no historical reader files were reclaimed, and no commits were pushed.

### Review-fix verification

- Late restore injection now counts progress callbacks, fails only on callback 2 immediately before publication of the reconstructed/synced stage, asserts that boundary was reached, verifies no destination or `.hawk-archive-*` remnants, and retries both archive formats successfully.
- Extracted the existing reconciliation block into a private helper without changing public API or production behavior. Added focused coverage for committed definition damage (with successful and uncertain acknowledgements), and a real native `COMMIT` error after a rolled-back reconstruction. Both reject success, verify unavailable/unpublished state, and prove successful retry.
- Supplemented the original old-writer allowlist assertion with actual baseline writer verification below. The parent retained the original assertion unchanged so existing assertions and its passing test evidence remain intact.

Review tested source: baseline `515ce347ebad5f9193e95aeabb31b03ab8fd80ff` plus executable-input fingerprint `dfee64d95979c57eeb9ed90ae616c795bd40f861ba2bddd02f1b3342cc0e6425` in `review-source-state.json`. Runtime/features/environment are unchanged from initial verification. All logs below are under `_bmad-output/verification/story-3.16/`.

| Exact command | Executed / result | Supporting output |
|---|---|---|
| `cargo test --locked --no-default-features --lib core::recovery::tests::fresh_validation_failure_refuses_success_and_retries -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed; 44.12s | `review-fresh-validation.log` |
| `cargo test --locked --no-default-features --lib core::recovery::tests::failed_native_commit_without_publication_refuses_success_and_retries -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed; 20.70s | `review-unpublished-commit.log` |
| `cargo test --locked --no-default-features --test external_recovery native_upgrade_repair_archive_and_managed_regeneration -- --exact --test-threads=1 --nocapture` | 1 passed, 0 failed; 203.39s | `review-late-restore.log` |

Reuse: prior archive validation, regeneration, publication, native source-version matrix and diagnostic evidence remains valid for unchanged implementations and assertions. Re-run only the changed late-restore exact test and new reconciliation selectors; its upgrade/repair calls also cover the extracted private helper's success path. No broader regression is needed for test changes and a behavior-preserving private extraction.


Actual baseline writer compatibility (replaces the initial allowlist-only limitation):

- Clean detached checkout at `515ce347ebad5f9193e95aeabb31b03ab8fd80ff`; `git status --porcelain --untracked-files=no` was empty. Existing Cargo target cache was reused serially, with no overlapping invocations or active target executables; the checkout was isolated from the implementation working tree.
- Exact baseline build: `cargo build --locked --no-default-features --bin hawk-scope --manifest-path C:\Users\wtoth\AppData\Local\Temp\hawk-scope-baseline-c49374f2608348ed94120b32dd2d4c0f\Cargo.toml --target-dir C:\Users\wtoth\Src\hawk-scope\target`. Result: exit 0, 32.77s (`baseline-build.log`; exact command also in `baseline-build-command.txt`).
- Exact test command: `python _bmad-output/verification/story-3.16/check-baseline-writer.py C:\Users\wtoth\AppData\Local\Temp\hawk-scope-baseline-c49374f2608348ed94120b32dd2d4c0f/baseline-writer.exe C:\Users\wtoth\AppData\Local\Temp\hawk-scope-baseline-c49374f2608348ed94120b32dd2d4c0f/current-writer.exe`. Result: **1 executed compatibility test, PASS** (`baseline-writer.log`). The unmodified baseline CLI created schema 10 and imported two observations; the current CLI upgraded it; baseline `robot create` then returned exit 1 / `unsupported_schema`. All 29 base tables, 11 stored views, DuckLake snapshot history, two raw and two analytical rows, and one data-file hash were identical before and after rejection. Repeated current upgrade also left the snapshot unchanged.
- `baseline-source-state.json` records clean source state, exact commands, test script/fixture hashes and both executable hashes. Baseline executable SHA-256: `c0338796d476861d5126f43cc664d0373b9fde15c3406c1923852aef18c8c83b`; current executable SHA-256: `b56f99924a8f3d94000bf436f4b258486df521ce2b10eba60d5bd2891381c570`. The additional verification-script input hash is `157a7bf3e15d7989ee067710aa64233d85299a5001cc821ef58055893797f6c6`.
- Two script setup attempts (missing explicit Hoot session, then Python timestamp conversion needing unavailable `pytz`) are retained separately in `baseline-fixture-setup-failed.log` and `baseline-snapshot-setup-failed.log`; neither counts as passing evidence. The script now supplies a session and compares native JSON snapshots with guaranteed connection closure, without installing dependencies.
- `cargo build --locked --no-default-features --bin hawk-scope` completed with exit 0 (`review-current-build.log`). Because Cargo's shared output still held the baseline executable despite a fresh-cache result, the preserved current executable was restored explicitly and hash/help-verified (`current-executable-restored.log`).

Review-fix outcome: **3 focused Rust tests plus 1 actual-baseline compatibility test passed**. Source fingerprint remains `dfee64d95979c57eeb9ed90ae616c795bd40f861ba2bddd02f1b3342cc0e6425`; no broader regression was run. Prior unchanged-path evidence remains reusable as described above. `cargo fmt --all -- --check` and final `git diff HEAD --check` passed (`review-fmt.log`, `review-diff-check.log`). Previously staged raw logs had blank EOF lines; only those trailing blank lines were removed to satisfy the diff check.

Temporary artifacts retained: the detached baseline checkout (path in `baseline-checkout-path.txt`) remains available for review. Automatic approval review rejected cleanup of failed disposable fixture `C:/Users/wtoth/AppData/Local/Temp/hawk-scope-old-writer-gi8_8sbc` with only "blocked by policy"; that deletion was not retried. No user library was accessed and no commits were made.

## Final Verification Audit

The parent read the complete staged production/test diff and evidence, then inspected all review patches, baseline comparison script and supporting output. Final input manifest: `final-source-state.json`, aggregate SHA-256 `d0c261ac3cea8bf35198033412f80faf8cdea6bbe14634c1e93bd0ddc8b5c0ce`. Relative to the review-tested state, the only executable-input difference is reinstating the original four-line assertion in the already-passing supported-source test. That test body is again identical to its original passing version; no production behavior changed. The actual baseline test now supplies the previously missing acceptance proof. The private extraction is mechanically identical and exercised by both new failure tests and the affected external test's successful upgrades/repairs.

Reused 24 original focused test results with the late-restore result superseded by its passing corrected rerun, plus two new focused reconciliation tests and one actual-baseline compatibility check: **26 distinct Rust tests and one executable compatibility check passed**. All four matrix rows have executed evidence: supported upgrades/native parity/version refusal; precommit, uncertain/unpublished commit and fresh-validation failure/retry; old/new moved archives and late staging cleanup; owned repair, collisions, preservation and idempotence. No required story-specific check remains pending. No full regression ran.

Parent final `cargo fmt --all -- --check` and `git diff HEAD --check` exited 0. Runtime and dependencies are unchanged. Only plan/evidence formatting changed after this audit.

## Auto Run Result

Status: built. Explicit CLI upgrade and repair now atomically reconstruct and validate durable query publications. New libraries use metadata 11 to reject old writers. Archive 5 records payload/public versions, restores supported archive 4/5 inputs through private staged reconstruction, and retains managed originals for moved-root regeneration.

Files changed:
- `src/core/recovery.rs`: guarded versioned upgrade/repair, ownership checks, fresh validation and uncertain-commit reconciliation.
- `src/core/publication.rs`, `src/core/storage.rs`, `src/core/mod.rs`, `src/cli.rs`: discovery rebuilding, metadata barrier and explicit commands.
- `src/core/backup.rs`, `src/core/import/regenerate.rs`: versioned archives, deterministic staged restore and target-version regeneration.
- `tests/external_recovery.rs`, focused core tests and `scripts/probe_external_raw.py`: native recovery and compatibility acceptance.
- `docs/catalog-handoff.md`, `docs/external-raw-development.md`: version matrix, commands and recovery guarantees.
- This plan and `_bmad-output/verification/story-3.16/`: exact commands, logs, fingerprints, runtime and baseline-executable proof.

Review: quick; three medium findings patched, zero deferred or rejected. Follow-up review recommended: false; all identified verification gaps closed with focused evidence. Verification: 26 distinct Rust tests plus one actual-baseline compatibility check passed; format/diff checks passed. Valid evidence reused, no full regression.

Residual limits: Windows development acceptance only; installed/release-platform acceptance and full regression remain for the epic. Fault tests do not establish physical power-loss durability. Historical reader files remain retained; destructive maintenance/reset guards remain active. No user library was accessed.

The baseline temporary checkout remains available with its path recorded in evidence. Automatic approval review rejected deletion of failed disposable fixture `C:/Users/wtoth/AppData/Local/Temp/hawk-scope-old-writer-gi8_8sbc` as "blocked by policy"; deletion was not retried. Local commit only; do not push.
