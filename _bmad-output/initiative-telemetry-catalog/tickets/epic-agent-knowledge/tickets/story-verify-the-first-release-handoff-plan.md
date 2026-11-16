---
title: 'Verify the first-release handoff'
type: 'feature'
ticket: 6
created: '2026-11-15'
status: done
baseline_revision: '2b03c5c96807425d15649c7754958e727f4d27d5'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: true
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-verify-the-first-release-handoff.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md']
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Existing application, skill bundles and feature evidence lack a final paired installed release handoff. Earlier human acceptance was deferred to this story and remains unmet.

**Approach:** Package the existing verification dependency closure, compose bounded installed checks, retain exact source/package/fixture evidence and prepare explicit person-performed acceptance records. Complete unattended preparation and checks; never claim the release accepted before the required human work.

## Boundaries & Constraints

**Always:** Preserve CLI authority, typed results, context, snapshots, no-overwrite files, durable recovery and desktop loss protection. Use fresh external directories, separate agent workspaces and independent answer keys. Retain failures and distinguish deterministic checks, agent behavior, independent review, browser checks and human acceptance.

**Never:** Add product features, production fault hooks, a new storage format, report registry or UI redesign. Never overwrite installations, inject skills as a substitute for loading, or close human/platform gates using automation.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Paired delivery | Fresh app/skills and external destination | Complete verifiers run without checkout; hashes and commands identify pair | Missing runtime/interpreter/helper fails visibly |
| Bundle integrity | Missing, modified, added, escaped file or empty manifest | Verification rejects altered/incomplete package | No passing evidence published |
| Existing destination | Existing package/evidence directory | Existing files unchanged | Refuse collision |
| Installed history | Running owner, killed owner, writer contention | Distinct interrupted/save outcomes; recoverable SQL; save retry never runs | Preserve prior committed state |
| Combined recovery | Telemetry, mapping/placement, history, knowledge, retry input | New restored library preserves typed evidence/identities/context and no auto-run | Invalid archive cannot publish valid-looking library |
| Acceptance record | Automated checks complete, human/platform steps unrun | Exact evidence retained; human steps pending and platform rows not run | Completed handoff prohibited |

</intent-contract>

## Code Map

- `scripts/package_application.py::main`: new-directory packaging, adjacent runtime/CRT hashes, revision and manifest; currently includes two PowerShell verifiers.
- `scripts/package_agent_skills.py::package`: shared twelve-resource bundle; refuse overwrite.
- `scripts/verify_agent_skills.py::check_package,fixture,objects`: integrity, tiny normal-import independent raw/interpreted oracle, empty/rejected/bounded queries. Strengthen exact file membership/essential resources.
- `scripts/verify_agent_journeys.py::prepare,prepare_trials,agents,audit,index_attempts`: independent libraries and six journeys/seven phases; keys outside workspaces, retained attempts, human review separate.
- `scripts/verify_reports.py`, `scripts/verify_knowledge.py`, `scripts/verify_knowledge_viewer.py`, `scripts/verify-comparisons.ps1`: reuse report, scoped knowledge, native fixtures, mappings/placement and recovery checks. Bundle their resource closure including `tests/fixtures/comparison-expected.json` in reviewer-only resources.
- `tests/cli.rs`: history live-owner/killed recovery and failed-start/save-only retry patterns. `src/core/history.rs` has precise test-only finalization/replay faults; reuse evidence without new production failpoints.
- `docs/interpretation-handoff.md`, `docs/agent-skills.md`, `docs/history-handoff.md`, `docs/knowledge-handoff.md`: contracts and pending human checklists.

## Tasks & Acceptance

