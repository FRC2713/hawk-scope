# Headless agent skills

## Offline analysis reports

The packaged skill also creates portable static HTML from retained query evidence.
Ask either agent for an offline report and supply an output root outside the
contributing libraries. It discovers and queries with the existing helper, then
uses `scripts/write_report.py`; rendering itself does not call the CLI. The
skill bundle's `report-contract.md` specifies its JSON input,
positional chart selections and explicit source context.

```powershell
python C:/delivery/agent-skills/hawk-scope/scripts/write_report.py --input report-input.json --output-root C:/analysis
```

Success returns an absolute, unique `C:/analysis/reports/report-<UTC>-<token>.html`
path. Open or move it yourself. Inline SVG/CSS, exact tables, executed SQL and
embedded evidence need no JavaScript, sidecar, network or library. Chart coordinates
are approximate; exact source labels and values remain inspectable. Separate query
snapshots remain separate datasets. Partial results state their actual limit;
failed queries cannot be substituted as datasets.

The writer accepts at most 10,000 total rows and 16 MiB of completed UTF-8 HTML.
It never silently truncates or reruns a query. Publication uses exclusive temporary
files and atomic no-clobber hard links; unsupported filesystems fail with retry
guidance. Previous reports and retained inputs stay unchanged. Retry rendering
from the retained input, correcting the destination or explicitly narrowing input
as needed. A killed process may leave a clearly nonfinal `.tmp` file.

Run focused synthetic renderer checks and separate real-CLI fixture verification:

```powershell
python -m unittest discover -s tests -p test_reports.py
python -m unittest discover -s tests -p test_agent_skills.py
python scripts/package_agent_skills.py --output C:/delivery/report-skills
python scripts/verify_reports.py --application C:/delivery/agent-app --skills C:/delivery/report-skills --output C:/delivery/report-evidence
```

The report verifier uses nine normally imported observations and literal A/C
oracle rows, with 30-second CLI deadlines. It retains commands, query envelopes,
inputs, package/fixture hashes and report checks under `reviewer`. It checks exact
embedded evidence and every plotted row/column association independently of the
writer, renders while the fixture library is unavailable, creates a second report
without changing the first, and moves the first. These static checks do **not**
prove browser rendering or fresh-agent behavior.

Prepared external `codex-workspace` / `claude-workspace` directories contain only
the installed skill and approved report question with CLI/library/output paths.
Run fresh agents there; retain versions, full transcripts, commands, helper
envelopes, answers and report hashes. Keep the sibling reviewer oracle out of
their prompts. Inspect the moved report in an actual browser with network blocked
and CLI/library unavailable; record version, rendered findings/charts/table/SQL
inspection and resource requests. Missing checks remain unmet. These are
agent-operated checks and do not close existing 5.1/3.7 human acceptance.

## Query setup and acceptance

The shared `skills/hawk-scope` bundle answers scoped telemetry questions through
the existing CLI. It contains setup, interpretation/outcome guidance and a Python
3.11+ standard-library runner. It consumes an existing library, imports only explicitly requested logs into
explicit placement, and never modifies global agent configuration. The application and skill are separate
portable packages, each with canonical source revision, dirty flag and file hashes.

Build, package and verify using new directories outside the checkout:

```powershell
cargo build --locked --features desktop
python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:\delivery\agent-app
python scripts/package_agent_skills.py --output C:\delivery\agent-skills
python -m unittest discover -s tests -p test_agent_skills.py
cargo test --locked --test isolated cli::dispatched_cli_query_retains_starting_interpretation_and_cancel_identity -- --exact
python scripts/verify_agent_skills.py --application C:\delivery\agent-app --skills C:\delivery\agent-skills --output C:\delivery\agent-evidence
```

The verifier checks package hashes, prepares nine observations through ordinary
imports in a disposable library and executes discovery, scoped raw/analytical,
empty, service-limited, invalid-identifier and rejected-write queries. It compares
Session A with `tests/fixtures/comparison-expected.json` using identity substitutions
only. Every CLI operation has a 30-second deadline. The cancellation command above
tests deterministic dispatch cancellation, not interactive OS cancellation.
No desktop or private logs are used. Runtime overrides are cleared for child
commands; the package supplies its adjacent runtime. Failed commands remain in
evidence. This is automated contract evidence, not agent behavior acceptance.

