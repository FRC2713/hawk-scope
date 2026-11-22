"""Which part of the published view shape defeats pruning and pushdown? Isolated library copy only.

Usage: shapes.py REPO COPY create WIDTH
       shapes.py REPO COPY WIDTH VARIANT SESSION|all three|count|star
Variants:
  published    the shape the gate published: names joined after grouping, correlated title
  plain_title  the same without the correlated title subquery
  keyed        stable keys stored with the segment bounds and grouped on, labels joined afterwards
  keyed_title  keyed, with the practice-session title from a join instead of a correlated subquery
"""
import re
import sys
import time
from pathlib import Path

import duckdb

repo, root = Path(sys.argv[1]), Path(sys.argv[2]).resolve()
assert "scratchpad" in root.parts, "copies only"
create = sys.argv[3] == "create"
width = int(sys.argv[4] if create else sys.argv[3])
VARIANTS = ("published", "plain_title", "keyed", "keyed_title")

conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
conn.execute("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=4; "
             f"SET memory_limit='1GB'; SET temp_directory='{(root / 'gate-spill').as_posix()}'; "
             "SET max_temp_directory_size='1GB'")
for extension in ("sqlite_scanner", "ducklake"):
    conn.execute(f"LOAD '{(repo / f'runtime/windows_amd64/{extension}.duckdb_extension').as_posix()}'")
conn.execute(f"ATTACH 'ducklake:sqlite:{(root / 'catalog.sqlite').as_posix()}' AS lake "
             f"(DATA_PATH '{(root / 'data').as_posix()}', AUTOMATIC_MIGRATION false" + (")" if create else ", READ_ONLY)"))
conn.execute("USE lake")

PAYLOAD = {"boolean": "value_boolean", "int64": "value_bigint", "float": "value_float", "double": "value_double",
           "string": "value_varchar", "json": "value_varchar", "boolean[]": "value_boolean_list",
           "int64[]": "value_bigint_list", "float[]": "value_float_list", "double[]": "value_double_list",
           "string[]": "value_varchar_list"}
WANTED = ("/SystemStats/BatteryVoltage", "/SystemStats/BatteryCurrent", "/Drive/Module0/DriveVelocityRadPerSec")
robot, key = conn.execute(
    "SELECT r.id, b.stable_key FROM catalog.robots r JOIN catalog.name_bindings b ON b.entity_id=r.id AND b.kind='robot' "
    "WHERE r.id IN (SELECT robot_id FROM catalog.sources) LIMIT 1").fetchone()
columns = conn.execute(
    "SELECT b.preferred, f.declared_type, f.column_name, f.name FROM catalog.raw_columns o "
    "JOIN catalog.fields f ON f.id=o.field_id AND f.robot_id=o.robot_id "
    "JOIN catalog.name_bindings b ON b.kind='field' AND b.entity_id=f.id WHERE o.robot_id=? "
    f"ORDER BY f.name NOT IN {WANTED}, o.ordinal", [robot]).fetchall()[:width]


def q(name):
    return '"' + name.replace('"', '""') + '"'


