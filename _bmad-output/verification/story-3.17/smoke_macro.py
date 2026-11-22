"""Smoke test: can the pinned DuckLake store the signals table macro? Disposable catalog only.

Usage: smoke_macro.py REPO
       smoke_macro.py REPO --read ROOT ALIAS
"""
import json
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

import duckdb

REPO = Path(sys.argv[1])
NAMES = ["Drive/Speed", "SystemStats/BatteryVoltage", 'Odd "Name"', "It's here", "Mixed Case",
         "wanted", "s6", "s7", "s8", "s9"]


def q(name):
    return '"' + name.replace('"', '""') + '"'


def s(value):
    return "'" + str(value).replace("'", "''") + "'"


def connect(root, alias, readonly=False):
    conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
    conn.execute("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; "
                 "SET threads=2; SET memory_limit='256MB'")
    for name in ("sqlite_scanner", "ducklake"):
        conn.execute("LOAD " + s((REPO / f"runtime/windows_amd64/{name}.duckdb_extension").as_posix()))
    conn.execute(f"ATTACH {s('ducklake:sqlite:' + (root / 'catalog.sqlite').as_posix())} AS {alias} "
                 f"(DATA_PATH {s((root / 'data').as_posix())}, AUTOMATIC_MIGRATION false"
                 + (", READ_ONLY)" if readonly else ")"))
    return conn


def view():
    columns = ", ".join(
        f"arg_max(value, CASE WHEN name={s(n)} THEN seq END) AS {q(n)}" for n in NAMES)
    return (f'CREATE VIEW epochs."148" AS SELECT session_key, source_key, segment_id, source_time_us, {columns} '
            "FROM telemetry.logged GROUP BY session_key, source_key, segment_id, source_time_us")


MACRO = r'''CREATE MACRO signals."148"(wanted) AS TABLE
SELECT session_key, source_key, segment_id, source_time_us,
       last_value(COLUMNS(wanted) IGNORE NULLS) OVER w,
       last_value(CASE WHEN COLUMNS(wanted) IS NOT NULL THEN source_time_us END IGNORE NULLS)
         OVER w AS "\0_origin_time_us"
FROM epochs."148"
WINDOW w AS (PARTITION BY session_key, source_key, segment_id ORDER BY source_time_us
             ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)'''


def attempt(conn, label, sql):
    try:
        result = conn.execute(sql).fetchall()
        print("ok  ", label, json.dumps(result, default=str)[:300], flush=True)
    except duckdb.Error as error:
        print("FAIL", label, str(error)[:700].replace("\n", " | "), flush=True)


if len(sys.argv) > 2:
    root, alias = Path(sys.argv[3]), sys.argv[4]
    conn = connect(root, alias, True)
    attempt(conn, f"{alias}: qualified, no USE",
            f"SELECT * FROM {alias}.signals.\"148\"(['Drive/Speed']) ORDER BY ALL")
    conn.execute("USE " + alias)
    attempt(conn, f"{alias}: after USE",
            "SELECT * FROM signals.\"148\"(['wanted','It''s here']) ORDER BY ALL")
    attempt(conn, f"{alias}: ASOF",
            "WITH f AS (SELECT * FROM signals.\"148\"(['Drive/Speed'])) "
            "SELECT count(*) FROM (SELECT unnest(range(0, 30, 5)) AS t) g ASOF JOIN f ON g.t >= f.source_time_us")
    conn.close()
    sys.exit()

print("duckdb", duckdb.__version__, flush=True)
with tempfile.TemporaryDirectory(prefix="macro-gate-") as directory:
    root = Path(directory)
    catalog = sqlite3.connect(root / "catalog.sqlite")
    assert catalog.execute("PRAGMA journal_mode=wal").fetchone() == ("wal",)
    catalog.close()
    conn = connect(root, "lake")
    conn.execute("USE lake; CREATE SCHEMA telemetry; CREATE SCHEMA epochs; CREATE SCHEMA signals; "
                 "CREATE TABLE telemetry.logged(session_key VARCHAR, source_key VARCHAR, segment_id BIGINT, "
                 "source_time_us BIGINT, seq BIGINT, name VARCHAR, value BIGINT)")
    rows = [("S1", "A", 0, 10, 0, "Drive/Speed", 1), ("S1", "A", 0, 10, 1, "Drive/Speed", 42),
            ("S1", "A", 0, 15, 2, "wanted", 7), ("S1", "A", 0, 20, 3, "wanted", 8),
            ("S2", "B", 0, 10, 0, "It's here", 11), ("S2", "B", 0, 12, 1, "Drive/Speed", 6)]
    conn.executemany("INSERT INTO telemetry.logged VALUES (?,?,?,?,?,?,?)", rows)
    conn.execute("BEGIN")
    attempt(conn, "create view", view())
    attempt(conn, "create macro", MACRO)
    attempt(conn, "commit", "COMMIT")
    attempt(conn, "same connection", "SELECT * FROM signals.\"148\"(['Drive/Speed']) ORDER BY ALL")
    attempt(conn, "stored macro",
            "SELECT schema_name, function_name, function_type, macro_definition FROM duckdb_functions() "
            "WHERE database_name='lake'")
    conn.close()
    for alias in ("first_reader", "second_reader"):
        done = subprocess.run([sys.executable, "-I", __file__, str(REPO), "--read", str(root), alias])
        print("reader exit", done.returncode, flush=True)
