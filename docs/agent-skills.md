# Headless agent skills

The shared `skills/hawk-scope` bundle answers scoped telemetry questions through
the existing CLI. It contains setup, interpretation/outcome guidance and a Python
3.11+ standard-library runner. It consumes a prepared library; it does not import
logs or modify global agent configuration. The application and skill are separate
portable packages, each with canonical source revision, dirty flag and file hashes.

Build, package and verify using new directories outside the checkout:

```powershell
cargo build --locked --features desktop
python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:\delivery\agent-app
python scripts/package_agent_skills.py --output C:\delivery\agent-skills
python -m unittest discover -s tests -p test_agent_skills.py
cargo test --locked --test cli dispatched_cli_query_retains_starting_interpretation_and_cancel_identity -- --exact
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
