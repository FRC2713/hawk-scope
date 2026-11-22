"""Criterion 1 on pinned native DuckDB, plus diagnosis of the catalog binding failure.

Usage: gate_native.py REPO SMOKE_SCRIPT. Disposable catalogs and 10 columns only.
"""
import json
import re
import sqlite3
import sys
import tempfile
from pathlib import Path

REPO, SMOKE = sys.argv[1], sys.argv[2]
shared = {"__name__": "shared"}
sys.argv = [SMOKE, REPO]
exec(open(SMOKE).read().split("if len(sys.argv) > 2:")[0], shared)
connect, attempt, q, s, NAMES, MACRO, view = (shared[k] for k in ("connect", "attempt", "q", "s", "NAMES", "MACRO", "view"))

import duckdb

CALL = "SELECT source_key, source_time_us, \"Drive/Speed\" FROM %ssignals.\"148\"(['Drive/Speed']) ORDER BY ALL"
W = ("OVER (PARTITION BY session_key, source_key, segment_id ORDER BY source_time_us "
     "ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)")


def make(root, value):
    root.mkdir(parents=True)
    catalog = sqlite3.connect(root / "catalog.sqlite")
    catalog.execute("PRAGMA journal_mode=wal").fetchone()
    catalog.close()
    conn = connect(root, "lake")
    conn.execute("SET autoinstall_known_extensions=false")
    conn.execute("USE lake; CALL lake.set_option('data_inlining_row_limit', 0)")
    conn.execute("CREATE SCHEMA telemetry; CREATE SCHEMA epochs; CREATE SCHEMA signals; "
                 "CREATE TABLE telemetry.logged(session_key VARCHAR, source_key VARCHAR, segment_id BIGINT, "
                 "source_time_us BIGINT, seq BIGINT, name VARCHAR, value BIGINT)")
    rows = [("S1", "A", 0, 10 + 5 * i, i, name, value + i) for i, name in enumerate(NAMES)]
    rows += [("S2", "B", 0, 10 + 5 * i, i, name, value + 100 + i) for i, name in enumerate(NAMES)]
    conn.executemany("INSERT INTO telemetry.logged VALUES (?,?,?,?,?,?,?)", rows)
    conn.execute("BEGIN")
    conn.execute(view())
    conn.execute(MACRO)
    conn.execute("COMMIT")
    conn.close()


def attach(conn, root, alias):
    conn.execute(f"ATTACH {s('ducklake:sqlite:' + (root / 'catalog.sqlite').as_posix())} AS {alias} "
                 f"(DATA_PATH {s((root / 'data').as_posix())}, AUTOMATIC_MIGRATION false, READ_ONLY)")


def plan(conn, sql):
    try:
        text = "\n".join(r[1] for r in conn.execute("EXPLAIN (FORMAT JSON) " + sql).fetchall())
    except duckdb.Error as error:
        return {"error": str(error)[:300]}
    return {"arg_max": len(re.findall(r"arg_max\(", text)),
            "last_value": len(re.findall(r"last_value\(", text)),
            "asof": text.count("ASOF"), "text": text}


