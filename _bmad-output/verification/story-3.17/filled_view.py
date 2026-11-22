"""Plain filled view in pinned DuckDB 2.0 + DuckLake, over a copy of the Parquet. No FILTER clauses.

Usage: filled_view.py REPO DIR setup WIDTH
       filled_view.py REPO DIR WIDTH SOURCE|all MODE
DIR holds telemetry/*.parquet and fields/*.parquet copies; cols.csv is in the working directory.
"""
import csv
import re
import sqlite3
import sys
import time
from pathlib import Path

import duckdb

repo, base = Path(sys.argv[1]), Path(sys.argv[2])
setup = sys.argv[3] == "setup"
width = int(sys.argv[4] if setup else sys.argv[3])
root = base / f"lake{width}"

PAYLOAD = {"boolean": "value_boolean", "int64": "value_bigint", "float": "value_float", "double": "value_double",
           "string": "value_varchar", "json": "value_varchar", "boolean[]": "value_boolean_list",
           "int64[]": "value_bigint_list", "float[]": "value_float_list", "double[]": "value_double_list",
           "string[]": "value_varchar_list"}
READABLE = {"f_e0de5f1c3f924df195ddccb6ba8e8336": "SystemStats/BatteryVoltage",
            "f_078db4c821de4480ac34e1c0e7bbc105": "SystemStats/BatteryCurrent",
            "f_f68e34d9167248d2aabc8306c89026f8": "Drive/Module0/DriveVelocityRadPerSec"}
order = list(READABLE)
cols = sorted(csv.reader(open("cols.csv")), key=lambda c: order.index(c[0]) if c[0] in READABLE else 3)[:width]
names = [READABLE.get(c[0], c[0]) for c in cols]
KEYS = "source_id, segment_id"
W = f"OVER (PARTITION BY {KEYS} ORDER BY source_time_us ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)"


def s(value):
    return "'" + str(value).replace("'", "''") + "'"


if setup:
    root.mkdir()
    (root / "data").mkdir()
    catalog = sqlite3.connect(root / "catalog.sqlite")
    catalog.execute("PRAGMA journal_mode=wal").fetchone()
    catalog.close()

conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
conn.execute("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false")
conn.execute(f"SET threads=4; SET memory_limit='1GB'; SET temp_directory={s((base / 'spill').as_posix())}; "
             "SET max_temp_directory_size='1GB'")
for extension in ("sqlite_scanner", "ducklake"):
    conn.execute("LOAD " + s((repo / f"runtime/windows_amd64/{extension}.duckdb_extension").as_posix()))
conn.execute(f"ATTACH {s('ducklake:sqlite:' + (root / 'catalog.sqlite').as_posix())} AS lake "
             f"(DATA_PATH {s((root / 'data').as_posix())}, AUTOMATIC_MIGRATION false"
             + (")" if setup else ", READ_ONLY)"))
conn.execute("USE lake")