For personal use, copy the entire packaged `hawk-scope` directory to your external
workspace's `.agents/skills/` (Codex) or `.claude/skills/` (Claude Code). Start a fresh
conversation there, invoke `$hawk-scope` or `/hawk-scope` respectively, and supply
the absolute CLI and existing library paths with your question. `/skills` can select
the Codex skill. Setup details live in the bundle's `setup.md`.
These mechanisms were checked against [official Codex documentation](https://developers.openai.com/codex/skills/)
and [official Claude Code documentation](https://code.claude.com/docs/en/skills)
on 2026-11-15. Local probes returned `codex-cli 0.169.0` and `2.1.278 (Claude Code)`;
these are version probes, not tested installed conversations.

For automated fresh-conversation tests on Windows, first resolve a working Python
3.11+ executable (see the bundle's `setup.md`) and make its directory available on
the child process PATH. Check it inside the agent session too; Windows aliases can
resolve differently in the sandbox. Keep transcripts and classify the actual
outcome: an agent process exit code of zero does not prove queries ran.

When isolating Codex from user configuration on a machine configured for the
elevated Windows sandbox, retain that backend explicitly:

```powershell
codex exec --ignore-user-config -c 'windows.sandbox="elevated"' `
  --sandbox workspace-write --skip-git-repo-check `
  --add-dir C:\delivery\agent-evidence\library `
  '$hawk-scope Read question.txt and answer its question. Save execution evidence in ./evidence.'
```

Run from the prepared Codex workspace. This workaround was verified with Codex
0.169.0; it preserves workspace restrictions and avoids dropping the configured
Windows backend ([upstream report](https://github.com/openai/codex/issues/42172)).
Record agent-operated tests separately from person-performed acceptance. Review
every attempted query, including recovery probes, for explicit scope and retain
failed executions alongside the successful answer.

For acceptance, the verifier creates separate `codex-workspace` and
`claude-workspace` folders containing only the installed skill and `question.txt`.
A person must enable the local skill and run the provided question in each fresh
conversation with the desktop closed. Confirm the skill was loaded and its
companions resolved. Give the agent only the CLI/library locations and question;
keep the sibling `reviewer` directory (SQL, oracle checks and human templates)
outside its workspace and do not include answer keys in prompts.

Retain complete transcripts and raw helper evidence. Fill each pending
`reviewer/*-human-acceptance.json` with tester/date, actual agent version, installation
evidence, prompt, discovery/query commands, responses, final answer and independent
reviewer/date/result. Manifests and fixture hashes identify the exact inputs. The
reviewer compares all three rows, exact integer/nulls, source sequence, actual
origins, SQL scope and each run/snapshot association against the independent oracle.
Confirm the carried value at sequence 2 came from sequence 1/time 10 in the same
source segment, not a new speed observation. Unknown units/uncertainty stay unknown.
Missing runs remain pending; reference SQL and version probes do not complete this
acceptance. The separate story 3.7 native acceptance also remains pending.


## Requested imports and historical reuse

The complete shared bundle now includes `import-contract.md`, `history-contract.md`,
`run_import.py` and `run_history.py`. Query discovery includes session search;
queries retain optional name/robot/session/source context without treating those
flags as predicates. Applicable knowledge recall precedes analysis.

Imports require named existing files, a discovered robot and exactly one existing
session or explicitly requested new-session name. Per-file CLI outcomes remain
visible, including committed siblings of rejected files. History search/get never
execute; explicit rerun captures original SQL/limits and creates a new linked
current-input result. Save retry remains separate. Pre-dispatch files retain
attempted inputs; uncertain writes and cancellation never trigger blind retries.
The report writer accepts captured rerun envelopes without relabeling their command
or querying again. Earlier reports/history remain separate immutable evidence.

Run the bounded six-journey verification outside the checkout:

```powershell
python scripts/verify_agent_journeys.py --application <package> --skills <skill-package> --output <new-external-directory>
python scripts/verify_agent_journeys.py --run-agents <evidence> --agent codex
python scripts/verify_agent_journeys.py --run-agents <evidence> --agent claude
python scripts/verify_agent_journeys.py --audit <evidence>
```

Preparation checks the existing nine-observation oracle, then tiny explicit-match,
distractor, mixed-import, changed-input history/report, scoped knowledge/conflict,
and changed-label/value cases. Each agent receives an independently provisioned library through normal CLI imports;
its later recall runs in a newly created workspace containing only the installed
skill. Literal expectations and reference SQL remain in reviewer evidence outside
agent workspaces. Every CLI operation has a 30-second deadline; conversations have
no overall deadline. Launch/version/prompt/transcripts and helper attempts are
retained, including failures. The audit indexes attempts for independent answer
and SQL review; exit zero alone is never semantic acceptance.

Person-performed acceptance in both agents and the earlier 3.7 native acceptance
remain pending. Automated fixture checks and agent-operated conversations cannot
complete either human gate. See the story plan for exact source fingerprints,
commands, logs, package manifests, outcomes and independent review status.


Fresh recall verification uses an ordinary question without a recall reminder or a
supplied claim. A separate subsequent conversation supplies the user confirmation
and tests refinement; both conversations start in separate new workspaces and
retain separate evidence. Phase 4 is the ordinary question; phase 6 is refinement,
executed immediately after 4 in a full run. Audit output also preserves unmatched
pre-dispatch records as unresolved attempts when interruption prevented a final
response. Completed dispatch/response pairs remain one attempt.

Person-performed story 5.3 acceptance is scheduled for story 5.6 at the end of
Epic 5 by user decision on 2026-11-15. It remains required before that release
handoff completes. Prepare new disposable libraries against the final packages;
retain earlier automated and agent-operated evidence without treating it as a
human acceptance pass.


Readable workflows use `scripts/run_query.py names discover --robot ID` and the
published raw/session/comparison/rename examples. Both install layouts contain the
same helper and [query contract](../skills/hawk-scope/query-contract.md). Duplicate
labels require inspecting candidates and exact keys. Deterministic helper fixtures
are development evidence, not model conversations or installed human acceptance.
The package also includes [native read-only instructions](../skills/hawk-scope/direct-client.md)
for explicitly requested direct clients, with separate runtime and execution duties.
