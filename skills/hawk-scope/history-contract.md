# History inspection and explicit reuse

Use the verified interpreter and installed `scripts/run_history.py`, with the same
required `--cli`, `--library` (or `--remote URL`), `--evidence` and bounded
`--timeout-seconds` options. With `--remote`, `retry` isn't available: history saving
can only be retried on the server's own computer.

- `search --text TEXT --limit 20` accepts optional `--outcome`, `--robot`, `--session`,
  `--source`, `--before`. Limit is 1–100. Text is literal, not a wildcard expression.
- `get --id ID` inspects SQL, outcome, limits and context without execution.
- `rerun --id ID` requires an explicit user rerun request. It inspects the immutable
  original SQL/limits, then creates one linked execution against current inputs.
- `retry --operation-id ID` retries only history saving, never SQL execution.

Search `has_history=false` is empty history; an empty page with `has_history=true`
is no match. Missing identity and read failures remain errors. Requested context
is not proven contribution and not an implicit SQL predicate. History stores no
result rows and cannot restore old snapshots. Preserve original executions/reports.

For an inspection request, stop after search/get. Do not execute stored SQL as a
"baseline" or to verify what it used to return. If the user requests import followed
by rerun, inspect, import the requested files, and rerun once in that order. A new
baseline would be an additional execution and cannot establish the old result.
Use an earlier retained report for old values, or say those values are unavailable.
After rerun, answer/render from the captured result without another query.

A rerun retains `source_history_id`, the original inspection, exact SQL/limits,
new run/snapshot identity and actual outcome. Missing inputs fail without
substitution. The pre-dispatch file survives interruption; do not blind-retry a
cancelled or uncertain execution. Final history-save status is independent of query
success. Initial `history_not_run` means no query ran. Save retry cannot be used as
a report dataset. Render a new report using captured successful rerun evidence only;
rendering, opening an old report and inspection never rerun SQL.