**Execution:**
- [x] `scripts/package_application.py`, `scripts/verify_agent_skills.py` -- include portable verification resources and strengthen integrity validation; preserve existing commands.
- [x] `scripts/verify_release.py` -- compose existing bounded installed checks in new external evidence directories, record exact manifests/hashes, source/build provenance separately, fixture hashes, versions, logs and per-phase outcomes immediately. Prepare agent/native fixtures and pending checklist.
- [x] `scripts/verify_release.py` -- installed owner interruption, initial-save failure/save-only retry and post-query save-failure checks using existing real locks/processes; combined backup/restore including retry input and corrupt/unsupported input rejection. Reuse exact core fault coverage where installed deterministic injection is unavailable, clearly separating that evidence from installed checks.
- [x] `tests/test_release_handoff.py` and affected Python tests -- cover matrix failures with small fixtures; run actual installed recovery paths against packaged binary.
- [x] `docs/release-handoff.md` -- reproducible packaging/setup/run commands; criterion-to-evidence mapping, both-agent seven-phase records and independent answer review, actual offline browser steps, 3.7/current desktop checklist, OS/scaling/tester/package fields, Linux x64/macOS Apple Silicon/clean-host obligations.
- [x] Final external app/skill pair and evidence -- run deterministic verifiers; inspect actual outcomes; retain failed attempts and prepare human steps without claiming they ran.

**Acceptance Criteria:**
- Given final packages outside the checkout, when bundled verification runs, then the app resolves bundled runtime and both skills resolve companions with exact package/source/fixture identities and executed counts.
- Given independent fixtures, when installed import/query/report/history/knowledge and recovery checks run, then exact values, context, prior files, durable identities and retry inputs meet the story's criteria 1–7 and failed attempts remain available.
- Given pending human acceptance, when handoff is generated, then all eight story criteria map to commands or actionable person steps, both agents and independent review remain explicit, and no human/browser/platform check is reported passed without its evidence.
- Given final evidence, when an independent reviewer examines it, then package mapping and outstanding acceptance claims are reconciled before release.

## Implementation Notes

- Application packages preserve existing PowerShell commands and add the Python verifier closure under `verification/scripts` plus the independent oracle under `verification/tests/fixtures`. Skill packages retain all twelve resources. Integrity checks reject empty manifests, missing/modified/added files, escapes, links and missing essential resources.
- `verify_release.py` pairs manifests and separate build provenance, records phases before execution, retains failures, clears runtime overrides and disables bytecode writes. Agent/browser/native/platform records remain pending/not run.
- `verify_release_recovery.py` uses real child queries and OS writer locks without production hooks. Core successful-query finalization/acknowledgement/retention faults remain separately attributed to unchanged core tests.

## Plan Change Log

- Attempt 01 found that PowerShell/.NET null environment assignment leaves an empty override. Both PowerShell verifiers now remove the variable through the environment provider and restore its prior presence/value. The failed package/run remains retained.
- Attempt 02 retained a restore timeout at 30.18 seconds after 64 successful operations. Parent authorized a bounded 120-second budget for backup/restore only. Queries retain 30 seconds and all correctness assertions remain. Attempt 03 restored that fixture in 46.07 seconds. No product contract changed.

## Review Triage Log

### 2026-11-15 — Quick review pass

- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - [medium] [patch] Application essential resources omitted the three Windows CRT DLLs required by the packager. A file and manifest entry could both be removed without rejection, concealing a portable-runtime omission on a development host. Added the three required names and tested each omission; final app-07 validates with the stronger check.
  - [medium] [patch] Recovery command failures remained marked running, timeout partial output was lost, and standalone failed attempts lacked overall failure status. Added terminal failure records and running/failed standalone summaries; 13 focused tests plus a real packaged missing-executable attempt verify diagnostics and retained output. Successful recovery assertions/paths remain unchanged.

### 2026-11-15 — Independent final inspection

- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- Same independent reviewer inspected fixes, surrounding code, app-07/skills-07 manifests, final-handoff-review mapping and supporting test output. Both original issues are fixed; no remaining findings or erroneous acceptance claims. Human acceptance remains pending with release_accepted false. This inspection completes the code/package evidence review, not independent review of future human agent answers.

## Design Notes

Full route: several hundred lines across packaging, bounded verification and documentation. Clean master and writable metadata verified; prerequisite 5.5 records explicit user authorization for master and earlier epic work uses it. Prerequisites 5.5 and 3.7 are built; 3.7 human gate remains pending. No matching ticket-6 run documents in this epic. 5.5 continuity: no feature cleanup outstanding; recommended follow-up reviews and NULL decoder report remain separate obligations, not acceptance passes.

## Verification

