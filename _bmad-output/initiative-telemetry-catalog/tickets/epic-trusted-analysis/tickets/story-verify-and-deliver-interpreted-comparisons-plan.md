---
title: 'Verify and deliver interpreted comparisons'
type: 'chore'
ticket: 7
created: '2026-11-14'
status: 'built'
baseline_revision: '8983d2ba9753bf863f458bd847562ade6739399a'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md', 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md']
warnings: [oversized]
deferred:
  - summary: >-
      Person-performed installed desktop acceptance remains pending.
    evidence: |-
      Ticket 3.7 requires a person to verify the installed comparison journey. Automated evidence passes, but native-acceptance.json has no tester/date/results. Completion requires actual human checklist evidence tied to the reviewed package.
    location: >-
      docs/interpretation-handoff.md:135
    severity: medium
---

<intent-contract>

## Intent

**Problem:** The implemented mapping, alignment and query increment lacks a bundled integrated comparison verifier and consolidated Epic 4 handoff. Story 3.7 requires installed Windows CLI and person-performed desktop evidence.

**Approach:** Package existing application with a bounded exact-row comparison verifier and current API handoff. Verify renamed signals, reviewed offsets, uncertainty, resets, stale apply and recovery through the installed executable. Prepare directly usable native checklist and record actual tester/evidence separately; pending human acceptance must never become an automated pass.

## Boundaries & Constraints

**Always:** Preserve schema 5, payload layout 1, archive 4, robot isolation, snapshots, raw timestamps and independent literal expected results. Use tiny normal-import fixtures, fresh disposable paths, 30-second command budgets, adjacent runtime with overrides cleared. Retain Windows development and opt-in Linux/macOS release definitions. Record canonical revision and artifact hashes. Sessions remain separate timelines.

**Never:** Invent human acceptance, real-capture accuracy, network isolation, clean-host or Linux/macOS execution. Add no product features or relaxed budgets/tests. Do not edit ticket entries or predecessor plans.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Renamed comparison | Two sessions; old/new integer fields; three sources including reference/target in session B | Discovered shared name returns literal ordered values/origins and attribution; raw unchanged | Assert equivalence, no inferred identity |
| Preview/correction | Target segment 0 offset -100 us | Preview leaves rows unchanged; reviewed apply changes placement/session times; null uncertainty | Validate candidate/digest/report |
| Stale candidate | Mutation after preview | Apply refuses without changing rows; fresh preview applies | Assert stale_candidate |
| Reset | Target timestamps regress | New segment unplaced, null session time, no pre-reset carry | Assert exact value/origin absence |
| Recovery | Regenerate and backup/restore | Exact analytical/raw rows, names, placement and original hashes survive | Fail any changed oracle/hash |

</intent-contract>

## Code Map

- scripts/package_application.py: relocatable runtime/CRT and manifest packager.
- scripts/verify-installed.ps1: preserve existing catalog verifier; reuse isolation/manifest approach.
- scripts/verify-interpretation.ps1: tiny WPILog writer/deadline wrapper; current check is checkout-bound without mappings/candidates.
- tests/cli.rs::cli_candidate_preview_apply_and_exact_rows: CLI candidate/digest/report flow. tests/common/query_consistency_fixture.rs: provenance/manual offset oracle patterns.
- src/core/alignment_candidates.rs: reference/target must share session. Three sources across two sessions needed.
- docs/catalog-handoff.md: historical contracts through 3.5. README.md: obsolete schema-2 delivery sentence.
- .github/workflows/build.yml: Windows default, manual all-platform release matrix.

## Tasks & Acceptance

**Execution:**
- [x] tests/fixtures/comparison-expected.json and scripts/verify-comparisons.ps1 — independent literal oracle and installed verifier; save SQL/reports/operation evidence and native acceptance inputs.
- [x] docs/interpretation-handoff.md, docs/catalog-handoff.md, README.md — current discovery/query/mapping/alignment/recovery contracts and concrete native journey; correct stale schema wording and link delivery docs.
- [x] scripts/package_application.py, .github/workflows/build.yml — bundle verifier/oracle/handoff; run Windows verifier and upload evidence; preserve release targets.
- [x] This plan — record evidence, review, limitations and native tester outcome.

