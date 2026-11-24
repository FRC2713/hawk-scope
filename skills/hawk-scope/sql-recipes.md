# SQL recipes

Tested queries for common questions. Replace `{robot}` with the robot's published
relation name and `{signal}` with a readable column, both from `names discover`
(double any `"` inside them), and `{session}` and `{source}` with keys from the same
response (double any `'`). Each recipe keeps explicit session and source predicates;
widen the scope only when the question asks for it. Pass SQL with `--file` rather
than `--sql`: shells treat quotes, `$` and `!` differently.

## Summarize a signal per session

Count, minimum, maximum and mean over the epochs that have a value. The mean is per
epoch, not per second; use the next recipe for time.

<!-- recipe: summary -->
```sql
SELECT session_key,
       count("{signal}") AS epochs_with_value,
       min("{signal}") AS min_value,
       max("{signal}") AS max_value,
       avg("{signal}") AS mean_per_epoch
FROM signals."{robot}"
WHERE session_key = '{session}'
GROUP BY session_key
ORDER BY session_key
```

## Time above a threshold in one source

Each filled value lasts until the source's next epoch, so this is weighted by time.
The last epoch has no next one and counts for nothing. Times are seconds of source
time.

<!-- recipe: time_above -->
```sql
WITH s AS (
  SELECT "{signal}" AS value,
         lead(source_time_us) OVER (ORDER BY source_time_us) - source_time_us AS lasts_us
  FROM signals."{robot}"
  WHERE session_key = '{session}' AND source_key = '{source}'
)
SELECT sum(lasts_us) FILTER (WHERE value > {threshold}) / 1e6 AS seconds_above,
       sum(lasts_us) FILTER (WHERE value IS NOT NULL) / 1e6 AS seconds_with_value
FROM s
```

## Changes of a recorded value

Each recorded value that differs from the one before it, in logged order. Rows where
this field wasn't logged are left out, so say "recorded changes", not "full history".

<!-- recipe: changes -->
```sql
SELECT source_time_us, source_sequence, "{signal}"
FROM (
  SELECT source_time_us, source_sequence, "{signal}",
         lag("{signal}") OVER (ORDER BY source_time_us, source_sequence) AS previous
  FROM observations."{robot}"
  WHERE session_key = '{session}' AND source_key = '{source}' AND "{signal}" IS NOT NULL
)
WHERE previous IS DISTINCT FROM "{signal}"
ORDER BY source_time_us, source_sequence
```

## Value at a moment

The latest value at or before a source time, with the time it was logged.

<!-- recipe: value_at -->
```sql
SELECT source_time_us, "{signal}", "{signal}_origin_time_us"
FROM signals."{robot}"
WHERE session_key = '{session}' AND source_key = '{source}' AND source_time_us <= {time_us}
ORDER BY source_time_us DESC
LIMIT 1
```

## Pitfalls

- A `LIMIT` doesn't scope a query; always filter by session and source.
- `SELECT *` from `signals` fills every signal and can exhaust memory.
- JSON null means no value, not zero. Integers may come back as strings to stay exact.
- `session_time_us` is null when a source's alignment is unknown; source times from
  two sources are on different clocks.
- Sessions are separate timelines: never subtract times across sessions.
