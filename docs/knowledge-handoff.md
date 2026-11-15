# Knowledge handoff

Knowledge lives in the existing DuckLake catalog, metadata schema 7 for new libraries. Layout 1 and
archive format 4 are unchanged. Read-only opening accepts schema 5 without
migration; the first knowledge write atomically creates the two knowledge tables
and advances metadata to 6. Versions 1–4 still need original-log recovery; newer
versions fail without migration. History first-write upgrades schema 5/6 atomically to 7; see [history handoff](history-handoff.md).

`knowledge create|update --request FILE`, `get --id ID`,
`operation --operation-id ID` and `search` require explicit `--library PATH`.
Search requires `--robot ID`, `--season YEAR`, or explicit maintenance `--all`.
Robot recall includes its stored season and globals; season recall excludes robot
notes. `--limit` is 1–100 (default 20), with `more`. Inputs are at most 1 MiB,
titles 256 bytes, claims 16 KiB, search text 4096 bytes and operation IDs 128 bytes.
Creation/update timestamps are decimal Unix milliseconds stored as strings; source
and user-confirmation timestamps retain the supplied attributed text.

See [knowledge-contract.md](../skills/hawk-scope/knowledge-contract.md) for the
complete request and evidence shape. Notes retain ordered typed evidence in JSON;
inspection never executes SQL. Captured excerpts and historical snapshots do not
promise rerun reproducibility. Confirmation binds the resulting claim and scope;
substantive edits expire unchanged prior confirmation. Title-only edits preserve it.

The writer takes lifecycle then writer locks. Record and full operation outcome
publish together in one transaction. Stable operation identities replay their
original outcome; changed-input reuse fails. Stale input and current revision are
returned and retained in the operation ledger. The helper fsyncs the request and
dispatch record before launching the CLI, preserving recovery even after process
interruption. Commit-acknowledgement errors reconcile on an independent connection;
failed reconciliation is explicitly uncertain. Inspect operation identity before
reporting saved, and never blind-retry a conflicting edit.

Backup dynamically includes both tables. Restore accepts archive 4 with schema 5
or 6 (and schema 7 with history), verifies original contents in private staging, then upgrades schema 5 there
before publishing a separate destination. Retry identities, confirmation and exact
captured evidence survive without external sources or report files.

## Verification

```powershell
cargo test --locked knowledge
cargo test --locked backup
cargo test --locked --test cli
python -m unittest discover -s tests -p test_agent_skills.py
python scripts/verify_knowledge.py --help
python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:\delivery\knowledge-app
python scripts/package_agent_skills.py --output C:\delivery\knowledge-skills
python scripts/verify_knowledge.py --application C:\delivery\knowledge-app --skills C:\delivery\knowledge-skills --output C:\delivery\knowledge-evidence
python scripts/verify_knowledge.py --run-agents C:\delivery\knowledge-evidence
```

The fixture checks three robots/two seasons/global applicability against literal
expected membership, exact integer/null evidence, and a separate restored library.
The agent mode installs skill copies in fresh workspaces outside the checkout and
retains actual launch/version/prompt/transcript and helper request/response files.
Review transcript loading evidence and all four phases for each agent. This does
not complete the separate person-performed 3.7 acceptance or Linux/macOS release
checks; those remain pending.

## Recorded Windows run (2026-11-15)

Final packages: `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-app-v2` and
`hawk-knowledge-skills-v2`. Evidence: `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-evidence-v2`.
`setup.json` retains both package manifests; `oracle.json` retains literal membership
and exact row expectations. `verification.json`, `reviewer/agent-audit.json` and
`reviewer/semantic-review.json` record scope and results. All eight real agent
phases completed with exit 0, with installed loading traces and immutable helper
request/response artifacts. Agent versions are in each launch record.

Passed checks: formatting; 3 focused knowledge tests; 20 CLI tests; 6 backup unit
checks; 5 backup integration tests plus the newer-schema rejection case; 8 Python
skill/helper/package tests; desktop previous-result/cancellation and rendered
snapshot-retention regressions. One concurrent backup run received Windows access
denied at archive publication; the isolated retry and full serial unit suite passed.

The superseded v1 run is retained separately: Codex's first fresh recall could not
rediscover Python and fell back to files. It does not count as successful CLI recall.
Final v2 supplies a verified absolute interpreter and separate restored libraries.
Claude's final recall correctly retrieved the confirmed definition, but also used
a prior query evidence file for its detailed raw table and overstated that no other
telemetry evidence was retained. The older fixture note contains additional raw
results; independent catalog/restore verification covers those results. This answer
quality caveat is retained for review rather than treating agent prose as an oracle.

Reproduce the structural audit with:
`python scripts/verify_knowledge.py --audit C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-evidence-v2`.
Existing human and other-platform acceptance remains pending.

## Review fixes

Quick review found and fixed nested decimal-list validation and successful-operation
ledger integrity checks. Five focused knowledge tests now cover exact nested query
values, original-result replay after later edits, and corrupted outcome rejection.
The patched application package is `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-app-v3`;
its independent fixture/restore evidence is `C:/Users/wtoth/AppData/Local/Temp/hawk-knowledge-patched-oracle`.
The eight installed-agent conversations above used v2; the skill/helper is unchanged.
The v3 validator regressions and package oracle verify the subsequent core fixes.
