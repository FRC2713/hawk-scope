---
title: Verify and deliver readable SQL
type: chore
ticket: 12
created: '2026-11-17'
status: built
baseline_revision: 7e1a6e3b01acb400109e4580e8983635abdc84c7
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: true
context: []
warnings: []
deferred:
  - Person-performed installed four-task desktop and CLI journeys
  - Unfamiliar reviewer readability answers and the follow-up review of that procedure
  - Fresh installed Claude Code and Codex conversations with transcripts
  - Person-performed native DuckDB attachment before and after relocated restore
  - Separate 3.7 owner decision
  - Repackaged candidate and installed verifier run for the typed signal registry changes
---

<intent-contract>

## Intent

Deliver the current-format installed Windows acceptance increment described in story-verify-and-deliver-readable-sql.md beside this plan. The owner retired all legacy and existing-library upgrade checks. Record actual human and agent acceptance separately from automated evidence. Full regression is deferred.

</intent-contract>

## Code Map

Reuse literal oracles and small duplicate-label fixture from tests/test_readable_consumers.py, scripts/verify_agent_skills.py and the packaged native reader. scripts/package_application.py bundles verification assets. Use current commands for backup and relocated restore. No production changes.

## Tasks & Acceptance

- Add a bundled delivery verifier and operator instructions for the four tasks, with persistent small library, editable SQL, independent expected results, actual outputs, candidate identity and evidence for the remaining human journeys.
- Build and package Windows desktop/CLI and both skill layouts via existing scripts. Exercise packaged paths including a separate native reader before and after current-format relocated restore. Record commands, counts and outputs.
- Check linked predecessor evidence for publication, reader safety, recovery and performance. Record applicability or gaps. Preserve separate 3.7 owner decision.
- Given the package and fixture, when a tester runs the four tasks, then SQL and results can be checked against the literal oracles on desktop, CLI and both fresh agents. Given the restored library, when attached in a fresh native process, then both surfaces reproduce expected rows. Given outstanding human or unavailable runtime evidence, when recording results, then missing checks remain explicitly pending.

## Implementation Notes

Full route for cross-surface packaging, operator materials and verifier. Keep changes story-specific.

## Plan Change Log

The owner resolved the former planning blocker by deferring all legacy and existing-library upgrade work.

2026-11-21: The owner deferred all human acceptance listed in frontmatter `deferred`. The typed signal registry and incremental publication work, metadata version 12, changed production code after candidate 04. Candidate 04 evidence therefore describes baseline 7e1a6e3, not the committed code. A new candidate must be packaged and verified before the deferred human journeys run.

Automated evidence for that code change: `cargo test --all-targets --no-fail-fast -- --test-threads=4` on the committed working tree. 291 passed, 0 failed, 2 ignored (private fixtures). Under default parallelism, 12 library tests hit operation deadlines and passed alone. `tests/test_readable_consumers.py` and the packaged delivery verifier were not rerun.

## Review Triage Log

Quick review reported four findings, all medium and patched.
- Restore could read original files. The verifier now hides them through restore and native reads and returns them even on failure.
- Removing a predicate or ordering clause could preserve fixture rows. Explicit task clause checks now cover that case.
- Equal JSON row values could hide changed SQL types or column names. All five surfaces now check ordered schema against independent expectations.
- Task descriptions disclosed answers to the unfamiliar reviewer. The guide now separates the reviewer prompts and the operator oracle.

## Verification

Run the bundled story verifier against a fresh package. Record package location and identities, source state, counts and logs. Only run affected checks.

### Initial Windows candidate and affected checks

Delivery root `$d = 'C:/Users/wtoth/hawk-delivery-312-20261117-130215'`. Candidate 03 is the paired `app-03` and `skills-03`. The persistent current-format trial is `trial-03`. Build and packaging ran in the checkout on Windows 11 build 26200, x64 MSVC, Rust 1.96.0, Python 3.14.2. CLI and helper children ran outside the checkout with HAWK_SCOPE_RUNTIME cleared. Default features include desktop; .cargo/config.toml sets one build job.