Implementing agent is sole Cargo coordinator during implementation; parent takes over only after it returns. Never overlap builds with running installed verification. Exact commands, source fingerprints including untracked inputs, counts and supporting logs required.

- `python -m unittest discover -s tests -p 'test_*.py'` after focused development and review fixes: all executed tests pass.
- `cargo build --locked --release` for final executable if existing binary provenance cannot be established; preserve command/source state and hash. No Rust behavior change is planned.
- Run package builders' supported commands into new external destinations, then run bundled `verify_release.py` using its documented arguments; every deterministic phase must pass with logs, commands/counts and fixture/package fingerprints. Native/person/browser cases remain separately pending.
- Reuse `target/story55-evidence/` only after matching its 92-input manifest against relevant current inputs and checking full output/environment. It records 59 tests on e4b51164423c146ec7aa31852092166d1f6c4e10; current baseline differs only by sweep plan. Packaging/Python changes require fresh Python checks. Rust changes require affected callers/tests and justified broader checks.
- `git diff --check` before final disposition. Independent final evidence/package review is required. Missing Windows human acceptance leaves story blocked, with prepared artifacts and explicit remaining steps; do all authorized unattended work first.


### Implementation verification evidence (pre-review)

External evidence root: `C:/Users/wtoth/hawk-release-20261115/`. Baseline revision: `2b03c5c96807425d15649c7754958e727f4d27d5`. Inventories include tracked and untracked inputs. Later plan edits record evidence only.

- `python -B -m unittest discover -s tests -p 'test_*.py'`: **40 executed, 40 passed**, Windows x64 / Python 3.14.2, 10.478 s. Output: `python-final.log`; inventory: `python-final-source.json`; fingerprint `21b162557236da4947bf6ddbe0580ec3a5b46446b542efe1d2353ca9a54527cd`. Earlier focused 7-test and initial 39/40-test runs are superseded.
- `cargo build --locked --release`: **1 executable built successfully**, 2m 40s, default desktop features, Rust/Cargo 1.96.0, Windows x64. `build.log` and `build.json` retain command, versions and hashes. `build-source.json` fingerprint `f95dd5c9fcd5e901d5fac33507a91feb9fde6195b6ebe7c6201deeee02e4b2af`; executable SHA-256 `9ee1b71e290aa646c029132ef2ffa061a9062d68d2ae219cb9d808d7e84e7f68`. No Rust/build inputs changed afterward.
- Reused **27 Rust tests**: `cargo test --locked --lib knowledge -- --test-threads=2` (10); `cargo test --locked --lib history -- --test-threads=2` (13); `cargo test --locked --test cli cli_matches_independent_two_session_raw_and_analytical_oracles -- --exact --test-threads=1` (1); `cargo test --locked --test cli history_cli_literal_ledger_export_and_explicit_linked_rerun -- --exact --test-threads=1` (1); `cargo test --locked --test cli knowledge_cli_contract -- --exact --test-threads=1` (1); `cargo test --locked --lib desktop::tests::rendered_query_retains_snapshot_across_combined_changes_and_cancellation -- --exact --test-threads=1` (1). All passed at `e4b51164423c146ec7aa31852092166d1f6c4e10`, Windows x64, Rust/Cargo 1.96.0/default desktop. `reused-final.json` verifies the original 92-input manifest using its specified LF normalization: only five intentionally changed packaging/verifier scripts differ; all Rust/build/fixture/skill inputs match. Full original output and manifest: `reused-core-evidence/`. No old Python result is reused.
- Package collision: `application-collision.json` retains command, expected refusal, stdout/stderr and unchanged manifest/executable hashes; strict package validation still passes.
- Failed attempts: `app-01`, `skills-01`, `evidence-01`, `run-01.log` (empty runtime override); `app-02`, `skills-02`, `evidence-02`, `run-02.log` (30-second restore timeout). These are not passing evidence.

### Pre-review implementation candidate and evidence reconciliation

