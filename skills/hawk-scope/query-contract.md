# Results and explanation

## Relations and scoped recovery

Use `names discover --robot ID` through `scripts/run_query.py`. One response
publishes exact raw `relation`, `preferred` column, immutable session/source keys,
original paths, types, aliases, and analytical bindings for one snapshot. Never
construct query names from display labels. List every matching candidate with
robot/season/session/source context before selecting an exact binding; duplicate
labels are not identities. A label predicate matches all equal labels.

Use the response's executable examples for these four tasks:

| Task | Published SQL |
| --- | --- |
| Inspect one field's non-null raw samples | `fields[].raw_example` |
| Inspect the full raw observation history, including nulls | `fields[].full_history_example` |
| Select one session's analytical samples | `analytical[].session_example` |
| Compare two sessions | `analytical[].comparison_example` |
| Query across a field rename | mapped `analytical[].rename_example` |

Examples include LIMIT 1000. They show at most 1,000 rows; do not describe a bounded
raw-history example as the entire source history.

Inspect the keys in each example before execution: examples choose published
sessions, not necessarily the sessions the user requested. Select exact keys from
discovery when adapting scope. Comparisons use sample-row averages for numeric
values, not time-weighted means; nonnumeric examples count non-null samples.
Only an explicit mapping establishes equivalence across field names.

Ordinary SQL uses `observations.<published relation>` or `signals.<published relation>`
and explicit readable columns, `session_key` and (for exact raw fields) `source_key`.
Preserve the emitted projection, order and LIMIT. Quote identifiers by doubling
embedded double quotes and literals by doubling apostrophes. Never use IDs,
`robot_<hex>`, `f_<id>`, catalog joins or `SELECT *` as ordinary templates.

Raw metadata includes `robot_key`, `robot_name`, `session_key`, `session_name`,
`source_key`, `source_time_us` and `source_sequence`. Analytical metadata also
includes `session_time_us`. Raw values are sparse observations; analytical values
may carry. For per-value attribution use the exact `origin_columns` from discovery.
Advanced continuity/alignment details remain in the discovered durable analytical
relation; `schema` supplies its exact names. Join raw and analytical rows on the
robot/session/source/sequence identity, never timestamp alone.

On an unknown relation or column error refresh `names discover` and inspect the
exact candidate again. Do not silently substitute a different field, broaden the
scope or rerun. Retain the failed attempt. Discovery and execution may be separate
snapshots; a changed mapping can intentionally retire a binding.

## Values and outcomes

The helper checks exit status, `api_version: 1` and `ok`. Keep the original envelope,
column descriptors and row arrays; duplicate column names are possible. Integers
and decimals encoded as decimal strings must stay exact (for example,
`9007199254740993`); never pass them through floating point. JSON null is absence,
not zero. Preserve arrays, base64 blobs and nonfinite float encodings.

Raw rows represent observations. Include the
full scoped observation sequence when explaining raw history or raw versus
interpreted values, including rows where the selected raw field is NULL. A NULL
means no new value for that field on that row; do not drop it with `IS NOT NULL`
and then call the result the entire history. If the question explicitly asks for
non-null samples, disclose that filter and describe only that subset. Successful
query completion means complete for its SQL, not complete for a broader question.

Analytical values can be carried. Include the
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

## Report attribution

For portable HTML, follow [report-contract.md](report-contract.md). Retain each
complete query helper envelope and all contributing robot/session/recording/source
names and identities, field identities, source sequence/time, continuity segment,
placement and unknown uncertainty. Select actual value-origin field/source/sequence/
time columns alongside interpreted values. Raw relations do not contain those
analytical origin columns. Aggregate results need explicit contributing context;
never recover missing attribution from a later query snapshot. Separate executions
remain separate datasets. Rendering retained evidence never reruns SQL.


## Requested context and history

Use `query --name NAME --robot ID --session ID --source ID` to retain known requested
context. These flags are not SQL predicates or proof of contribution; SQL must still
scope the actual rows. Session label search is `search TEXT --robot ID`; inspect its
stored event/match metadata before resolving a match. No shared clock follows from
a matching label. The helper syncs an immutable `*-dispatch.json` before launch and
writes a separate final attempt, retaining exact SQL even after interruption.

Preserve `history_save` independently of query outcome. Successful rows remain
successful when final saving fails. `history_not_run` means initial saving failed
and SQL did not run. Retain operation identity; explicit save retry never executes
SQL. Cancellation, uncertain process termination and failed writes never authorize
a blind retry. See history-contract.md.
