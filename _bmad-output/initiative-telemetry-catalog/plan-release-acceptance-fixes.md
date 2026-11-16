---
title: 'Fix agent-operated release acceptance findings'
type: 'bugfix'
ticket: ''
created: '2026-11-16'
status: 'built'
baseline_revision: '2b03c5c96807425d15649c7754958e727f4d27d5'
route: 'oneshot'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: []
warnings: [multiple-goals]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Agent-operated acceptance found invisible singleton alignment series and Claude answers that omitted raw NULLs, overstated calibration evidence, and assigned unsupported confirmation times.

**Approach:** Render visible singleton markers, including coincident reference/target points; strengthen the shared skill's raw-history, evidence-relevance and timestamp guidance. Preserve earlier failed evidence and verify fresh installed behavior without claiming person acceptance.

</intent-contract>

## Implementation Notes

Oneshot: localized rendering, a small regression fixture and shared skill guidance, approximately 100 changed lines. User explicitly authorized fixes to the current uncommitted release work; retain that work rather than applying the workflow's clean-tree prerequisite to this continuation. Parent coordinates all Cargo commands.

Added unequal-radius singleton circles in `src/core/alignment_candidates.rs` and a normal-import/application regression in `tests/alignment_candidates.rs`. Multi-observation paths are unchanged. `skills/hawk-scope/query-contract.md` now requires complete scoped raw sequences including NULLs unless the requested subset is explicit. `knowledge-contract.md` ties claims to relevant evidence and requires actual clock-derived capture/confirmation times while preserving historical timestamps. No helper or knowledge storage behavior changed. Old singleton preview HTML must be regenerated for application with the new renderer's exact-report integrity check; accepted catalog evidence remains unchanged.

First fresh Claude recall with skills-08 still overclaimed empty provenance as independent calibration corroboration. Preserved that failed answer in `fixes-01/trials/reviewer/claude-4-answer.txt`. Tightened `skills/hawk-scope/SKILL.md` routing: recall/refinement resolves identity and scoped knowledge, then stops before telemetry-analysis steps unless new analysis is requested. Knowledge guidance now states what absence in metadata can and cannot establish. Fresh trials-02 use skills-09, app-08 and unchanged prompts; the first trial remains intact. This is a guidance fix, not a guarantee about arbitrary model answers.

## Plan Change Log

Final semantic review found Claude reused an operation identity after correcting a rejected request. Added a local pre-dispatch input binding in the shared knowledge helper, with explicit scope to identities submitted through this helper in the same evidence directory. Retain all prior failed transcripts; do not rewrite them as passes. Preserve the four original fixes and the successful renderer/semantic evidence. Verify create/update/retry through real installed commands and fresh confirmation conversations; unchanged recall/raw-history guidance and Rust bytes remain reusable.

## Review Triage Log

### 2026-11-16 — Quick review
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- Reviewer `review_acceptance_fixes` inspected the full baseline diff and surrounding code; no findings. No patches or deferrals from this review.

### 2026-11-16 — Review of remaining recall fix
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- Same reviewer inspected the refreshed diff; no findings. Confirmed recall routing preserves attributed confirmation updates and allows explicitly requested new telemetry analysis. The runtime-observed recall failure above triggered the correction, not a reviewer defect.

### 2026-11-16 — Operation binding review
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- `[medium]` `[patch]` Scanning legacy attempts could make a refused correction poison an original retry before any binding existed. Removed speculative legacy reconstruction; binding now exclusively records submissions through the new helper. Existing bindings remain authoritative, including after refused corrections.
- `[medium]` `[patch]` Parsing all prior dispatches could let one truncated file reject unrelated operations. Removed that scan; tests prove unrelated damaged dispatch files do not affect new bindings. Different concurrent first inputs yield one accepted binding.
- Reviewer rechecked the final guard diff and found no remaining findings. Scope limitation is explicit rather than implying cross-directory or old-helper enforcement.

## Verification

Focused singleton regression passed during the six-test candidate suite (remaining suite still running at review dispatch). `uv run --with playwright python C:/Users/wtoth/hawk-release-20261115/fixes-01/check_chart.py` passed offline Edge geometry checks; parent inspected `singleton.png`, including distinct coincident blue/orange marks and exact 42 values. `python -B -m unittest discover -s tests -p 'test_*.py'` passed 45 tests in 21.634 seconds. Logs and `test-source.json` are under external `fixes-01`; package build and fresh agents remain pending.

The complete `cargo test --locked --test alignment_candidates -- --test-threads=2` run passed all 6 tests, 0 filtered, in 122.47 seconds after a 78-second compile. This includes preview/application integrity, staleness, raw preservation, correlation rejection, reset semantics and the singleton regression. Browser Edge 157.0.4341.60 was offline; both before/after charts and their exact observations were visually inspected. Source fingerprint is retained in `fixes-01/test-source.json`. Product/test/guidance bytes have not changed since these checks; subsequent plan edits do not invalidate them.

