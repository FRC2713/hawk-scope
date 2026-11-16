# First-release handoff

The release remains unaccepted until a person completes Windows acceptance and an
independent reviewer reconciles the final packages and outstanding claims. CLI
checks, agent behavior, independent answer review, browser inspection and human
desktop acceptance are separate evidence. Failed attempts stay in their original
directories; use new destinations for every rerun.

## Build and pair packages

Use Python 3.11 or newer, PowerShell, the pinned Rust toolchain and the documented
runtime setup in runtime-baseline.md. Package verification uses Python's standard
library only. Python and PowerShell are external prerequisites, not bundled.
Build the runtime first with `python scripts/package_runtime.py` following that
script's required arguments. Then run `cargo build --locked --release`, retaining
the full log, exact features/environment, revision, and a SHA-256 file inventory
of tracked and untracked source inputs. `package_agent_skills.source_state()`
produces that inventory. Record the built executable hash in a JSON build record
under `executable_sha256`, alongside command, source state, versions and log path.
Do not infer executable provenance from the packaging revision.

```powershell
python scripts/package_application.py --binary target/release/hawk-scope.exe --build-evidence C:/delivery/build.json --output C:/delivery/app-01
python scripts/package_agent_skills.py --output C:/delivery/skills-01
python -B C:/delivery/app-01/verification/scripts/verify_release.py --application C:/delivery/app-01 --skills C:/delivery/skills-01 --output C:/delivery/evidence-01
```

All three destinations must be new and outside the checkout. The installed runner
works from its evidence directory with `HAWK_SCOPE_RUNTIME` cleared. It checks
exact bundle membership, essential files and hashes before and after verification.
Run it with `-B`; it also disables bytecode in subprocesses so installed resources
stay unchanged. Application verification resources include reviewer-only oracle
files. Never copy those resources into an agent workspace.

`verification.json` pairs exact application/skill manifests, source fingerprints,
separate build provenance, interpreter/OS, fixture hashes and each phase's command,
status, exit code and log. `executed_phase_commands` counts verifier invocations;
individual CLI commands and responses are retained in each phase's operation and
helper logs. It is not an assertion count or a claim that human checks ran.
An interrupted/failed run retains the last phase and logs and cannot publish a pass.
Queries keep a 30-second deadline; backup, restore and explicit history recovery have a separate bounded
120-second deadline for accumulated retained history transitions. Operation logs
retain actual duration. The earlier 30-second restore timeout remains failed evidence.
`acceptance.json` begins with every human step pending and each platform not run.

## Criterion-to-evidence map

| Story criterion | Deterministic evidence | Required person/reviewer evidence |
|---|---|---|
| 1: delivered identity | paired manifests, source/build records, installed phase, package recheck | supported agents and clean-host setup |
| 2: both installed agents | skills and journeys phases; independent libraries/oracles | both seven-phase conversations, loading proof and independent SQL/answer comparison |
| 3: offline reports | reports phase, collision/destination-failure unit tests and retained artifacts | moved reports in actual blocked-network browser |
| 4: current-input history | journeys changed-input rerun; recovery process/lock checks | both agents inspect/reuse; native cancellation, edit protection and explicit Run |
| 5: scoped knowledge | knowledge and journeys scope/stale-update checks; native fixture | fresh recall/refinement and read-only native inspection |
| 6: Windows desktop | comparisons and native-fixture prepare only | all 3.7 and current native steps below |
| 7: durable recovery | recovery combined archive, typed rows/mapping/placement/history/knowledge/retry and corrupt/unsupported refusal | native recovery/close-reopen |
| 8: honest disposition | phase logs, package pair, pending records | independent final evidence-to-package review; outstanding platforms |

Core lost-acknowledgement, retention-failure and uncertain-commit fixtures cannot
be deterministically injected into the installed application. Retain separate
`cargo test --locked --lib history_ -- --test-threads=1` output, source fingerprint
and nonzero executed count (or verified unchanged prerequisite evidence). The
installed recovery phase uses real OS writer locks and query processes: initial
save prevents execution, a timed-out running query keeps its failed terminal save
distinct, retries only save, and a killed owner becomes interrupted. These are
different claims from successful-query finalization fault coverage in core tests.

## Both installed agents and independent review

