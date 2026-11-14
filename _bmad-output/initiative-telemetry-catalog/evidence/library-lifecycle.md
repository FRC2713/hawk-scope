# Library lifecycle acceptance — 2026-11-13

Implemented the approved simplification and switched the verified replacement into the default library location. Automatic conversion is removed. Opening validates metadata/layout versions independently and loads catalog metadata without scanning or rewriting telemetry. Imports reuse their attachment, skip decoding duplicates, and support Rust/SQL cancellation with visible UI feedback.

## Performance

Five equivalent release CLI runs on the frozen seven-log corpus (8,742,174 observations):

| Metric | Baseline median | Candidate median | Change |
| --- | ---: | ---: | ---: |
| Import all seven logs | 22.619 s | 19.017 s | 15.9% faster |
| Duplicate pass | 10.961 s | 4.967 s | 54.7% faster |
| First count query | 0.891 s | 0.655 s | 26.5% faster |

Native rendered acceptance used five launches per fixture and five reloads per launch. The populated fragmented fixture contains 128 sources, 128 actual telemetry Parquet files, 8,393,984 observations and 2,944 field bindings; its `/hot` integer sum is 275,406,389,248.

| Metric | Worst observed | Required maximum |
| --- | ---: | ---: |
| Fresh launch through catalog pixels, seven logs | 0.5541 s | 2 s |
| Fresh launch through catalog pixels, fragmented fixture | 0.5711 s | 2 s |
| Warm catalog reload, both fixtures | 0.3201 s | 1 s |
| Cancel feedback, five decode and five write samples | 0.0222 s | 0.250 s |
| Cancel worker joined and locks reacquired | 0.0341 s | 1 s |

The native driver clicks the actual Cancel button, checks the phase at release, waits for a drawn cancellation label, and reads back native-rendered pixels. All cancellation samples published zero sources and reacquired writer locks. Write-stage UI timing is supplemented by a separate regression test that interrupts active SQL inside the production import guard, verifies rollback and lock release within one second, then successfully reopens/retries.

These are warm-filesystem measurements with a fresh process per CLI operation, not cold-disk measurements. The native viewport is hidden but actually rendered. The fragmented fixture does not reproduce the earlier 2,308-file legacy layout. No acceptance threshold was relaxed.

## Verification and review

- Release application and benchmark/recovery examples built successfully; formatting and whitespace checks passed.
- 78 library and 3 CLI unit tests passed. Integration suites passed: backup, batch review, catalog, CLI, concurrency, diagnostics, Hoot, import progress, maintenance, real fixtures, regeneration and writer recovery. Five recovery example tests passed. Two private-fixture tests remain opt-in/ignored; actual normal logs were exercised separately above.
- The aggregate integration run exposed a missing selected-import preflight diagnostic. It was fixed and the diagnostics suite passed; remaining suites were completed separately. This is not a claim that the initially failing aggregate command passed unchanged.
- Independent review found and verified fixes for interrupted recovery-copy retry, loose Hoot paths, extra preflight attachments, and native cancellation measurement ordering. Final inspection reported no unresolved defects.
- Exact scalar/list float bits, integers, empty values, original hashes, competing publication, cancellation/retry, recovery/resume and archive reopening are covered by correctness tests. Telemetry table inlining is disabled where needed to avoid small-write NaN normalization.

## Live cutover

Fresh replacement built from retained originals, with source hash/length/robot coverage and per-source actual observation counts verified before cutover. No application process was running at the switch. Existing paths were resolved and checked as siblings under `C:/Users/wtoth/AppData/Local/HawkScope`.

- Active library: `C:/Users/wtoth/AppData/Local/HawkScope/library`
- Preserved archive: `C:/Users/wtoth/AppData/Local/HawkScope/library-archive-c91a744d9f144f83bf27efcb0bb9124a`
- Retained reconstructed inputs: `C:/Users/wtoth/AppData/Local/HawkScope/library-lifecycle-final-20261113-inputs`

After the switch, both active and archived libraries reopened. Each has 10 sources and 15,850,705 observations, confirmed by actual per-robot raw queries. All retained original lengths and SHA-256 hashes matched; source hash/length/count coverage matches across both libraries. Robot names/team/season survive; IDs and custom organization may change as approved. Nothing was deleted. A final rendered smoke check of the active ten-source library measured 0.4520 s from process main to first catalog pixels, and at most 0.2628 s across five reloads.

## Raw evidence

External benchmark root: `C:/Users/wtoth/AppData/Local/HawkScope-benchmarks/lifecycle-20261113-174628`.

- Frozen executable/runtime and `hashes.json`, `corpus-manifest.json`, `baseline-cli-results.json`, `baseline-summary.json`.
- `fragmented-fixture.json` records the populated fixture verification.
- `candidate-final/{environment,manifest,results,native,summary}.json` records all candidate samples, commands, renderer events and gate results.
- `candidate-final/cutover-verification.json` records both reopened catalogs, per-robot query counts and matched original coverage.

Candidate application SHA-256: `bd1db9612263cefcf5110815139591cac568f9ec452053294d4a9dfd48b4b0ee`. Host: Windows 11 build 26200, Intel64 Family 6 Model 158 Stepping 10. Frozen baseline source revision: `8a4ddb339bc245472c6b4cdbca168a54604a19ce`; baseline binary/runtime hashes are the authoritative executable identity because the workspace already contained changes.
