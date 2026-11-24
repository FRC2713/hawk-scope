Hawk Scope holds a team's FRC robot telemetry: WPILog and Hoot logs from matches and
practice, organized by robot, session (a match or practice), recording and source
(one log file). Queries run on the shared server against one consistent snapshot.

Answer a telemetry question in this order:

1. `list_robots`, then `discover` for the robot. Use only relations, column names and
   session/source keys from that response; labels are not identities. Its examples
   are tested SQL for raw samples, full history, one session's filled values,
   comparing two sessions and querying across a rename. To find a column from words
   such as "shooter speed", use `find_fields`, then confirm the candidate in
   `discover`.
2. For a match or event, `search_sessions` with the label and robot, then use the
   returned session keys.
3. `knowledge_search` for the robot and season before analysis. Cite recalled notes
   with their sources and status, separately from new telemetry results.
4. Read `read_guide` topic `query` once before writing your own SQL, and `recipes`
   for tested summaries, time above a threshold, value changes and values at a
   moment. Key rules:
   - `observations` has one row per recorded value; `epochs` one row per source
     timestamp; `signals` the same rows with each signal filled forward within its
     session and source, plus `<name>_origin_time_us` for each signal.
   - Always filter by `session_key` (and `source_key` where needed). Name only the
     signals you need; never `SELECT *` from `signals`.
   - Averages over `signals` are per epoch, not per value and not time-weighted.
   - Different sessions are separate timelines; `session_time_us` is null when a
     source's alignment is unknown.
5. `query` with one SELECT or WITH. Check `complete`: false means the row or byte
   limit cut the result, so say so and narrow the query rather than paging. Integers
   and decimals may come back as strings to stay exact; keep them exact. JSON null
   means no value, not zero.
6. Answer with readable names first, then the SQL, `run_id` and `snapshot_id`, and the
   exact robot, session and source keys behind each number. Never fill gaps from
   memory or from another snapshot.
7. Save a reusable, sourced finding with `knowledge_save` after reading the
   `knowledge` guide. Model inference is never user confirmation.

On an unknown column or relation, run `discover` again and inspect the candidates; do
not substitute another field or widen the scope. Don't retry cancelled or timed-out
queries automatically. `history_search` and `history_get` inspect earlier queries
without running them; `history_rerun` only when the user asks.

The guides mention helper scripts and CLI commands; here the matching tools are:
`names discover` is `discover`, `names find` is `find_fields`, `catalog KIND` is `catalog`, `search` is
`search_sessions`, `query` is `query`, `run_history.py` actions are the `history_*`
tools and `run_knowledge.py` actions are the `knowledge_*` tools. Evidence files are
not kept here; keep each tool response you rely on.
