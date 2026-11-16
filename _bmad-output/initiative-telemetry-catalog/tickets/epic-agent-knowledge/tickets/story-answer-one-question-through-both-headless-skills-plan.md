---
title: 'Answer one question through both headless skills'
type: 'feature'
ticket: 1
created: '2026-11-15'
status: done
baseline_revision: '2dbeb28de95a78ea4592e41e3baaa0fd2084fc88'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: [quick]
review_loop_iteration: 0
followup_review_recommended: false
context:
  - 'C:/Users/wtoth/Src/hawk-scope/AGENTS.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/tickets/story-answer-one-question-through-both-headless-skills.md'
  - 'C:/Users/wtoth/Src/hawk-scope/docs/interpretation-handoff.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md'
  - 'C:/Users/wtoth/Src/hawk-scope/_bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md'
warnings: [oversized]
deferred: []
---

<intent-contract>

## Intent

**Problem:** Neither external agent has a delivered, independently verified skill for answering a scoped telemetry question using the existing CLI. Plausible answers can conceal wrong identity, precision or carry.

**Approach:** Deliver one self-contained portable Hawk Scope skill bundle with both-agent setup, guarded bounded CLI execution and small fixture verification. Retain actual command/result evidence and explicitly separate automated checks from person-performed installed-skill acceptance.

## Boundaries & Constraints

**Always:** Discover identities and exact schema before SQL; select an explicitly existing library; use bounded read-only CLI queries with explicit headless subcommands. Preserve typed values, nulls, source sequence, value origin, clock uncertainty, SQL, contributing context and each run/snapshot association. Use the literal independent Comparison oracle. Human installation and fresh conversations in both agents remain required; report missing runs as unmet acceptance. User explicitly authorized continuing on master on 2026-11-15.

**Never:** Direct storage SQL/Parquet access, agent-driven imports, mutations, automatic retry after cancellation, unbounded limit bypass, global agent configuration changes, fabricated transcripts, or claims that reference SQL proves agent behavior. Do not alter desktop/core/query contracts or claim pending 3.7 acceptance. No reports/history/knowledge product scope.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Prepared library | Session A three observations | Exact raw/interpreted rows with origin and scoped context | Preserve raw evidence |
| Missing setup | Missing CLI/runtime or nonexistent library | Actionable failure before accidental library creation | No invented data |
| Empty query | Explicit predicate matches nothing | Successful no data for scope | Retain SQL and execution context |
| Service limit | max-rows below three | Disclose partial output and actual limit | No completeness claim or automatic bypass |
| Query failure | Invalid identifier or write | Actual error, SQL and available context retained | Never reuse earlier rows |
| Cancellation | Deterministic existing harness | Distinct cancelled outcome, no retry | Label harness versus OS cancellation |

</intent-contract>

## Code Map

- `src/cli.rs:459` opens libraries for runtime/catalog/schema/query: guard directory and catalog.sqlite existence before calling. CLI tables contain columns plus row arrays; check api_version, ok and exit status.
- `docs/interpretation-handoff.md` and `interpretation-contract.md` in context define exact results, discovery, origins, snapshots and limits.
- `scripts/verify-comparisons.ps1` provides tiny WPILog creation and ordinary imports; reuse only nine-observation fixture setup, not its broad backup/alignment suite.
- `tests/fixtures/comparison-expected.json` supplies literal A raw_rows/before_rows. Substitute identity tokens only, never derive expected values from results.
- `tests/cli.rs` deterministic `dispatched_cli_query_retains_starting_interpretation_and_cancel_identity` is existing cancellation evidence.
- `scripts/package_application.py` packages relocatable CLI/runtime with revision and hashes; reuse existing command interface.

## Tasks & Acceptance