**Acceptance Criteria:**
- Given a relocated Windows package, when its bundled verifier compares two sessions across a rename and reviewed offset, then complete raw/analytical rows and provenance match literal expectations, including uncertainty/reset boundaries.
- Given a candidate invalidated by mutation, when apply runs then it refuses without changing rows and fresh preview/apply succeeds.
- Given verified data, when packaged regeneration and backup/restore run then rows, names, placement and original hashes remain identical.
- Given the packaged handoff, when an Epic 4 implementer follows it then current discovery names, result encodings, snapshot semantics and compatibility obligations are available without resolving superseded history.
- Given the package and generated SQL/library, when a person performs the documented desktop/CLI journey then tester/date/artifact identity/results establish native acceptance. Until supplied this criterion remains pending and the story is not complete.

## Implementation Notes

Full route: estimated 250–400 lines over multiple delivery surfaces. No production API changes expected. Predecessor 3.6 is built with 24 selected regressions passing and no deferred cleanup; its accounting/continuity constraints carried forward. User explicitly authorized continuing on master after initial branch halt; only initial untracked file was this workflow's blocker plan.

## Plan Change Log

## Review Triage Log

### 2026-11-14 — Quick review
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - [medium] [patch] Failed command evidence was omitted on timeout or invalid/missing JSON. Inspection confirmed throws occurred before operations.Add. Moved evidence persistence into finally with raw stdout/stderr, timeout and diagnostic fields; focused fake-executable checks passed timeout, invalid JSON, empty output, success and expected refusal. Literal oracle and budgets unchanged.
  - [medium] [defer] Person-performed desktop acceptance remains unmet: no tester/date/results were supplied and generated native-acceptance.json is pending. This is an existing external ticket gate, not a code defect or substitute for automated checks. Prepared package, libraries, SQL, reports and checklist; keep story acceptance pending until actual human evidence is supplied.

## Verification

- cargo build --locked --features desktop
- python -m py_compile scripts/package_application.py
- python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-candidate-20261114 (fresh suffix if occupied).
- Run bundled verify-installed.ps1 and verify-comparisons.ps1 with -PackageDirectory pointing at relocated package and separate fresh external evidence directories. Each matrix row must pass. Do not change expectations merely to match output.
- cargo fmt --all -- --check
- git diff --check
- Inspect platform definitions and package manifest hashes. Human checklist is a separate pending acceptance gate, not an automated command. No Linux/macOS execution claim.


## Implementation evidence (2026-11-14 local / 2026-11-15 UTC)

- Added the bundled installed verifier and independent nine-observation literal oracle. Three normal-import sources span two sessions; shared-name discovery, exact integers/equal-time updates, local carry/origins, reviewed -100 us placement with null uncertainty, reset absence, preview immutability, stale refusal and fresh apply all passed. Both aliases match the same literal expected rows.
- Complete raw/analytical relation results, mapping tables, alignment tables, stable source metadata and managed-original hashes survive regeneration and backup/restore. External disposable input paths are unavailable before recovery. Source revision/publication bookkeeping legitimately advances on regeneration and is excluded from the stable metadata projection.
- Added current Epic 4 handoff and directly usable native acceptance checklist; updated historical handoff links and stale README schema wording. Package bundles the verifier/oracle/handoff. Windows CI executes it and uploads evidence even on failure; opt-in Linux/macOS release definitions remain intact. No product API/storage changes.
- `cargo build --locked --features desktop` passed (13.69 s); Python compile check, `cargo fmt --all -- --check`, oracle shape validation and `git diff --check` passed.
- Final comparison package: `C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-candidate-20261114-c`. Evidence: `C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-comparison-20261114-c/verification.json` and adjacent `operations.json`, SQL, requests, reports, original/restored libraries and pending `native-acceptance.json`.
- Comparison run passed 57 commands, maximum 6.1788327 seconds, with every 30-second deadline unchanged. Runtime overrides cleared; working directory/evidence/package all outside checkout. Runtime reports DuckDB v2.0.0, SQLite 3.54.1 and WAL.
- Canonical packaging revision: `8983d2ba9753bf863f458bd847562ade6739399a`; packaging source modified: true. Candidate manifest SHA-256: `4CB273B4E5112D2AC5FB8D1979BC1B40DD8DBE2A29FE41E351ADD6C4C07E7D30`. Executable SHA-256: `3F9E5F576DBFB80ABAAD14130E38492A5CE0DE6534E5CABC6A22A44330C83287`. Manifest records all bundled-file hashes; verification records fixture/original hashes.
- Earlier disposable attempts `...-a` and `...-b` are retained as failed verifier-development evidence: A incorrectly queried the discovery-only `signal_names` as an SQL table; B compared mutable source revision/publication bookkeeping. Corrected the verifier's metadata queries, without changing literal expectations, budgets or production behavior. Final C reran the complete matrix from fresh paths.
- Person-performed native acceptance: **pending**, tester/date/results absent. No agent desktop run, real-capture alignment accuracy, network isolation, clean-host acceptance or Linux/macOS execution is claimed. Story remains in progress until the required human record is supplied. Independent review remains for the parent workflow.