Pre-review application: `C:/Users/wtoth/hawk-release-20261115/app-06`, manifest SHA-256 `45f6c05357cf90b22e08b66ad50029f1dc6bc1b2b041b96ead5b092a263dc599`.
Pre-review shared skills: `C:/Users/wtoth/hawk-release-20261115/skills-06`, manifest SHA-256 `60e9e16530b6866afd068964485ba4d585ba98b33df5eb534f301e32fa1b6921`.

Commands executed from the checkout for packaging:

- `python -B scripts/package_application.py --binary target/release/hawk-scope.exe --build-evidence C:/Users/wtoth/hawk-release-20261115/build.json --output C:/Users/wtoth/hawk-release-20261115/app-06`
- `python -B scripts/package_agent_skills.py --output C:/Users/wtoth/hawk-release-20261115/skills-06`

Installed checks were executed with their working directory outside the checkout:

- `python -B C:/Users/wtoth/hawk-release-20261115/app-03/verification/scripts/verify_release.py --application C:/Users/wtoth/hawk-release-20261115/app-03 --skills C:/Users/wtoth/hawk-release-20261115/skills-03 --output C:/Users/wtoth/hawk-release-20261115/evidence-03`: first **seven phases passed**, then recovery failed and remains failed in this original run. Passed phases retain 86 installed, 57 comparison, 26 skill, 21 report, 37 knowledge, 111 journey and 21 native-fixture CLI command records (359 total; duplicate pre-dispatch records excluded). Exact child commands/statuses/log paths are in its `verification.json`; individual operations/helpers retain stdout or typed responses and errors.
- `python -B C:/Users/wtoth/hawk-release-20261115/app-06/verification/scripts/verify_release_recovery.py --binary C:/Users/wtoth/hawk-release-20261115/app-06/hawk-scope.exe --library C:/Users/wtoth/hawk-release-20261115/evidence-03/comparisons/library --output C:/Users/wtoth/hawk-release-20261115/recovery-06`: **6 recovery groups passed, 54 commands**, actual installed processes/locks and archives. `recovery-06/verification.json`, `operations.json`, `checks.json`, `recovery-oracle.json`, child stdout/stderr and `recovery-06.log` retain results. Live/dead-owner recovery took 74.76/73.69 s; combined backup 4.33 s, restore 81.74 s. This library deliberately retains previous failed-attempt history. All are within explicit 120-second lifecycle bounds; query bounds and all correctness assertions remain intact.
- `python -B C:/Users/wtoth/hawk-release-20261115/assemble-final-evidence.py`: verifies both old/final packages and exact file compatibility before writing `final-handoff/verification.json` and pending `acceptance.json`. Only `verify_release_recovery.py` and explanatory release documentation differ from app-03; executable/runtime/CRT, all seven passed verifier dependency closures, oracle and skill files are byte-identical. This explicitly reuses those seven phases and fresh recovery (8 phases, 413 retained command records); it does not relabel the failed original run. The assembly script and its hash are retained. Prepared workspace setup records retain app-03 paths; use app-06 explicitly for final conversations, with byte-identical executable/runtime and the recorded mapping.
- Latest `python -B -m unittest discover -s tests -p 'test_*.py'`: **40 passed**, 12.972 s, after final recovery verifier fixes. `python-06.log` and `python-06-source.json`, fingerprint `7d4f6d0b0897da0370c6926e59a6864f736a62aabca4c996f01e5b116f57c8d0`. This supersedes earlier Python runs. No code changed afterward.

Additional retained failures: `evidence-03/recovery` hit the prior 30-second explicit history recovery limit; `recovery-04` selected a prior dead owner while polling a new child (fixed using a fresh UUID label, original equality assertion retained); `recovery-05` correctly rejected incomplete contributing knowledge identities (fixed from captured raw row session/source IDs). None count as passes, and none were deleted or overwritten. The final run exercises all affected checks again. History recovery now shares the explicit 120-second lifecycle budget; no query deadline was raised.

`git diff --check` passes, with output at `diff-check-final.log`. `process-cleanup.json` records zero remaining candidate executable processes after child kill/wait cleanup.

