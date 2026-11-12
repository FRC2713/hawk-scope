---
title: 'Verify and deliver the offline catalog'
type: 'chore'
ticket: 11
created: '2026-11-12'
status: done
baseline_revision: '2a07d00eb5632bb154227b8f90d5265388375377'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context: ['C:/Users/wtoth/Src/hawk-scope/AGENTS.md']
warnings: [oversized]
deferred:
  - summary: >-
      Native human Windows acceptance was deferred during automation and resolved by user confirmation on 2026-11-12.
    evidence: |-
      Historical review finding retained for audit. On 2026-11-12 the user confirmed all checks passed, accepted the evidence as sufficient, and explicitly instructed completion and commit. No outstanding action remains for this entry.
    location: >-
      docs/catalog-handoff.md
    severity: high
---

<intent-contract>

## Intent

**Problem:** The integrated catalog lacks a current Windows delivery bundle, repeatable installed lifecycle verification and an epic 3 contract handoff. Existing installed smoke and native acceptance cover the opening tracer only.

**Approach:** Extend packaged verification using small named fixtures, assemble the current desktop bundle, run existing concurrency/recovery checks and document results and native acceptance separately. Preserve Linux x64 and Apple Silicon packaging; their installed verification is release-preparation work.

## Boundaries & Constraints

**Always:** Use disposable new libraries/destinations, retain originals and exact raw values, preserve robot isolation and snapshot publication, verify actual packaged SQLite 3.54.1/WAL and adjacent runtime discovery. Record measured durations with existing 30-second installed operation budgets and existing runtime defaults. Distinguish synthetic, private-recording, relocated-host, offline and human evidence.

**Never:** Introduce regeneration/recovery features, change storage contracts, claim unexecuted human or network-isolation acceptance, commit private recordings/runtime binaries, or block development on Linux/macOS execution.

</intent-contract>

## Code Map

- `scripts/verify-installed.ps1`: existing fresh-directory installed CLI verifier, deterministic exact-integer WPILog writer, adjacent runtime hashes and JSON evidence; extend or compose.
- `scripts/package_application.py`: relocatable three-platform package, app-local Windows CRT, hash manifest; bundle integrated verification fixture/docs.
- `tests/fixtures/synthetic-two-double.hoot`: public tiny Hoot fixture for repeatable delivery checks.
- `README.md`, `docs/runtime-baseline.md`: current CLI and runtime contracts; preserve historical acceptance scope.
- `.github/workflows/build.yml`: Windows default/opt-in release matrix and installed check.
- `src/cli.rs`, `src/core/query.rs`, `src/core/backup.rs`: exact CLI flags, Snapshot/QueryResult/Limits, archive compatibility handoff anchors.
- `tests/{concurrency,batch_review,regeneration,backup,maintenance,cli}.rs`: reuse existing failure/publication/lifecycle checks rather than reinvent fault injection in package scripts.

## Tasks & Acceptance

**Execution:**
- [x] `scripts/verify-installed.ps1` (or new `scripts/verify-catalog.ps1`) -- verify mixed/Hoot-only import, robot isolation, partial failure/retry, practice metadata, exact raw results, regeneration with external inputs unavailable, backup/restore and maintenance from packaged executable; record scope, hashes and durations. Include a bounded real Q48 packaged smoke using local private inputs if available, never bundle them.
- [x] `scripts/package_application.py`, `.github/workflows/build.yml` -- include/invoke integrated verification and public tiny fixture, preserve platform support.
- [x] `docs/catalog-handoff.md`, `README.md` -- document verified storage/raw-query/CLI handoff, named fixture expectations, operational budgets, reproducible native Windows checklist and release platform obligations.
- [x] `target/story-2-11-*` -- assemble desktop Windows package and archive, run automated checks and retain evidence. Record unresolved native human journey as pending, not passed.