if create:
    MATCH = ("CASE WHEN s.kind='match' THEN (CASE s.match_type WHEN 2 THEN 'Qualification' WHEN 3 THEN 'Elimination' "
             "ELSE 'Match' END)||' '||CAST(s.match_number AS VARCHAR) ")
    TAIL = "WHEN ends_with(s.name,'.wpilog') THEN left(s.name,length(s.name)-7) ELSE s.name END"
    title = MATCH + "WHEN EXISTS(SELECT 1 FROM catalog.practice_metadata m WHERE m.session_id=s.id) THEN s.name " + TAIL
    conn.execute(f"CREATE SCHEMA IF NOT EXISTS shape{width}")
    conn.execute(f"CREATE TABLE shape{width}.bounds AS SELECT b.*, sb.stable_key AS session_key, src.stable_key AS source_key "
                 f"FROM gate_epochs_10.bounds b JOIN catalog.sources so ON so.id=b.source_id "
                 "JOIN catalog.recordings rec ON rec.id=so.recording_id "
                 "JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=rec.session_id "
                 "JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=b.source_id AND src.scope=rec.session_id")
    pivot = "".join(
        f",arg_max(t.{PAYLOAD.get(kind, 'value_blob')}, CASE WHEN f.column_name='{column}' THEN t.source_sequence END) AS {q(name)}"
        for name, kind, column, _ in columns)
    blank = "".join(f",p.{q(c[0])}" for c in columns)
    window = ("OVER (PARTITION BY e.session_key, e.source_key, e.segment_id ORDER BY e.source_time_us "
              "ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)")
    filled = "".join(
        f",last_value(e.{q(n)} IGNORE NULLS) {window} AS {q(n)}"
        f",last_value(CASE WHEN e.{q(n)} IS NOT NULL THEN e.source_time_us END IGNORE NULLS) {window} AS {q(n + '_origin_time_us')}"
        for n, *_ in columns)
    for variant in VARIANTS:
        keyed = variant.startswith("keyed")
        extra = ", b.session_key, b.source_key" if keyed else ""
        head = "p.session_key" if keyed else "sb.stable_key AS session_key"
        source = "p.source_key" if keyed else "src.stable_key AS source_key"
        joins = "" if keyed else (
            "JOIN catalog.name_bindings sb ON sb.kind='session' AND sb.entity_id=s.id AND sb.scope=r.id "
            "JOIN catalog.name_bindings src ON src.kind='source' AND src.entity_id=p.source_id AND src.scope=s.id ")
        if variant in ("published", "keyed"):
            label = title
        elif variant == "plain_title":
            label = MATCH + TAIL
        else:
            label = MATCH + "WHEN m.session_id IS NOT NULL THEN s.name " + TAIL
            joins += "LEFT JOIN (SELECT DISTINCT session_id FROM catalog.practice_metadata) m ON m.session_id=s.id "
        conn.execute(f"""CREATE VIEW shape{width}.e_{variant} AS
WITH p AS (SELECT t.source_id, b.segment_id, t.source_time_us{extra}{pivot}
  FROM telemetry.robot_{robot} t JOIN catalog.fields f ON f.id=t.field_id
  JOIN shape{width}.bounds b ON b.source_id=t.source_id AND t.source_sequence BETWEEN b.lo AND b.hi
  GROUP BY t.source_id, b.segment_id, t.source_time_us{extra})
SELECT rb.stable_key AS robot_key, r.name AS robot_name, {head}, {label} AS session_name, {source},
  p.segment_id, p.source_time_us, p.source_time_us+a.offset_us AS session_time_us{blank}
FROM p JOIN catalog.sources so ON so.id=p.source_id
JOIN catalog.recordings rec ON rec.id=so.recording_id
JOIN catalog.sessions s ON s.id=rec.session_id
JOIN catalog.robots r ON r.id=so.robot_id
JOIN catalog.name_bindings rb ON rb.kind='robot' AND rb.entity_id=r.id AND rb.scope=''
{joins}LEFT JOIN catalog.alignments a ON a.source_id=p.source_id AND a.segment_id=p.segment_id AND a.session_id=s.id""")
        conn.execute(f"""CREATE VIEW shape{width}.{variant} AS SELECT e.robot_key, e.robot_name, e.session_key, e.session_name,
  e.source_key, e.segment_id, e.source_time_us, e.session_time_us{filled} FROM shape{width}.e_{variant} e""")
    print(f"created {len(VARIANTS)} shapes at width {len(columns)}")
    sys.exit()

variant, session, mode = sys.argv[4:7]
volts, amps, speed = (q(next(c[0] for c in columns if c[3] == name)) for name in WANTED)
where = "" if session == "all" else f"WHERE session_key='{session}'"
table = f"shape{width}.{variant}"
sql = {
    "three": f"SELECT session_key, count(*), avg({volts}*{amps}), max(abs({speed})) FROM {table} {where} GROUP BY 1 ORDER BY 1",
    "count": f"SELECT count(*) FROM {table} {where}",
    "star": f"SELECT * FROM {table} {where} LIMIT 100",
}[mode]
text = conn.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + sql).fetchall()[0][1]
at = text.find(f"robot_{robot}")
files = re.search(r'Total Files Read": "(\d+)', text[at:])
times = []
for _ in range(1 if mode == "star" else 3):
    started = time.perf_counter()
    rows = conn.execute(sql).fetchall()
    times.append(time.perf_counter() - started)
times.sort()
print(f"{variant:12} w={width} {mode:5} {session[:14]:14} run={times[len(times) // 2]:.3f}s "
      f"arg_max={text.count('arg_max(')} last_value={text.count('last_value(')} files={files and files.group(1)}"
      + (f" first={rows[0]} rows={len(rows)}" if mode != "star" else ""))
