# Results and explanation

The helper checks exit status, `api_version: 1` and `ok`. Keep the original envelope,
column descriptors and row arrays; duplicate column names are possible. Integers
and decimals encoded as decimal strings must stay exact (for example,
`9007199254740993`); never pass them through floating point. JSON null is absence,
not zero. Preserve arrays, base64 blobs and nonfinite float encodings.

Raw rows represent observations. Analytical values can be carried. Include the
actual origin field/source/sequence/source time/session time from discovered origin
columns, not the current event's identity as an invented origin. Local carry is
bounded by robot/session/recording/source/continuity segment. Keep equal-time
observations in source sequence order. A reset starts a new segment. Time filtering
does not erase predecessor origins. Explain carried age only between comparable
clocks: source time minus origin source time in the same source segment, or known
session times. Different sessions are separate timelines. Unknown uncertainty,
alignment or units stay unknown; zero offset is not measured timing accuracy.

Every query's SQL, command, raw stdout/stderr, exit status, limits and envelope live
in its own evidence file. Retain `run_id` and `snapshot_id` with that query and its
contributing robot/session/recording/source/field context. An explicit rerun gets
new evidence and may observe changed inputs; never replace a failed run with earlier
rows. If discovery changed before execution, rediscover explicitly and explain it.

| Outcome | Required answer and next action |
| --- | --- |
| complete with rows | Answer only from actual rows, with SQL, origins and context. |
| empty | Successful no data for this SQL scope; retain SQL and execution context. Do not broaden automatically. |
| limited | Partial output: disclose actual requested row/byte limits and `limit_reason`; do not claim completeness. SQL LIMIT is distinct from a service limit. Do not bypass the bound or paginate separate snapshots as one. |
| error / invalid response | Report actual error and relevant correction (identifier discovery, valid read-only SQL, runtime/library repair). Retain attempted SQL and available context; no stale rows. |
| cancelled | Report cancellation distinctly, retain available context, and stop. No automatic retry. A user-requested rerun is a new execution. |
| timeout | Report process deadline exceeded, not empty success or proven graceful cancellation. No automatic retry; ask the user to narrow scope or explicitly rerun. |
| setup_error | Explain missing executable/library or invalid bounded request before querying; ask for correct setup. |

Deterministic harness cancellation verifies the existing CLI dispatch contract; it
does not establish interactive OS cancellation or installed-agent behavior.