if setup:
    started = time.perf_counter()
    telemetry = s((base / "telemetry/*.parquet").as_posix())
    conn.execute("CREATE SCHEMA telemetry; CREATE SCHEMA catalog; CREATE SCHEMA epochs; CREATE SCHEMA signals")
    conn.execute(f"CREATE TABLE telemetry.robot AS SELECT * FROM read_parquet({telemetry}) LIMIT 0")
    for path in sorted((base / "telemetry").glob("*.parquet")):
        conn.execute(f"CALL ducklake_add_data_files('lake', 'robot', {s(path.as_posix())}, schema => 'telemetry')")
    conn.execute("CREATE TABLE catalog.fields AS SELECT DISTINCT id, source_id, name, column_name "
                 f"FROM read_parquet({s((base / 'fields/*.parquet').as_posix())})")
    conn.execute("CREATE TABLE catalog.bounds AS SELECT source_id, 0::BIGINT AS segment_id, "
                 "min(source_sequence) AS lo, max(source_sequence) AS hi FROM telemetry.robot GROUP BY source_id")
    pivot, filled = [], []
    for (column, kind), name in zip(cols, names):
        key = f"CASE WHEN f.column_name='{column}' THEN t.source_sequence END"
        pivot.append(f'arg_max(t.{PAYLOAD.get(kind, "value_blob")}, {key}) AS "{name}"')
        filled.append(f'last_value("{name}" IGNORE NULLS) {W} AS "{name}"')
        filled.append(f'last_value(CASE WHEN "{name}" IS NOT NULL THEN source_time_us END IGNORE NULLS) {W} '
                      f'AS "{name}_origin_time_us"')
    ready = time.perf_counter()
    conn.execute("BEGIN")
    conn.execute(f'CREATE VIEW epochs."148" AS SELECT t.source_id, b.segment_id, t.source_time_us, {", ".join(pivot)} '
                 "FROM telemetry.robot t JOIN catalog.fields f ON f.id=t.field_id "
                 "JOIN catalog.bounds b ON b.source_id=t.source_id AND t.source_sequence BETWEEN b.lo AND b.hi "
                 "GROUP BY t.source_id, b.segment_id, t.source_time_us")
    conn.execute(f'CREATE VIEW signals."148" AS SELECT {KEYS}, source_time_us, {", ".join(filled)} FROM epochs."148"')
    conn.execute("COMMIT")
    print(f"setup width={width} data={ready - started:.2f}s publish={time.perf_counter() - ready:.2f}s")
    sys.exit()

source, mode = sys.argv[4], sys.argv[5]
where = "" if source == "all" else f"WHERE source_id='{source}'"
V, A, D = (f'"{n}"' for n in READABLE.values())
three = (f"SELECT source_id[1:6] AS src, count(*) AS n, avg({V} * {A}) AS watts, max(abs({D})) AS peak "
         f'FROM signals."148" {where} GROUP BY 1 ORDER BY 1')
wide = ", ".join(f'count("{n}")' for n in names[:50])
query = {
    "three": three,
    "age": f'SELECT count(*), max(source_time_us - "SystemStats/BatteryCurrent_origin_time_us"), avg({A}) '
           f'FROM signals."148" {where}',
    "count": f'SELECT count(*) FROM signals."148" {where}',
    "fifty": f'SELECT {wide} FROM signals."148" {where}',
    "notnull": f'SELECT count(*) FROM signals."148" {(where + " AND") if where else "WHERE"} {V} > 11',
    "sample": f"""WITH f AS (SELECT source_time_us, {V} AS v FROM signals."148" {where}),
t AS (SELECT unnest(range(min(source_time_us), max(source_time_us), 20000)) AS t FROM f)
SELECT count(*), avg(f.v) FROM t ASOF JOIN f ON t.t >= f.source_time_us""",
    "window": f"""WITH b AS (SELECT min(source_time_us) + 120000000 AS lo FROM epochs."148" {where}),
w AS (SELECT s."{names[3] if width > 3 else names[0]}" AS v FROM signals."148" s, b
      {(where + " AND") if where else "WHERE"} source_time_us BETWEEN lo AND lo + 1000000)
SELECT count(*), count(v) FROM w""",
    "star": f'SELECT * FROM signals."148" {where} LIMIT 100',
}[mode]

started = time.perf_counter()
text = "\n".join(r[1] for r in conn.execute("EXPLAIN (FORMAT JSON) " + query).fetchall())
planning = time.perf_counter() - started
kept = f"arg_max={text.count('arg_max(')} last_value={text.count('last_value(')}"
times, rows = [], []
for _ in range(1 if mode == "star" else 3):
    started = time.perf_counter()
    rows = conn.execute(query).fetchall()
    times.append(time.perf_counter() - started)
times.sort()
print(f"{mode:8} width={width} src={source[:6]} plan={planning:.3f}s run={times[len(times) // 2]:.3f}s {kept}")
if mode == "three":
    for row in rows:
        print("   ", row)
elif mode not in ("star", "fifty"):
    print("   ", rows[:2])
