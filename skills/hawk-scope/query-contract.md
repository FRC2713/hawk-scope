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
| Select one session's filled samples of one signal | `analytical[].session_example` |
| Compare two sessions | `analytical[].comparison_example` |
| Query across a field rename | mapped `analytical[].rename_example` |

Examples include LIMIT 1000. They show at most 1,000 rows; do not describe a bounded
raw-history example as the entire source history.

Inspect the keys in each example before execution: examples choose published
sessions, not necessarily the sessions the user requested. Select exact keys from
discovery when adapting scope. Comparisons average over epochs for numeric values,
not over recorded values and not time-weighted; nonnumeric examples count non-null
epochs. Only an explicit mapping establishes equivalence across field names.

Ordinary SQL uses `observations.<published relation>`, `epochs.<published relation>`
or `signals.<published relation>` and explicit readable columns, `session_key` and
(for exact raw fields) `source_key`. Preserve the emitted projection, order and
LIMIT. Quote identifiers by doubling embedded double quotes and literals by
doubling apostrophes. Never use IDs, `robot_<hex>`, `f_<id>`, catalog joins or
`SELECT *` as ordinary templates.

| Relation | One row per | Values |
| --- | --- | --- |
| `observations` | recorded value | sparse; null where another field was logged |
| `epochs` | session, source and source timestamp | the last value logged at that time; null where not logged |
| `signals` | the same rows as `epochs` | each signal filled forward in time within its session and source, with `<name>_origin_time_us` |

Raw metadata includes `robot_key`, `robot_name`, `session_key`, `session_name`,
`source_key`, `source_time_us` and `source_sequence`. `epochs` and `signals` have
`session_time_us` instead of `source_sequence`. Each source file has one clock;
values logged late, as Hoot logs often are, take their place by time.
`session_time_us` is null when the source's alignment is unknown.

Name only the signals you need. Each named signal adds work, so `SELECT *` or a long
column list can exhaust memory even with `LIMIT`. Averages over `signals` are per
epoch: one loop counts once however many values it logged, and it is not weighted
by time. Sample at a fixed interval in the query; changing the interval needs no
republishing. Each reference to `signals` fills it again, so read it once:

- Last value in each interval that has an epoch, in one pass:
  `SELECT source_key, source_time_us // 20000 AS slot, arg_max("<name>", source_time_us) AS "<name>" FROM signals.<robot> WHERE session_key = '<key>' GROUP BY source_key, slot`
- A value at every grid point, including gaps with no epochs: generate the grid
  with `range` and join it to `signals` with `ASOF JOIN`. This reads `signals`
  twice, once for the grid's bounds, and takes about three times as long.

`signals` fills values only from the same source. To use a value from another
source in the same session, run the cross-source query below with the robot's
published relation, the session and target source keys, and one signal. It takes
the latest value logged strictly earlier in session time by another aligned source,
only inside the overlap of the two sources' time ranges. Unknown alignment gives null.
When several sources log the signal at the same session time, equal values give that
value and different values give null; earlier values are not used instead.

<!-- cross-source query: tests run this text -->
```sql
WITH target AS (
  SELECT min(session_time_us) AS lo, max(session_time_us) AS hi
  FROM epochs."{robot}"
  WHERE session_key = '{session}' AND source_key = '{target}' AND session_time_us IS NOT NULL
), origins AS (
  SELECT source_key, min(session_time_us) AS lo, max(session_time_us) AS hi
  FROM epochs."{robot}"
  WHERE session_key = '{session}' AND source_key <> '{target}' AND session_time_us IS NOT NULL
  GROUP BY source_key
), pairs AS (
  SELECT o.source_key, greatest(t.lo, o.lo) AS lo, least(t.hi, o.hi) AS hi
  FROM target t JOIN origins o ON o.lo <= t.hi AND o.hi >= t.lo
), candidates AS (
  SELECT e.session_time_us, max(v.hi) AS overlap_end,
         CASE WHEN count(DISTINCT e."{signal}") = 1 THEN any_value(e."{signal}") END AS value
  FROM pairs v JOIN epochs."{robot}" e
    ON e.session_key = '{session}' AND e.source_key = v.source_key
   AND e.session_time_us BETWEEN v.lo AND v.hi
  WHERE e."{signal}" IS NOT NULL
  GROUP BY e.session_time_us
)
SELECT t.source_time_us, t.session_time_us,
       CASE WHEN t.session_time_us <= c.overlap_end THEN c.value END AS value,
       CASE WHEN t.session_time_us <= c.overlap_end AND c.value IS NOT NULL
            THEN c.session_time_us END AS origin_session_time_us
FROM epochs."{robot}" t
ASOF LEFT JOIN candidates c ON t.session_time_us > c.session_time_us
WHERE t.session_key = '{session}' AND t.source_key = '{target}'
ORDER BY t.source_time_us
```

For the source, field and sequence behind a filled value, query `observations` for
the same session and source at `<name>_origin_time_us`; the last row by
`source_sequence` at that time supplied it. Join raw and filled rows on
robot/session/source keys and source time. A cross-source origin is a session time;
when equal values meet there, every source that logged the signal at that time supplied it.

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

Filled values can be carried. Report `<name>_origin_time_us` with each filled
value, not the current row's time as an invented origin. Carry never crosses a
session or source. Time filtering does not erase carried values.
Explain age within one source: `source_time_us` minus the origin time. The
origin's session time is that time plus the source's offset, or unknown when
alignment is unknown. Different sessions are separate timelines.
Unknown uncertainty, alignment or units stay unknown; zero offset is not measured
timing accuracy. Automatic placement reports a measured uncertainty in microseconds
(`catalog alignments`): a few milliseconds from clock anchors, about 20–35 ms from
enable transitions. Do not order or compare events from two sources closer than it.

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
names and identities, field identities, source sequence/time,
placement and unknown uncertainty. Select each filled value's `<name>_origin_time_us`
alongside it. Raw relations do not contain origin columns. Aggregate results need explicit contributing context;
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