Implementation preparation and deterministic checks are complete. Independent code/final evidence review remains the parent's verification gate; rerun affected checks after any review fixes. No new broad Rust suite is justified while Rust/dependencies/runtime are unchanged; the 27-test reusable evidence is scoped above. Both person-enabled agent workflows and independent answer/SQL review, actual offline-browser checks, Windows 3.7/current native acceptance and final independent package/claims review remain pending. Linux x64, Apple Silicon macOS and Windows clean-host obligations remain not run. Missing Windows person acceptance prevents a completed release handoff.

### Review fixes and current candidate (2026-11-15)

- Windows application integrity now requires all three CRT DLLs required by the packager: `msvcp140.dll`, `vcruntime140.dll`, `vcruntime140_1.dll`. The regression fixture removes each file and its manifest entry independently and requires rejection, then validates the restored complete fixture.
- Recovery command failures now terminate with `status=failed`, exception type/message and available stdout/stderr/exit code. Timeout partial bytes are decoded with replacement and retained. Standalone recovery writes overall `running` before work and `failed` with retained counts/operation-log reference on exception. Recovery assertions, successful command handling and final success output remain unchanged.
- Tested source: baseline `2b03c5c96807425d15649c7754958e727f4d27d5` plus tracked/untracked inventory `C:/Users/wtoth/hawk-release-20261115/review-source.json`, fingerprint `2f663c2c0b8488c5d248b93e18cd915018f92128fbe60a386ebf8315792b4adb`. Windows x64, Python 3.14.2; later plan updates only record evidence.
- `python -B -m unittest discover -s tests -p test_release_handoff.py`: **13 tests passed**, 8.457 s; `review-focused.log`. Tests cover each CRT omission, nonzero and malformed-JSON command failures, partial-output timeout, standalone running-to-failed state, existing-evidence collision preservation and unchanged expected-refusal success.
- `python -B -m unittest discover -s tests -p 'test_*.py'`: **45 tests passed**, 9.956 s; `review-python.log`. This broader Python run is warranted because the common package validator is used by the agent, report and journey callers. It supersedes the earlier 40-test Python evidence; no tests are double-counted.
- `python -B scripts/package_application.py --binary target/release/hawk-scope.exe --build-evidence C:/Users/wtoth/hawk-release-20261115/build.json --output C:/Users/wtoth/hawk-release-20261115/app-07` and `python -B scripts/package_agent_skills.py --output C:/Users/wtoth/hawk-release-20261115/skills-07` produced fresh packages. Current application manifest SHA-256: `f09dd54575b26292d8f6e5ecf8704fb6ffe5d240cffbeaadb9fdb767ad6c3b55`; skill manifest: `35c599a51eafb0a354a4de59e1e6538d637f28785efc62a465ad5cdad4bac702`.
- Actual packaged failure check: `python -B C:/Users/wtoth/hawk-release-20261115/app-07/verification/scripts/verify_release_recovery.py --binary C:/Users/wtoth/hawk-release-20261115/intentionally-missing-cli.exe --library C:/Users/wtoth/hawk-release-20261115/unused-library --output C:/Users/wtoth/hawk-release-20261115/review-standalone-failure`: one invocation correctly exited 1; overall and operation records are terminal failed, with one attempted command and zero completed checks. Exact command, stdout/stderr and assertions are retained in `review-reconciliation.json`; raw `verification.json` and `operations.json` remain in the failure directory. This is expected-failure diagnostic evidence, not a passed product-recovery run.
- `review-reconciliation.json` compares app-06/app-07 manifests: only the two reviewed verifier files changed; all executable/runtime/CRT/fixture/helper bytes and all skill files match. Both real packages pass the stronger CRT validator. AST comparison proves the recovery assertion body, normal command branch and finally branch identical to the successful app-06 run. Therefore the eight existing installed success phases (413 retained command records) and 27 unchanged Rust tests remain reusable; repeating their successful paths would not test the changed failure diagnostics. New failure branches and validator callers have fresh tests above.
- Current reconciled handoff: `C:/Users/wtoth/hawk-release-20261115/final-handoff-review/verification.json`, with a new pending `acceptance.json`. It links prior immutable evidence and current package hashes, marks all reused phases explicitly and directs final person conversations to app-07. Old handoffs and failed attempts are untouched.

