# Setup

A person supplies an absolute Hawk Scope executable path and existing library
directory containing `catalog.sqlite`. Use the relocatable application package,
including its adjacent `runtime` directory and platform dependencies. Missing CLI:
ask for a built application package. Missing runtime: restore the matching packaged
runtime; do not download extensions or invent results. Missing/inaccessible library:
ask for the correct prepared library; never initialize one to probe a path.

Copy this entire `hawk-scope` folder into a new workspace outside the source checkout:

- Codex: `.agents/skills/hawk-scope/`; start a fresh conversation in that workspace,
  select it with `/skills` or invoke `$hawk-scope`.
- Claude Code: `.claude/skills/hawk-scope/`; start a fresh conversation there and
  invoke `/hawk-scope`.

These are project-local installs, not global configuration changes. Copy companion
files and scripts as well as SKILL.md. A version probe is not an installed-skill test.
Current mechanisms: [Codex skills](https://developers.openai.com/codex/skills/),
[Claude Code skills](https://code.claude.com/docs/en/skills).

Example PowerShell invocation (replace paths with supplied locations):

```powershell
python C:\work\trial\.agents\skills\hawk-scope\scripts\run_query.py --cli C:\delivery\app\hawk-scope.exe --library C:\data\prepared-library --evidence C:\work\trial\evidence runtime
python C:\work\trial\.agents\skills\hawk-scope\scripts\run_query.py --cli C:\delivery\app\hawk-scope.exe --library C:\data\prepared-library --evidence C:\work\trial\evidence catalog robots
```

For scoped discovery append `--robot ID` after `catalog fields` or `schema`.
For SQL use `query --file C:\work\trial\question.sql --max-rows 1000
--max-bytes 1048576`. Default finite bounds are 10,000 rows, 16 MiB and 30 seconds.
Evidence receives a new UUID file per attempt; retain its path with the answer.
The CLI remains the authority for SQL validation. The helper never launches the
desktop, retries, imports, or modifies configuration. Runtime overrides inherited
from `HAWK_SCOPE_RUNTIME` are removed so the selected package supplies the runtime.
