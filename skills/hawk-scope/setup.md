# Setup

A person supplies an absolute Hawk Scope executable path and existing library
directory containing `catalog.sqlite`. Use the relocatable application package,
including its adjacent `runtime` directory and platform dependencies. Missing CLI:
ask for a built application package. Missing runtime: restore the matching packaged
runtime; do not download extensions or invent results. Missing/inaccessible library:
ask for the correct prepared library; never initialize one to probe a path.

Before using the helper, run the candidate interpreter with
`python -c "import sys; assert sys.version_info >= (3, 11); print(sys.executable)"`.
Use the returned absolute executable path for subsequent helper calls. A Windows
App Execution Alias or a directory named Python is not proof of a working runtime.
If the command fails, locate an existing interpreter or ask for its path and verify
it with the same check; do not install Python automatically. In PowerShell invoke
a quoted executable path with `&`.

Copy this entire `hawk-scope` folder into a new workspace outside the source checkout:

- Codex: `.agents/skills/hawk-scope/`; start a fresh conversation in that workspace,
  select it with `/skills` or invoke `$hawk-scope`.
- Claude Code: `.claude/skills/hawk-scope/`; start a fresh conversation there and
  invoke `/hawk-scope`.

These are project-local installs, not global configuration changes. Copy companion
files and scripts as well as SKILL.md. A version probe is not an installed-skill test.
Current mechanisms: [Codex skills](https://developers.openai.com/codex/skills/),
[Claude Code skills](https://code.claude.com/docs/en/skills).

For isolated Windows Codex tests that use `--ignore-user-config`, preserve the
configured Windows sandbox implementation explicitly. On a machine already set up
with `[windows] sandbox = "elevated"`, add `-c 'windows.sandbox="elevated"'` while
keeping `--sandbox workspace-write`. Omitting the backend setting caused pre-launch
`blocked by policy` failures in our Codex 0.169.0 test. This selects the existing
sandbox, not administrator privileges for the query. Do not disable the sandbox
or overwrite global configuration to recover. See [the reported issue](https://github.com/openai/codex/issues/42172).

Example PowerShell invocation (replace paths with supplied locations):

```powershell
python C:\work\trial\.agents\skills\hawk-scope\scripts\run_query.py --cli C:\delivery\app\hawk-scope.exe --library C:\data\prepared-library --evidence C:\work\trial\evidence runtime
python C:\work\trial\.agents\skills\hawk-scope\scripts\run_query.py --cli C:\delivery\app\hawk-scope.exe --library C:\data\prepared-library --evidence C:\work\trial\evidence catalog robots
```

For scoped discovery append `--robot ID` after `catalog fields` or `schema`.
For SQL use `query --file C:\work\trial\question.sql --max-rows 1000
--max-bytes 1048576`. Default finite bounds are 10,000 rows, 16 MiB and 30 seconds.
Evidence receives a new UUID file per attempt; retain its path with the answer.
The CLI remains the authority for SQL validation. The helpers never launch the desktop, retry automatically, or modify configuration. Requested imports use run_import.py with explicit placement. History inspection and explicit reruns use run_history.py. Runtime overrides inherited
from `HAWK_SCOPE_RUNTIME` are removed so the selected package supplies the runtime.

Readable discovery: append `names discover --robot ID` to the bounded helper.
Use its exact four-task examples as described in query-contract.md. For explicitly
requested native read-only analysis, [direct-client.md](direct-client.md) gives
the separate offline runtime recipe; native execution has its own limits/history.