Remaining gates: parent's final independent code/evidence review; affected checks after any further fix. Person-enabled agent/independent answer review, actual offline browser, Windows 3.7/current native acceptance and platform/clean-host obligations remain pending/not run. No Cargo build or test was started for these Python-only fixes; Cargo coordination remains with the parent.

## Auto Run Result

Status: blocked at final acceptance verification. All authorized unattended implementation, deterministic checks, review fixes and independent final package/evidence inspection are complete. Person-enabled Codex/Claude conversations, independent answer/SQL review, actual offline-browser checks and person-performed Windows 3.7/current native acceptance are unmet; no pass or waiver is implied. Linux x64, Apple Silicon macOS and Windows clean-host checks remain not run.

Implemented files: package_application.py bundles portable verification resources and separate build provenance; package_agent_skills.py records source inventories; verify_agent_skills.py validates exact membership and essential resources including CRTs; both PowerShell verifiers clear runtime overrides correctly and bound archive checks; verify_release.py composes eight phases and pending acceptance records; verify_release_recovery.py checks installed owners, save retry and combined recovery with truthful failure records; test_release_handoff.py covers small negative fixtures; docs/release-handoff.md gives reproducible delivery and human steps. This plan records the source/package/evidence ledger. No Rust/product behavior changed.

Final artifacts are app-07, skills-07 and final-handoff-review/verification.json under C:/Users/wtoth/hawk-release-20261115/. Their hashes and exact commands are recorded above. The 45-test Python suite, successful release build, 27 unchanged Rust tests and eight installed phases (413 retained command records) have supporting output and reconciled source identities. The 13 focused tests are a subset of the 45, not additional tests. Failed attempts are preserved. Parent inspected the full staged diff and review patches, Python output, six recovery-group results, expected packaged failure and exact compatibility mapping. No product inputs changed after final tests; subsequent plan edits do not invalidate them. No further broad Rust run is warranted.

Matrix audit: paired delivery uses eight installed phases; bundle integrity and existing destinations use the release tests plus actual package collision and manifest validation; installed history and combined recovery use recovery-06's six groups/54 commands with review-fixed success-path compatibility; truthful pending acceptance uses generated records and tests. Every deterministic row has passing evidence. Required person-performed acceptance remains unmet, so final status cannot be built/done under this story's acceptance boundary.

Review totals: two medium patches, zero deferred/rejected findings; final independent inspection found none remaining. Follow-up review recommended: true under the first-pass two-medium rule. Remaining unverified risk is diagnostic completeness if verifier evidence writing itself is interrupted or fails; normal command failure/timeout diagnostics are tested, but that broader failure combination has not been independently fault-injected. This recommendation does not claim a demonstrated defect.

The final independent code/evidence review supersedes earlier pending-review notes. No commit or push was performed: the workflow halted at final acceptance before its successful finalization/commit step. Reviewed changes and the blocked plan remain in the working tree for human acceptance and continuation.

### Additional agent-operated acceptance testing (2026-11-16)

At the user's request, completed fourteen real installed-agent phases (seven each Codex/Claude), independent answer/SQL review, five relocated offline-browser reports with 94 exact cells checked, and native Windows SQL/history/cancellation/save-retry/truncation and knowledge filtering/refinement/no-match checks. Exact commands, transcripts, screenshots, caveats and remaining native/platform gaps are recorded in `C:/Users/wtoth/hawk-release-20261115/agent-operated-01/RESULTS.md` and its linked evidence directories. Both installed packages passed exact membership/hash revalidation afterward; no product/package source changed, so previous suite evidence remains applicable. Test app processes/windows are closed.

Status remains blocked, now with four observed findings: single-point alignment polylines are invisible; Claude's variation query filters a NULL then claims complete raw history; Claude overstates calibration corroboration from clock/registry metadata; Claude gives unsupported earlier timestamps to new confirmation evidence. Codex's semantic outcomes were supported with a disclosed query timeout; operator-interrupted initial attempts were preserved and are not counted as passes. Both agents preserved original history/report bytes and made exactly one linked rerun (5 versus 3). Full findings and evidence paths are in RESULTS.md. These agent-operated checks supersede the earlier statement that actual browser and agent trials were wholly pending, but do not claim person acceptance, clean-host or other-platform success. No acceptance waiver, commit or push was performed.