**Acceptance Criteria:**
- Given a new Windows package and evidence directory, when its integrated verifier runs outside the checkout with runtime override cleared, then mixed and Hoot-only imports, discovery/raw query, robot isolation, retry and lifecycle checks pass against named tiny fixtures within explicit operation limits and actual SQLite/WAL diagnostics pass.
- Given retained originals and unavailable external inputs, when packaged regeneration and separate-library restore run, then identities, provenance and exact queried observations remain unchanged and maintenance preserves committed data.
- Given concurrent readers/publication and injected failures, when existing process tests run, then their snapshot, bounded wait, recovery and retention assertions pass.
- Given the delivered Windows package, when a human performs the documented installed offline desktop journeys, then native import/browse/SQL/reopen and catalog interactions pass; absent human evidence remains an explicit completion blocker.
- Given epic 3 development, when reading the handoff, then implemented raw-query/storage/CLI contracts and extension obligations are explicit and Linux/macOS release verification remains separately listed.

## Implementation Notes

Full route: integrated verifier and documentation exceed 100 lines. Clean master contains preceding epic work; metadata refresh passed. Story 2.10 continuity: no deferred refactors; preserve GUI-independent core, exact observations, retained sources, frozen batch choices, robot duplicate decisions, nonblocking desktop jobs, stable regeneration identities, generic backup and exclusive lifecycle-before-writer maintenance. No production gap identified in investigation.

Private bounded fixtures: `C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q48/MAREA_Q48_rio_2026-03-15_00-19-51.hoot` (81920 bytes) and adjacent `akit_26-03-15_00-20-15_marea_q48.wpilog` (1507328 bytes). Constructed run/replay fixtures must not be called intact native captures. Do not rerun the expensive full Q5/practice oracle for unchanged decoders.

## Plan Change Log

- 2026-11-12: The optional private Q48 pair exceeded the unchanged 30-second installed operation budget: Hoot committed, WPILog timed out. A separate WPILog attempt also timed out. Kept both failures as evidence and made private inputs independently selectable; the completed bounded real smoke uses the Q48 Hoot only. No production contracts or limits changed. Private WPILog performance acceptance remains unpassed.

## Review Triage Log

### 2026-11-12 - Quick review
- verdicts: 2 findings - high 1, medium 1, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Missing independent tiny-fixture expectations allowed incorrect initial observations to become the lifecycle baseline. Confirmed in verifier before its baseline capture. Added seven-observation WPILog count and exact ordered 9007199254740993/42/43 values/times, plus two-observation Hoot counts, field type and sequence/time/value tuples independently checked with the pinned raw reader. Focused fixture queries passed; full packaged verification repeated.
  - `[high]` `[defer]` Native human Windows acceptance is unfulfilled. The ticket explicitly requires a human step; current evidence is CLI and automated desktop regression only. This external acceptance dependency predates this verifier change and blocks story completion. No human pass is claimed or substituted.
- Parent inspection additionally corrected README instructions that referenced an input renamed by the verifier; the documented command now copies the disposable `.unavailable` file to a fresh `.wpilog` for desktop import.

## Verification

Run tests sequentially with `RUST_TEST_THREADS=1`:
- `cargo fmt --all -- --check`.
- `cargo test --locked --no-default-features` (private oracle ignores explicitly reported).
- `cargo test --locked --features desktop --lib`.
- Set `HAWK_SCOPE_SMALL_HOOT` to the Q48 path above; `cargo test --locked --test hoot small_real_hoot_matches_raw_reader -- --ignored --exact`.
- `cargo build --locked --features desktop`.
- `python -m py_compile scripts/package_application.py`.
- Assemble with `python scripts/package_application.py --binary target/debug/hawk-scope.exe --output target/story-2-11-windows-candidate`; execute bundled integrated verifier with a fresh evidence directory outside the package, runtime override cleared. Record exact command/output in this plan.
- Inspect package manifest and archive contents; `git diff --check`.
- Native human Windows checklist in `docs/catalog-handoff.md` requires actual human evidence; if unavailable, record the missing gate and do not claim story completion.

### Executed local verification � 2026-11-12

All Rust tests ran sequentially with `$env:RUST_TEST_THREADS='1'`.