After the remaining skill correction, the same Python command passed 45 tests in 10.488 seconds (`python-tests-02.log`, `final-source.json`). Rust and test bytes remain unchanged, so the six Rust results and singleton browser evidence remain valid. `cargo build --locked --release` passed in 3m05s, logged in `build.log` with build source inventory/hash in `build.json`; packaged app-08 differs from app-07 only in the executable. Skill package skills-09 contains the final three guidance changes. App-08's installed `verification/verify-comparisons.ps1 -PackageDirectory C:/Users/wtoth/hawk-release-20261115/app-08 -EvidenceDirectory C:/Users/wtoth/hawk-release-20261115/fixes-01/comparisons` passed 57 recorded CLI commands; the fresh installed chart passed offline Edge geometry and visual inspection (`check_installed_chart.py`, `installed-browser.json`, `installed-singleton.png`). Unrelated history/import/knowledge-storage code and runtime/helper bytes did not change; earlier coverage remains scoped to those unchanged paths rather than claiming all native/platform acceptance for this package.

The final operation guard changes `skills/hawk-scope/scripts/run_knowledge.py`, its contract and focused fixtures in `tests/test_agent_skills.py`. Final Python run: 47 passed in 11.097 seconds (`python-tests-04.log`, `guard-source.json`). The earlier 47-test run preceded the final no-poison refinement and is superseded. `python -B C:/Users/wtoth/hawk-release-20261115/fixes-01/check_operation_guard.py` passed seven installed helper/CLI checks with app-08 and skills-10: create, malformed rejection, changed-input pre-dispatch refusal, unchanged original, identical original retry, fresh-ID update and idempotent retry (no revision 3). Raw attempts/commands and assertions remain in `operation-guard/`. Rust bytes remain unchanged, so renderer/build/comparison results remain applicable. Final fresh confirmation runs use trials-03; trials-02 recall/raw-history semantic evidence remains separately identified, not relabeled as skills-10 runs.

Final type-sensitive equality correction prevents Python's `True == 1` from treating different JSON inputs as identical. Latest Python run supersedes earlier counts: **47 passed in 9.426 seconds**, `python-tests-05.log`, `final-guard-source.json`. `check_operation_guard.py skills-11 operation-guard-02` passed **nine installed checks**, adding a real CLI boolean-revision rejection and pre-dispatch refusal of its integer correction under the same identity. Final code review found no remaining findings. No Rust bytes changed after the successful six-test run/build/comparison/browser checks, so those remain valid.

Independent semantic review: trials-02 Codex phases 4/6 passed and phase 5 passed after retained save rejection. Claude 4 passed, 5 passed after two retained rejections, and 6 failed operational identity reuse despite semantically correct saved content. That failure is preserved. Trials-03 final confirmation: Codex passed first submission; Claude passed after explicitly disclosed malformed-request rejection and correction with a fresh operation ID. Both retain original scope/evidence, revision 2 and actual observed UTC times (`confirmation-checks-03.json`). These conversations used skills-10; final skills-11 differs solely in JSON type-sensitive guard comparison, exercised by fresh installed replay/unit evidence. No conversation is relabeled as another package. All installed skill bytes matched their claimed manifest. Exact final identities and remaining gaps are in external `fixes-01/RESULTS.md`, `final-delivery.json` and prior `agent-operated-01/RESULTS.md`.

## Auto Run Result

Status: built for the authorized acceptance fixes; release story 5.6 remains blocked on its separate acceptance obligations.

Implemented: singleton chart visibility and regression; scoped recall and evidence-relevance guidance; NULL-preserving raw-history guidance; real timestamp guidance; local immutable operation-input binding with focused retry/concurrency/type tests. Existing uncommitted release-handoff work was preserved and included in independent baseline-diff review.

Review: two medium guard findings patched; zero deferred/rejected findings; subsequent code review found none. Follow-up review recommendation false: no specific unverified risk remains from those patches; the guard's evidence-directory/old-helper boundary is explicitly documented and tests cover the reachable retry failures. Behavioral recovery and package-version caveats remain in the evidence report rather than being treated as code-review passes.

Verification: six Rust tests, 47 final Python tests, release build, 57 installed comparison commands, two offline browser inspections, nine final installed guard checks and independently reviewed affected conversations. Every required fix check has passing evidence with the compatibility boundaries above. Person acceptance, remaining native edge cases, clean-host and other platforms are not waived or claimed. No push.

- `cargo test --locked --test alignment_candidates -- --test-threads=2`: existing candidate/apply/staleness cases plus a singleton fixture; emitted HTML must show both series in an actual offline browser, with exact observations unchanged.
- `python -B -m unittest discover -s tests -p 'test_*.py'`: shared skill/package callers remain green after final changes.
- Build updated desktop release and package into new external directories. Run fresh installed Claude recall/refinement/variation phases on independently prepared fixtures using unchanged prompts, retain full evidence, independently review NULL preservation, relevant calibration attribution and real timestamps. Codex also receives the shared guidance, so rerun affected phases there.
- Existing app-07 evidence remains historical; no new package is declared fully accepted by transitive reuse of changed product behavior. Record exact source fingerprints, logs, counts and remaining gates.