| Command | Evidence |
|---|---|
| `cargo build --locked --release` | One release executable built, exit 0, 2m39s. `$d/build.log`, `$d/build.json`. |
| `python -B scripts/package_application.py --binary target/release/hawk-scope.exe --build-evidence "$d/build.json" --output "$d/app-03"` | One app assembled. SHA-256 of executable `0e89dbb062becf796111ae7fefd5606e29e3791c6dd45b04a8654d45d06924f2`; app manifest `8ddb5fd8f54807eb2105ab4ed8548438a8c6d402bb4507f676c8465afa4f7326`. |
| `python -B scripts/package_agent_skills.py --output "$d/skills-03"` | One shared skill assembled for installation into both project layouts. Manifest `1aba505fdf1dc1c3e0bdaad69c68b04c6430fee1d6e35f679f59cf435bd8ee5e`. |
| `python -B -m unittest discover -s tests -p test_readable_consumers.py -v` | 2 executed, 2 passed in 94.672s, exit 0; `$d/consumers.log`. Uses existing debug binary. Test inputs match initial packaged source inventory `b02c863e8eab30937e4621b4dc8e7a215e17c411a75e1b3a293aa7edfe7e08af` and are unchanged in 03. |

Source baseline `7e1a6e3b01acb400109e4580e8983635abdc84c7`. Tracked and untracked content fingerprints from package_agent_skills.source_state(): build `6d745de01220ee1a13fbaccc7ea6b732e4ae298bc27c63d7f7fc58b5948d8f25`, candidate 03 packaging `1d080e69f74824f6edf061f8a0b93206bd4f24d9c7b5287993ae18ab47b532ed`. The build predates story-specific verifier, fixture and guide edits. Rust inputs did not change. Package manifests preserve full per-file SHA-256 maps, including untracked files. Later evidence/plan updates do not identify new executable inputs.

Development attempts retained under the same root. First installed run passed 20 task comparisons and 20 direct CLI operations. A subsequent runtime probe on an uninitialized library failed before the tasks (`trial-02.log`). Candidate 03 initializes the fixture before reading runtime diagnostics. The operator guide uses the verified `catalog robots` command.

### Predecessor evidence and applicability

- 3.13 durable raw publication: four passing native tests with ordinary external attachment, exact rows, held-reader schema/rows and rollback in `_bmad-output/initiative-telemetry-catalog/evidence/external-raw/external-raw-tests-verified.log`. Current-format rerun at the compatibility-removal increment records those four passes in `_bmad-output/verification/remove-legacy-compatibility/desktop-integration-rest.log`.
- 3.14 publication failure and snapshot integrity: two damaged-graph/ownership rejection cases in `_bmad-output/verification/story-3.14/publication.log`; the current-format integration-rest log separately records all three external analytical cases passing, including held native snapshots across interpretation/alignment changes. Integrated publication, maintenance and recovery code and their Cargo dependencies are unchanged since 6730d84. Subsequent core changes concern generated SQL and a CLI query error diagnostic.
- 3.15 external-reader safety: two native processes/interrupt cases passed in `_bmad-output/verification/story-3.15/external-maintenance.log`. The same held-reader maintenance case passed in the current-format integration-rest log; its isolated interrupt/release case passed in `desktop-integration-timing.log` in that folder. These specifically exercise unregistered readers.
- 3.16 repair/recovery: `_bmad-output/verification/story-3.16/review-unpublished-commit.log` and `review-fresh-validation.log` each record one passing failure/retry case. The current-format integration-rest log records `native_repair_archive_and_managed_regeneration` passing; that log also records a separate old-metadata fixture failure (subsequently corrected in `external-old-metadata-fix.log`). The entire run is not claimed as a pass. Current-format damaged publication and uncertain-commit repair checks passed in `desktop-all-independent.log`. Legacy upgrade cases fall outside this increment.
- Performance: `_bmad-output/verification/story-3.14/durable-read-measurements.log` contains one passing measurement test with one-session, several-session, 12-field and eight-robot profiles, including planning, execution, memory and scan evidence. `external-wide.log` records the separate bounded wide test passing. These are historical fixture measurements, not new package timings. No changes to the measured execution strategy in 3.12.
- 3.10 exact history and desktop: `_bmad-output/verification/story-3.10/cli-final.log` and `desktop-click-final.log` each show one passing fixture with actual CLI history and rendered/copied desktop drafts respectively. No committed implementation changes since f726773. Previously automated desktop interaction remains distinct from person-performed acceptance.
- 3.7 requires its own owner decision. The 3.7 plan records candidate D's automated checks and an outstanding native checklist. No decision or new human result was supplied. The 5.6 record stays separate.

### Acceptance disposition

The operator starts with `app-04/docs/readable-sql-handoff.md` and fills in `trial-04/acceptance.json`. Person-performed four-task Windows desktop/CLI journeys, unfamiliar reviewer's answers, fresh Claude Code and Codex conversations with history reuse, and person-performed native attachments before/after restore are pending. No transcripts, tester sign-offs or 3.7 owner decision were supplied. Linux/macOS release verification and full regression remain deferred by scope.