- Preserved bundled `verify-installed.ps1` passed sequentially on candidate C: 86 operations, maximum 4.8706776 seconds. Evidence: `C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-installed-20261114-c/verification.json` and `operations.json`. Public synthetic fixtures only; no private capture execution. Final whitespace check passed.

## Post-review verification

The parent independently read the complete implementation diff, inspected both candidate C summaries and the operation outcomes, and verified all packaged file hashes. The only nonzero comparison exit was the intended stale_candidate refusal. No matching ticket-7 run document was found in the initiative/epic run folders.

The Quick review patch now records every started operation in finally, including timeout and invalid/empty JSON failures, stdout/stderr and diagnostic. Focused fake-process evidence lives at C:/Users/wtoth/AppData/Local/Temp/hawk-comparison-failure-check-37415adab4a24af8a9b71b7932da0db0. Five cases passed (success, expected refusal, invalid JSON, empty output, timeout); the unchanged deadline terminated the sleeping process after 30.018 seconds and preserved its partial output.

Rebuilt and repackaged the reviewed script into C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-candidate-20261114-d. Build, Python syntax and formatting passed. This is the final candidate, superseding C for human acceptance. Final manifest SHA-256: CF1B584B46FA67332293CECA26A7175D6B06BBE811850BA1748DB55FB8B4069F. Executable unchanged: 3F9E5F576DBFB80ABAAD14130E38492A5CE0DE6534E5CABC6A22A44330C83287. Canonical packaging revision remains 8983d2ba9753bf863f458bd847562ade6739399a with modified sources explicitly recorded.

Final comparison verification passed all 57 operations, maximum 6.0649453 seconds. Evidence: C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-comparison-20261114-d. Matrix audit: renamed comparison and alias rows passed; preview immutability and -100 us correction passed; stale refusal and fresh application passed; reset/null-origin oracle rows passed; regeneration and restore literal/full-row/table/hash comparisons passed. No matrix test was skipped. The native checklist remains an external human acceptance gate, never an automated pass.

Final preserved catalog verifier passed 86 operations, maximum 4.6499244 seconds, against the same candidate D manifest. Evidence: C:/Users/wtoth/AppData/Local/Temp/hawk-scope-3-7-installed-20261114-d. Parent revalidated every packaged file hash. Final whitespace check passed.

## Auto Run Result

Status: built — implementation and automated installed verification complete; story acceptance remains pending the explicit person-performed native check.

Implemented the integrated comparison delivery verifier, independent exact-row oracle, current Epic 4 handoff and reproducible packaged acceptance inputs. Windows package/CI now include and execute the comparison verifier while retaining Linux x64/Apple Silicon release definitions.

Files changed:
- scripts/verify-comparisons.ps1 — bounded installed comparison, stale-candidate and recovery checks with success/failure evidence.
- tests/fixtures/comparison-expected.json — independent literal raw/before/after rows and provenance.
- scripts/package_application.py — bundle verifier/oracle/current handoff.
- .github/workflows/build.yml — execute Windows comparison and retain evidence.
- docs/interpretation-handoff.md — current API/compatibility contract and native checklist.
- docs/catalog-handoff.md and README.md — current delivery links and corrected schema wording.
- This plan — intent, implementation, review, verification and outstanding human gate.

Quick review: 2 medium findings. Applied 1 medium patch for missing failed-command evidence; deferred 1 external human acceptance requirement. Rejected findings: none. Patched counts: high 0, medium 1, low 0. Follow-up review recommended: false; no unresolved implementation risk identified.

Verification: final relocated candidate D passed 57 comparison and 86 catalog commands, all matrix cases, five focused failure/success wrapper checks, desktop build, Python syntax, formatting, manifest hashes and whitespace. Literal expectations and deadlines unchanged. Parent read staged diff and post-review patch. Prior disposable failed verifier-development attempts remain disclosed above.

Remaining acceptance: a person must use candidate D and its comparison evidence, complete the native checklist, and supply tester/date/package identity/results. Automated checks do not establish that gate. No agent native UI run, real-capture timing accuracy, offline network isolation, clean-host or Linux/macOS execution is claimed. No production API/storage changes. Commit locally without pushing.