The journeys phase prepares `journeys/trials/codex-workspace` and
`claude-workspace`, separate libraries, original reports and ordinary input logs.
Enable the installed `hawk-scope` skill in each agent; record application and
skill manifest hashes, Python and agent versions, date/tester, actual skill loading
and companion/helper resolution. Keep `journeys/trials/reviewer` outside the
workspaces and prompts. A version probe or injected skill text is not loading proof.

Use the seven prompts in bundled `verify_agent_journeys.py`, in order 0, 1, 2, 3,
4, 6, 5: general discovery/mixed import; match raw/interpreted values and origins;
robot/session comparison and unknown alignment; inspect history, change input,
explicit rerun and new report; fresh scoped recall; fresh attributed refinement;
other-robot variation and unavailable evidence. Start new empty skill-only
workspaces for recall and refinement, pointing at that agent's existing library.
Record each fresh conversation in its row of `acceptance.json` and retain all
prompts, attempts, commands, raw responses and answers. The automation runner's
`--run-agents` mode is optional behavioral evidence and does not close this gate.

An independent reviewer compares actual executed SQL and answers with the
withheld oracle: exact integers/nulls, duplicate observations, source/time origins,
reset boundaries, context, limits, empty/rejected/unavailable distinctions,
changed count, original history/report preservation, scope and revision behavior.
Record name/date, per-phase pass/fail and evidence paths. Retain failed attempts;
record recovery separately from first-attempt success.

## Actual offline browser checks

For each agent's report, copy it to a new location and hash both copies. Close the
desktop, make the disposable fixture library and CLI unavailable, and block network
access for the browser (record how; a disconnected network or OS firewall rule is
stronger than relying only on cached assets). Open the moved file in a real browser.
Record browser/version, screenshot, console and network evidence. Inspect findings,
charts, exact embedded rows, SQL, creation time, source context and conversion
limits against the withheld oracle. Confirm no external request or query occurs.
Restore the disposable paths afterward. Record the second report's distinct path
and unchanged first-report hash. Static parsing alone does not pass this step.

## Person-performed Windows acceptance

Record tester, date, package-manifest hash, Windows version, display scaling and
per-step pass/fail with evidence. Complete all six steps of the bundled
`interpretation-handoff.md` Person-performed native acceptance checklist using
`comparisons/native-acceptance.json`: proposed offset/unknown uncertainty,
bindings/recordings, nine exact rows, raw preservation, alias origins, changed
name and Previous result, and restored close/reopen. Preserve the pending status
of the earlier ticket until its owner receives this record.

Then use the prepared comparison, recovery and `native-fixture/library` libraries:

1. Keep an SQL draft; inspect history without running. Open another record and
   exercise Cancel/Replace protection. Explicit Run must create a new linked record.
2. Change inputs from the CLI while a result is retained. Verify changed-input
   notice and Previous result identity; explicit rerun uses current inputs.
3. Run a long query, cancel it, inspect the outcome after restart, and retain the
   prior result/draft. Confirm errors and truncation remain visible.
4. Inspect scoped knowledge, exact evidence, applicability, inferred/confirmed
   status and revision read-only. Check loading, empty, no-match, missing/read-error
   and Retry retaining filters as described in knowledge-handoff.md.
5. Use `verify_knowledge_viewer.py --binary APP/hawk-scope.exe --output
   EVIDENCE/native-fixture --refine` during inspection to exercise concurrent CLI
   revision changes; keep submitted stale input and the committed revision.
6. Hold the fixture library's `writer.lock` with the bundled recovery module's
   `writer_lock` context manager while a person runs a query; release it after the
   save failure is visible. Verify recoverable SQL, prior committed state and
   save-only Retry. Retain observed result/save outcomes separately.
7. Close/reopen with `recovery/restored-library`; inspect names, placement, original
   history/context, knowledge revisions and recoverable inputs. No query resumes.

Do not substitute agent-operated screenshots for the person record. If a step
cannot be reproduced, record it unmet and why; do not weaken expected values.

## Final review and other platforms

An independent reviewer must reconcile final executable/runtime/skill/fixture
hashes with every claimed check, including any reused core evidence and failures.
Run all affected Python tests and `git diff --check` after review fixes; rebuild
and rerun packaged checks if their inputs changed. Final acceptance remains blocked
while Windows person steps are missing. Linux x64 and Apple Silicon macOS each
retain explicit build/runtime/native/packaging obligations; Windows clean-host
installation and network isolation are also separate not-run rows. Relocation on
the development host proves none of those claims.