### Pre-review installed verifier

`python -B "$d/app-03/verification/scripts/verify_readable_delivery.py" --application "$d/app-03" --skills "$d/skills-03" --output "$d/trial-03"` exited 0. Four tasks × five surfaces = **20/20 exact, complete result comparisons**: packaged CLI, Codex helper, Claude helper, four independent native processes on the original, and four on the relocated restore. The native reader required DuckDB 2.0.0 and verified engine and both extension hashes; discovery contained the expected raw and analytical columns. The 21 direct CLI operations include setup, runtime, discovery, exact history reads, backup and restore. Ten additional helper invocations (discovery plus four queries in each layout) and eight separate native invocations have their own command/output logs. No human/agent conversation count is included.

Intermediate evidence: `$d/windows-candidate-03.zip` retains 54 files including build record and log, paired manifests, both test outputs, exact editable SQL, CLI operation log, helper and native JSON, expected vs observed rows, runtime, pending acceptance template and failed candidate 02 log. The persistent libraries and application remain under the delivery root. Debug executable used by the two focused Python tests: SHA-256 `039c531ce5b769bcdd4f35987babe3ef4e47425cfe164b50e30d3a6a00bc5004`. Full regression intentionally deferred; required person/owner journeys remain open.

### Reviewed Windows candidate 04

The final package pair is `$d/app-04` and `$d/skills-04`. The trial path is `$d/trial-04`. Reused the verified release executable and build record because review changed only verification code, its literal oracle, focused tests and the operator guide. Same Windows, Rust and Python environment as above. Baseline 7e1a6e3; both packaging source maps, including untracked inputs, hash to `32ae29925f99ace941946c0eabb0c24c652616b11739853ab68c841e54ff1888`.

- `python -B scripts/package_application.py --binary target/release/hawk-scope.exe --build-evidence "$d/build.json" --output "$d/app-04"` built one fresh package, exit 0. App manifest SHA-256 `c68bc5f3b6b6eb5abbed18eded6e01a8767208c720f5b0e74a2474b45429b704`.
- `python -B scripts/package_agent_skills.py --output "$d/skills-04"` built one fresh skill bundle, exit 0. Skill manifest SHA-256 `f4a90a5c924ff1052766ebdf1dd359e314aac6ac2eebfd644102a06156dcc692`.
- SQL validation now checks exact relation, session/source scope, sparse raw filter, comparison grouping/average and ordering for each task. Each of the five surfaces must also match independent ordered column names/types and rows. A fresh archive restores with the original library and both input logs renamed. Their original paths remain inaccessible through the last native read and are returned on exit. The unfamiliar reviewer's prompt includes only neutral questions, copied statements and published discovery.
- `python -B -m unittest discover -s tests -p test_readable_consumers.py -v` ran 5 tests, all passed in 96.194s, exit 0; `$d/consumers-04.log`. Includes four rejected scope/order mutations, name/type mutations on both result representations, restoration on injected failure and partial move, both installed helper layouts and the native nonfinite case.
- `python -B "$d/app-04/verification/scripts/verify_readable_delivery.py" --application "$d/app-04" --skills "$d/skills-04" --output "$d/trial-04"` passed **20/20 ordered schema-and-row checks**, 21 direct CLI operations, 10 installed helper calls, 8 fresh native calls. Exit 0; `$d/trial-04.log`. The independent mid-run path observation `$d/isolated-04.json` shows the three original paths absent and their renamed paths present. After completion all originals were present and no .unavailable path remained.
- Final portable evidence `_bmad-output/verification/story-3.12/windows-candidate-04.zip` replaces the intermediate candidate 03 archive. All 56 files passed ZIP CRC verification. Archive includes both source manifests, exact build/command logs, expected schemas and rows, all actual results, pending human record and the isolation observation. No new broad regression run; the four review fixes affect verification only.

## Auto Run Result

Built and verified Windows candidate 04. The application packager bundles the delivery verifier, literal task oracle and operator guide. The consumer tests cover the shared oracle and verifier failure paths. The candidate evidence archive and this plan record the automated outcomes. Four medium review findings patched, zero rejected or deferred. Follow-up review recommended for how the revised blind readability procedure performs with an unfamiliar reviewer. Five focused tests and 20 packaged comparisons passed. Final human acceptance, live agent conversations and the separate 3.7 owner decision remain pending.