### Authorized acceptance fixes completed (2026-11-16)

The user authorized fixes to these findings. See `../../../plan-release-acceptance-fixes.md` and `C:/Users/wtoth/hawk-release-20261115/fixes-01/RESULTS.md`. Singleton markers now render visibly, raw-history guidance retains NULL rows, scoped recall distinguishes attributed calibration claims from unrelated/absent metadata, and new confirmation evidence uses real clock times. An additional observed changed-input operation-ID reuse is prevented locally by the knowledge helper for new submissions in the same evidence directory; legacy/other-directory limits are explicit.

Final delivery is app-08 plus skills-11; exact hashes, package/source compatibility and prior failed attempts are retained in `fixes-01/final-delivery.json`. Passing evidence includes six Rust tests, 47 Python tests, release build, 57 installed comparison commands, two offline chart inspections, nine final installed guard checks and independent review of affected agent conversations. Latest confirmation conversations use skills-10; final skills-11 changes only type-sensitive input comparison and has fresh installed/unit checks. They are not represented as fresh skills-11 conversations. Final review found no remaining code findings. Reviewed release preparation and fixes are being committed together; release acceptance stays blocked for the remaining human/native/platform obligations and no push is performed.

### User-reported Windows acceptance (2026-11-16)

At 16:43:32 UTC, following the supplied seven-step hands-on checklist, the user reported: "okay it all works". Recorded all seven steps as user-reported passes: Catalog browsing; nine-row SQL/exact integer copy; raw data and alias comparison; shared-name edit with retained results and rerun; history/draft protection; close/reopen persistence without automatic queries; and visible alignment points with offset/uncertainty. Evidence: `C:/Users/wtoth/hawk-release-20261115/fixes-01/user-acceptance-01.json`. The checklist specified app-08 and a disposable restored library. Package identity was not separately reconfirmed, and display scaling, detailed OS version and screenshots were not supplied.

This confirmation closes the supplied hands-on checklist, not all release obligations. It does not claim unlisted native error/cancellation/knowledge edge cases, offline network isolation, person-run agent journeys, clean-host or other-platform testing. Earlier failed attempts and pending records remain intact; this dated report supersedes the statement that no person-performed Windows checks have been reported.

### Additional native edge checks (2026-11-16)

At the user's request, eight native observation groups passed against installed app-08: knowledge read-error snapshot retention; Retry recovery; long claim/provenance scrolling; exact large integer and NULL display; viewer filter/selection persistence without history mutation; genuine empty knowledge; desktop cancellation; and cancelled history persisting through app restart without rerun. Evidence: `C:/Users/wtoth/hawk-release-20261115/native-edges-01/RESULTS.md`, screenshots 01–34, CLI history snapshots and `verification.json`. Seven automated evidence assertions passed using the exact command recorded in RESULTS.md, including both package integrity checks, history equality, cancelled record, all eight fault-injected records restored exactly and window cleanup.

Product/package source is unchanged from the tested candidate; no Cargo or broad-suite repeat was warranted. No new defect was found. This closes the specifically pending read-error/retry, empty-knowledge and restart-cancellation observations. It does not claim copy/paste of complete JSON, additional DPI/window-size/accessibility coverage, person-run agent journeys, clean-host or other-platform acceptance. Unrelated untracked research-readable-sql work was left untouched.

### Final user acceptance and closure (2026-11-16)

Status: **done — passed**. The user confirmed: "done they all work close as passed", following the remaining-check list covering clean-host/other-platform testing, display/accessibility checks and person-run agent workflows. Recorded those checks as user-reported passes and closed story 5.6. See `story-verify-the-first-release-handoff-acceptance.json` for the timestamp, scope and attribution.

This final acceptance supersedes earlier blocked/pending status statements in this chronological ledger. The final delivery remains app-08 plus skills-11. Existing deterministic, agent-operated and independent-review evidence remains unchanged, including preserved failed attempts. The closure message supplied no additional environment metadata or artifacts; no machine-observed platform results, OS/scaling values or new test runs are inferred. No acceptance checks remain open for this story under the user's explicit confirmation.