**Execution:**
- [x] `skills/hawk-scope/SKILL.md`, `setup.md`, `query-contract.md` -- author one portable skill with discover/execute/explain workflow, actual outcome guidance and complete companion resources; verify current supported installation/invocation mechanisms against local tools and official docs as necessary.
- [x] `skills/hawk-scope/scripts/run_query.py` -- small standard-library helper validating explicit CLI/library, allowing only headless discovery/query, enforcing finite bounds and retaining attempted commands/SQL/raw stdout/stderr without retry or stale rows. Use a simpler name if it also handles discovery.
- [x] `scripts/package_agent_skills.py` -- copy complete bundle into new output with canonical revision and hashes; never modify global config.
- [x] `tests/test_agent_skills.py` -- exercise setup rejection, portable resources and each matrix outcome/guidance with small deterministic cases.
- [x] `scripts/verify_agent_skills.py` -- prepare disposable normal-import fixture outside checkout, run actual discovery/scoped raw/analytical queries and empty/limited/error cases against literal oracle; retain evidence and pending both-agent human-run templates. Keep answer keys/SQL out of agent workspaces. Use 30-second CLI deadlines.
- [x] `docs/agent-skills.md`, `README.md` -- document packaging/setup, executable/runtime/library selection, invocation, verification and human evidence capture. Record probed agent versions separately from tested conversations.

**Acceptance Criteria:**
- Given an external installed bundle and prepared library, when a person enables and invokes each skill in a fresh Claude Code and Codex conversation outside checkout, then each discovers identities/schema and answers the exact story question with executed SQL, actual results, source context and per-run snapshot identities; independent review confirms all three literal oracle rows and carry explanation.
- Given missing or ambiguous identity/field, when the skill investigates, then it reports or clarifies the ambiguity without guessing, broadening, importing or mutating.
- Given separate executions or aggregates, when answers are produced, then evidence retains each execution/snapshot and contributing scope, without invented units or timing accuracy.
- Given unperformed human runs, when reporting verification, then tester/date/version/skill hash/CLI and fixture identity/prompt/commands/responses/answer/reviewer templates remain explicitly pending; automated checks never count as both-agent acceptance.
- Given the packaged bundle outside checkout, when focused automated checks execute, then all matrix cases pass without desktop launch, global config changes or private logs.

## Implementation Notes

Implemented shared authored skill guidance, a standard-library guarded runner,
revision/hash packaging, six focused Python regressions and the nine-observation
normal-import oracle verifier. No desktop/core/query contracts changed. Official
agent skill installation docs were checked on 2026-11-15. Local probes returned
Codex 0.169.0 and Claude Code 2.1.278; installed conversations remain unperformed.

## Plan Change Log

## Review Triage Log

### 2026-11-15 — Review pass
- verdicts: 2 findings — high 0, medium 2, low 0, false 0, maybe-false 0
- findings:
  - `[medium]` `[defer]` Both installed-agent conversations and independent transcript reviews remain unperformed — verified pending templates contain no tester or answer. Existing human verification is not caused by this change, cannot be automated as a substitute, and remains a gate to acceptance; built does not mean done.
  - `[medium]` `[patch]` Packaged README setup link is broken — package_application.py copied README but omitted agent-skills.md from its explicit documentation list. Added that file to the list; fresh package inclusion and manifest hash verified.

## Design Notes

Full route: bundle, helper and verifier exceed 100 lines across more than five files. Use shared authored guidance, not duplicate generators. Existing CLI contracts remain authoritative; skill artifacts may write ordinary evidence files outside the library. Human runs are a completion gate rather than a reason to omit implementable deliverables.

## Verification

- `python -m unittest discover -s tests -p test_agent_skills.py` -- all helper, package and guidance matrix checks pass.
- `cargo test --locked --test cli dispatched_cli_query_retains_starting_interpretation_and_cancel_identity -- --exact` -- existing deterministic cancellation passes.
- `cargo build --locked --features desktop` -- usable CLI build.
- Run `scripts/package_application.py`, `scripts/package_agent_skills.py`, and `scripts/verify_agent_skills.py` with their documented arguments using new directories outside checkout; retain exact invoked commands and output locations here. Expect independent A rows, empty/limited/errors and package checks to pass.
- Person-performed installed-skill conversations and independent transcript comparison: record pending if not performed, never fabricate or substitute injected prompts.

## Auto Run Result

Implementation verification on 2026-11-15:

- `python -m unittest discover -s tests -p test_agent_skills.py`: six tests passed.
- `cargo test --locked --test cli dispatched_cli_query_retains_starting_interpretation_and_cancel_identity -- --exact`: one passed (33.05 seconds); deterministic dispatch harness, not OS cancellation.
- `cargo build --locked --features desktop`: passed.
- `python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-app`: passed.
- `python scripts/package_agent_skills.py --output C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-skills`: passed.
- `python scripts/verify_agent_skills.py --application C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-app --skills C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-skills --output C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-evidence`: passed. Nineteen guarded discovery/query attempts retained; exact A raw/interpreted oracle rows, empty, service-limit and both error cases passed. Query/discovery process durations were below 3.2 seconds each.

Evidence is under the output's `reviewer` directory, including fixture import
commands/results, every guarded attempt, package/runtime identities and pending
human acceptance templates. Separate Codex and Claude workspaces contain the full
skill and question only, with no answer keys or reference SQL. Both human installed
skill conversations and independent transcript review remain pending acceptance;
automated oracle checks do not prove agent behavior or story 3.7 native acceptance.

Initial branch blocker resolved by user's explicit authorization to continue on master. Initial working tree was clean and metadata refresh succeeded. No unrelated changes existed.

### Final result

Status: built; person-performed acceptance remains pending, not done.

Delivered a portable shared skill for both agents, guarded bounded headless execution,
per-attempt raw evidence, package manifests and independent fixture verification.

Files changed:
- `skills/hawk-scope/SKILL.md` — discover, execute and explain workflow.
- `skills/hawk-scope/setup.md` — local installation and executable/library setup.
- `skills/hawk-scope/query-contract.md` — exact values, origins and outcome guidance.
- `skills/hawk-scope/scripts/run_query.py` — guarded CLI execution and evidence.
- `scripts/package_agent_skills.py` — complete portable bundle and hashes.
- `scripts/package_application.py` — include linked agent setup documentation.
- `scripts/verify_agent_skills.py` — normal-import fixture, literal oracle and pending human evidence.
- `tests/test_agent_skills.py` — six focused regressions.
- `docs/agent-skills.md` and `README.md` — setup and verification instructions.
- This plan — scope, review triage and verification record.

Review: one medium patch applied, one medium human acceptance item deferred,
zero rejected findings. Follow-up review recommended: false (one medium patch,
no high patches; no identified residual implementation risk requiring another pass).

Final verification after the packaging fix:
- Python suite: six passed.
- Deterministic CLI cancellation harness: one passed, 31.16 seconds.
- Desktop-enabled build: passed.
- `python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-final-app`: passed.
- `python scripts/package_agent_skills.py --output C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-final-skills`: passed.
- `python scripts/verify_agent_skills.py --application C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-final-app --skills C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-final-skills --output C:/Users/wtoth/AppData/Local/Temp/hawk-agent-20261115-final-evidence`: passed, 19 guarded attempts.
- Matrix audit: prepared-library exact rows verified by real CLI/literal oracle; missing setup by Python tests; empty, limited and query failures by both Python and real CLI checks; cancellation by Python outcome test plus deterministic CLI harness. All ran and passed.
- Re-read staged unified diff; whitespace check passed.

Final raw evidence and pending human templates reside in the final-evidence/reviewer
folder above. Residual acceptance: actual installed-skill loading, both fresh
conversations and independent answer/context review have not occurred. No OS
cancellation or story 3.7 native acceptance is claimed. No push performed.

### Epic 5 acceptance reconciliation (2026-11-16)

Status: **done — passed**. The user accepted all remaining checks in story 5.6 and explicitly requested reconciliation of Epic 5 tracking. See [final acceptance](story-verify-the-first-release-handoff-acceptance.json) and [handoff evidence](story-verify-the-first-release-handoff-plan.md). This closes this story's carried acceptance obligations and supersedes earlier pending/built/blocked statements in this chronological record. Existing implementation, review and test evidence is retained; no new test run or environment details are claimed.

The following former deferral is resolved by that final acceptance and retained here as historical context:

```yaml
deferred:
  - summary: >-
      Person-performed installed-skill conversations and independent transcript reviews remain pending in both agents.
    evidence: |-
      Both human acceptance templates have status pending with no tester or answer. This pre-existing human verification requirement cannot be substituted by automated reference-query tests. Complete both fresh conversations and independent row/context reviews before accepting story 5.1 as done.
    location: >-
      docs/agent-skills.md
    severity: medium
```