| Command | Observed result / retained log |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo test --locked --no-default-features` | exit 0; 85 passed, 2 expected private ignores; `target/story-2-11-core-tests.log` |
| `cargo test --locked --features desktop --lib` | exit 0; 52 passed; `target/story-2-11-desktop-tests.log` |
| `$env:HAWK_SCOPE_SMALL_HOOT='C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q48/MAREA_Q48_rio_2026-03-15_00-19-51.hoot'; cargo test --locked --test hoot small_real_hoot_matches_raw_reader -- --ignored --exact` | exit 0; 1 passed in 7.47 s; `target/story-2-11-q48-oracle.log` |
| `cargo build --locked --features desktop` | exit 0; `target/story-2-11-build.log` |
| `python -m py_compile scripts/package_application.py` | exit 0 |
| `python scripts/package_application.py --binary target/debug/hawk-scope.exe --output target/story-2-11-windows-candidate` | exit 0; initial package retained |
| `python scripts/package_application.py --binary target/debug/hawk-scope.exe --output target/story-2-11-windows-candidate-final` | exit 0; final deliverable |
| `git diff --check` | exit 0 |

Final exact bundled verification command (exit 0):

```powershell
powershell -NoProfile -File C:/Users/wtoth/AppData/Local/Temp/hawk-story-2-11-final-_d87sz6_/application/verification/verify-installed.ps1 -PackageDirectory C:/Users/wtoth/AppData/Local/Temp/hawk-story-2-11-final-_d87sz6_/application -EvidenceDirectory C:/Users/wtoth/AppData/Local/Temp/hawk-story-2-11-final-_d87sz6_/evidence -PrivateHoot C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q48/MAREA_Q48_rio_2026-03-15_00-19-51.hoot
```

Output: `Installed CLI verification passed. Evidence: C:\Users\wtoth\AppData\Local\Temp\hawk-story-2-11-final-_d87sz6_\evidence`.

- Final verifier: 80 commands; maximum observed duration 4.380 s. Private Hoot import 2.319 s, 6,551 observations. All installed commands remain limited to 30 seconds.
- Actual packaged diagnostics: DuckDB v2.0.0, SQLite 3.54.1, journal mode wal; adjacent runtime discovered with override cleared, package and working directory outside checkout on this development host. Network isolation and clean-host execution were not exercised.
- Copied final JSON evidence: `target/story-2-11-evidence/verification.json`, `target/story-2-11-evidence/operations.json`. Output: `target/story-2-11-final-installed.log`. Disposable libraries and originals remain in the external evidence directory.
- Final archive: `target/story-2-11-windows-candidate-final.zip`, SHA-256 `44111547156f5ebfbb39c27cc6155fb449d7f5d49c1c6b070594b52ce0547a6b`. Inspected all 24 manifest file hashes and archive entries, extracted the archive, then verified that extraction. Bundles the public 127-byte Hoot fixture, handoff, runtime and CRT; no private recordings. Inspection: `target/story-2-11-final-archive-inspection.json`.
- Executable SHA-256: `6F1BC944E14887F06D1AD4A2817A47ACA5527E561B193013046F015A4567BDC3`. Package manifest SHA-256: `8D88B8A0D5922EA5A2E6E9157FFB9C1FFEFC4491177EFAA24E1FD5911CB581C6`.
- Initial full-pair command used the same verifier flags with both `-PrivateHoot` and `-PrivateWpilog C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q48/akit_26-03-15_00-20-15_marea_q48.wpilog` against `C:/Users/wtoth/AppData/Local/Temp/hawk-story-2-11-bstje_qp/application` and its sibling `evidence` directory. It exited 1 after 30.42 s: Hoot committed; WPILog `timeout`. Retained `target/story-2-11-installed.log` and `target/story-2-11-evidence/initial-private-timeout-operations.json`.
- Separate private WPILog command: extracted `hawk-scope.exe --library C:/Users/wtoth/AppData/Local/Temp/hawk-story-2-11-bstje_qp/evidence/private-library --timeout-seconds 30 import --robot a9e3606be62c411380daeab64865e023 --new-session "Q48 separate WPILog" C:/Users/wtoth/Downloads/2713_logs/Competition/MAREA/Q48/akit_26-03-15_00-20-15_marea_q48.wpilog`. Exit 1, `batch_incomplete`/`timeout`, 30.410 s; `target/story-2-11-private-wpilog-separate.log`.

**Initial automated-run blocker (resolved by user acceptance below):** native human Windows checklist was pending. Private Q48 WPILog does not satisfy this installed operation budget. Linux x64/Apple Silicon installed verification remains release-preparation work. No human, network-isolated, clean-host or intact native-capture acceptance is claimed.

## Auto Run Result

Status: done. Integrated verification, packaging and epic 3 handoff are complete. User confirmation on 2026-11-12 resolves the required native human Windows acceptance and accepts the recorded evidence as sufficient. The earlier optional private Q48 WPILog 30-second timeout remains historical automated evidence, not an outstanding completion gate. No Linux/macOS execution gate was imposed.

Files changed: `scripts/verify-installed.ps1` adds named mixed/Hoot-only/robot/retry/practice/lifecycle checks, independent fixture expectations, package hashes and measured operation evidence; `scripts/package_application.py` includes public fixture and handoff; `.github/workflows/build.yml` serializes tests and retains operation evidence; `README.md` links handoff and corrects the native fixture-copy procedure; `docs/catalog-handoff.md` records contracts, budgets, verification scope and native checklist; this plan records execution/review/blockers. Production Rust code is unchanged.

Review: independent quick lens, two findings (one medium patched; one high external human-acceptance dependency initially deferred, subsequently resolved by user confirmation). Parent additionally fixed README fixture instructions. No rejected findings. Patched entry counts: high 0, medium 1, low 0. Follow-up review recommended: false; no unverified patch risk identified.

Verification: 85 core/integration tests, 52 desktop tests and one explicitly enabled real Q48 Hoot oracle passed. Two private tests were initially ignored in the ordinary suite, with the small Hoot oracle then run explicitly. Formatting, Python syntax, desktop build, package hash/ZIP integrity and whitespace checks passed. Rust suites were not repeated after verifier/documentation-only review fixes; the affected full installed verification was repeated and passed. No matrix applies.

Reviewed deliverable supersedes the earlier candidate: `target/HawkScope-Windows-x64-story-2.11-reviewed.zip`, SHA-256 `48a623afd089d1a384e0a9481c402feee53337dbba2bb1fa8b347086b9f1b05e`. All 24 manifest entries were hash checked in both the source package and ZIP. The reviewed package was copied outside the checkout and invoked via its bundled script with runtime override cleared and the small private Hoot supplied. All 89 operations passed; maximum wall time 4.1662424 seconds. Actual runtime SQLite 3.54.1 / WAL. Evidence: `target/story-2-11-reviewed-evidence/verification.json`, `operations.json`, `target/story-2-11-reviewed-installed.log` and `target/story-2-11-reviewed-archive-inspection.json`. Exact external package/evidence paths are recorded in those JSON files and `target/story-2-11-reviewed-location.txt`.

Residual evidence limits: human acceptance is user-reported; no additional agent-operated native/network-isolation/clean-host run or timed Q48 WPILog rerun is claimed. Prior timeout logs remain unchanged. Linux/macOS execution remains release-preparation work. The archive is a development verification build. User authorized the completion commit; no push requested.

## User acceptance - 2026-11-12

The user confirmed: "all of those passed, this is enough evidence mark it as complete and commit". This supplies user-reported acceptance of the remaining Windows checks and explicitly accepts the existing evidence, including the disclosed private WPILog budget limitation, as sufficient for story completion. The historical timeout is not rewritten as an automated pass, and no additional measurements or host details are inferred. Story 2.11 is done; no required acceptance work remains. The reviewed bundle and its hashes remain unchanged.
