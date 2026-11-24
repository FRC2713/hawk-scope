# Agent evals

Questions with known answers, asked through headless Claude Code in three modes:

- **local**: the skill with the CLI and a library path.
- **remote**: the skill's helpers against `hawk-scope serve`, with only a URL and token.
- **mcp**: only the server's `/mcp` tools, as a claude.ai connector sees them.

These evals are kept outside `skills/` so agents never see the answers.

`build_library.py` generates WPILogs from piecewise definitions for two robots: Hawk
2026, with Qual 12, Qual 27 and a practice session, and Hawk 2025, which also has a
Qual 12. It imports them, then checks each gold answer in `questions.json` with the CLI.
Each question has a tool-call budget. The budget is a target, not part of pass/fail.

```sh
python evals/build_library.py --cli target/debug/hawk-scope.exe --output <new dir>
python evals/run_evals.py --cli target/debug/hawk-scope.exe --library <new dir>/library \
  --output <new results dir> [--modes local,remote,mcp] [--questions max_shooter] [--model sonnet]
```

Runs use the account signed in to `claude`. Each run costs a few cents with Sonnet.
Every run's workspace holds its `transcript.jsonl` and `result.json`. `results.json`
summarizes passes, budgets and cost per mode. Run both scripts under a memory cap
(see AGENTS.md).