with tempfile.TemporaryDirectory(prefix="macro-gate-") as directory:
    base = Path(directory)
    one, two = base / "one", base / "two"
    make(one, 1)
    make(two, 5000)

    print("## 1. which catalog does the macro read (one holds 1, two holds 5000)")
    conn = connect(one, "one", True)
    attach(conn, two, "two")
    attempt(conn, "view two.epochs, no USE", "SELECT min(\"Drive/Speed\") FROM two.epochs.\"148\"")
    attempt(conn, "macro two, no USE", CALL % "two.")
    conn.execute("USE one")
    attempt(conn, "view two.epochs, USE one", "SELECT min(\"Drive/Speed\") FROM two.epochs.\"148\"")
    attempt(conn, "macro two, USE one", CALL % "two.")
    conn.execute("USE two")
    attempt(conn, "macro two, USE two", CALL % "two.")
    conn.close()

    print("## 2. how each definition is stored")
    catalog = sqlite3.connect(f"file:{(one / 'catalog.sqlite').as_posix()}?mode=ro", uri=True)
    for table in ("ducklake_view", "ducklake_macro_impl"):
        try:
            cursor = catalog.execute("SELECT * FROM " + table)
            names = [d[0] for d in cursor.description]
            for row in cursor.fetchall():
                print(table, json.dumps(dict(zip(names, (str(v)[-260:] for v in row)))))
        except sqlite3.Error as error:
            print(table, "error", error)
    catalog.close()

    print("## 3. rollback, held reader, replacement")
    writer = connect(one, "lake")
    writer.execute("USE lake; BEGIN")
    writer.execute(view().replace('epochs."148"', 'epochs."999"'))
    writer.execute(MACRO.replace('"148"', '"999"'))
    writer.execute("ROLLBACK")
    attempt(writer, "objects left by rollback",
            "SELECT (SELECT count(*) FROM duckdb_views() WHERE view_name='999') + "
            "(SELECT count(*) FROM duckdb_functions() WHERE function_name='999')")
    reader = connect(one, "reader", True)
    reader.execute("USE reader; BEGIN")
    attempt(reader, "held before", CALL % "")
    writer.execute("BEGIN")
    attempt(writer, "replace macro", MACRO.replace("CREATE MACRO", "CREATE OR REPLACE MACRO").replace(
        'FROM epochs."148"', 'FROM epochs."148" WHERE source_time_us > 30'))
    writer.execute("COMMIT")
    attempt(reader, "held after replacement", CALL % "")
    reader.execute("COMMIT")
    attempt(reader, "next transaction", CALL % "")
    reader.close()
    writer.execute("BEGIN")
    attempt(writer, "old signals view", 'CREATE VIEW signals."old" AS SELECT 1 AS x')
    writer.execute("COMMIT; BEGIN")
    attempt(writer, "drop old view", 'DROP VIEW signals."old"')
    attempt(writer, "macro takes its name", MACRO.replace('signals."148"', 'signals."old"'))
    attempt(writer, "commit", "COMMIT")
    writer.execute("DROP MACRO TABLE signals.\"148\"")
    writer.execute(MACRO)
    writer.close()

    print("## 4. names and bad arguments")
    conn = connect(one, "lake", True)
    conn.execute("USE lake")
    for index, name in enumerate(NAMES):
        got = conn.execute(f"SELECT max({q(name)}) FROM signals.\"148\"([{s(name)}]) WHERE session_key='S1'").fetchone()[0]
        print("ok  " if got == 1 + index else "FAIL", "name", name, got)
    attempt(conn, "different case", "SELECT count(*) FROM signals.\"148\"(['mixed case'])")
    attempt(conn, "misspelled", "SELECT * FROM signals.\"148\"(['Drive/Sped'])")
    attempt(conn, "empty list", "SELECT count(*) FROM signals.\"148\"([])")

    print("## 5. pruning and filter pushdown")
    one_column = "SELECT \"Drive/Speed\", \"Drive/Speed_origin_time_us\" FROM signals.\"148\"(['Drive/Speed'])"
    found = plan(conn, one_column)
    print("macro, 1 of 10:", {k: v for k, v in found.items() if k != "text"})
    found = plan(conn, one_column + " WHERE session_key='S2' AND source_key='B'")
    scan = found["text"][found["text"].rfind("TABLE_SCAN") - 800:] if "TABLE_SCAN" in found.get("text", "") else found.get("text", "")[-1600:]
    print("filter near scan:", " ".join(scan.split())[:1800])
    conn.close()

    print("## 6. candidates that avoid the failure")
    writer = connect(one, "lake")
    writer.execute("USE lake")
    filled = ", ".join(f"last_value({q(n)} IGNORE NULLS) {W} AS {q(n)}" for n in NAMES)
    writer.execute(f'CREATE VIEW epochs.filled AS SELECT session_key, source_key, segment_id, source_time_us, {filled} FROM epochs."148"')
    for label, columns in (("filled view, 1 of 10", '"Drive/Speed"'), ("filled view, count", "count(*)")):
        print(label, {k: v for k, v in plan(writer, f"SELECT {columns} FROM epochs.filled").items() if k != "text"})
    attempt(writer, "same-schema view",
            'CREATE VIEW signals."148_epochs" AS SELECT * FROM epochs."148"')
    attempt(writer, "unqualified macro",
            'CREATE MACRO signals.unqualified(wanted) AS TABLE SELECT COLUMNS(wanted) FROM "148_epochs"')
    attempt(writer, "catalog-qualified macro",
            'CREATE MACRO signals.pinned(wanted) AS TABLE SELECT COLUMNS(wanted) FROM lake.epochs."148"')
    body = MACRO[MACRO.index("SELECT"):].replace('epochs."148"', "query_table(rel)")
    attempt(writer, "relation-argument macro", "CREATE MACRO signals.fill(rel, wanted) AS TABLE " + body)
    writer.close()
    for alias in ("lake", "other"):
        conn = connect(one, alias, True)
        for label, sql in (
                ("filled view", f'SELECT min("Drive/Speed") FROM {alias}.epochs.filled'),
                ("unqualified", f"SELECT count(*) FROM {alias}.signals.unqualified(['Drive/Speed'])"),
                ("pinned", f"SELECT count(*) FROM {alias}.signals.pinned(['Drive/Speed'])"),
                ("relation argument", f"SELECT min(\"Drive/Speed\") FROM {alias}.signals.fill('{alias}.epochs.\"148\"', ['Drive/Speed'])")):
            attempt(conn, f"{alias}: {label}", sql)
        conn.close()

    print("## 7. is it DuckLake, or DuckDB itself")
    plain = duckdb.connect()
    plain.execute("SET threads=2; ATTACH ':memory:' AS store; USE store; CREATE TABLE t AS SELECT 1 AS x; "
                  "CREATE MACRO m() AS TABLE SELECT * FROM t; CREATE VIEW v AS SELECT * FROM t; USE memory")
    attempt(plain, "plain DuckDB view", "SELECT * FROM store.v")
    attempt(plain, "plain DuckDB macro", "SELECT * FROM store.m()")
    plain.close()
