# Results and explanation

## Relations and scoped recovery

`schema` returns each field's raw `relation`, `analytical_relation`, `column_name`
and exact origin-column names. The relations do not expose identical metadata:

| Columns | Raw | Analytical |
| --- | --- | --- |
| `_hs_robot_id`, `_hs_session_id`, `_hs_recording_id`, `_hs_source_id`, `_hs_source_sequence`, `_hs_source_time_us` | Yes | Yes |
| Field value columns | New observations; otherwise null | Interpreted values, including carry |
| `_hs_segment_id`, `_hs_session_time_us`, `_hs_offset_us`, `_hs_alignment_method`, `_hs_uncertainty_us`, `_hs_residual_us` | No | Yes |
| Per-field origin columns returned by schema | No | Yes |

For raw versus interpreted values at the same observation, join on the shared
robot/session/recording/source/sequence keys. Source sequence remains unique within
its source across clock resets; do not join raw on segment or timestamp alone.
Take segment, alignment and value origins from the analytical side.

Example template: replace the angle-bracket tokens using discovery, quote each
relation/field identifier, and escape identity literals. `<value_column>` and
`<origin_sequence_column>` are the exact names from schema, not display labels.
Extend the projection with the other discovered origin columns needed by the answer.

```sql
SELECT a._hs_robot_id, a._hs_session_id, a._hs_recording_id, a._hs_source_id,
       a._hs_source_sequence, a._hs_source_time_us, a._hs_segment_id,
       r."<value_column>" AS raw_value, a."<value_column>" AS interpreted_value,
       a."<origin_sequence_column>" AS origin_sequence
FROM "memory"."raw"."robot_<robot_id>" AS r
JOIN "memory"."analytical"."robot_<robot_id>" AS a
  ON r._hs_robot_id = a._hs_robot_id
 AND r._hs_session_id = a._hs_session_id
 AND r._hs_recording_id = a._hs_recording_id
 AND r._hs_source_id = a._hs_source_id
 AND r._hs_source_sequence = a._hs_source_sequence
WHERE a._hs_robot_id = '<robot_id>'
  AND a._hs_session_id = '<session_id>'
  AND a._hs_source_id = '<source_id>'
ORDER BY a._hs_source_sequence;
```

On an unknown-column error, first recheck schema and this relation distinction.
If a column probe is still needed, use `SELECT *` on the discovered relation with
the same robot/session/source predicates and `AND 1=0` to obtain column descriptors
without observations. Never use an unscoped `SELECT * ... LIMIT 1` as a schema probe.
Keep the failed attempt and describe the correction; do not claim every attempt
was scoped unless its executed SQL proves that.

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
