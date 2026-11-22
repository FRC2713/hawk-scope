"""Deep and operator-dense SQL in pinned DuckDB 2.0, on a 2 MiB thread stack like Rust's test and worker threads.

Usage: limits.py nested LEVELS   bind and run LEVELS nested subqueries
       limits.py dense BYTES     serialize operator-dense SQL of about BYTES
       limits.py writes          writes inside WITH on a read-only native database
"""
import sys
import tempfile
import threading
import time
from pathlib import Path

import duckdb

mode = sys.argv[1]


def work():
    conn = duckdb.connect()
    conn.execute("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; "
                 "SET threads=1; SET memory_limit='256MB'")
    started = time.perf_counter()
    try:
        if mode == "nested":
            levels = int(sys.argv[2])
            sql = "SELECT * FROM " + "(SELECT * FROM " * levels + "range(1)" + ")" * levels
            result = conn.execute(sql).fetchall()
        elif mode == "dense":
            item = "a+a+a+a+a+a+a+a+a+a"
            sql = "SELECT " + ",".join([item] * (int(sys.argv[2]) // (len(item) + 1))) + " FROM t"
            tree = conn.execute("SELECT json_serialize_sql(CAST(? AS VARCHAR))", [sql]).fetchone()[0]
            result = f"sql={len(sql)} tree={len(tree)} ratio={len(tree) // len(sql)}"
        else:
            with tempfile.TemporaryDirectory() as directory:
                path = (Path(directory) / "t.db").as_posix()
                conn.execute(f"ATTACH '{path}' AS s; CREATE TABLE s.t(x INT); DETACH s; ATTACH '{path}' AS s (READ_ONLY)")
                try:
                    conn.execute("WITH a AS (INSERT INTO s.t VALUES (1) RETURNING *) SELECT * FROM a").fetchall()
                    print("read-only native: write in WITH succeeded", flush=True)
                except duckdb.Error as error:
                    print("read-only native:", str(error)[:170], flush=True)
                conn.execute("CREATE TABLE memory.main.t(x INT)")
                try:
                    conn.execute("WITH a AS (INSERT INTO memory.main.t VALUES (1) RETURNING *) SELECT * FROM a").fetchall()
                    print("writable catalog on the same connection: write in WITH succeeded", flush=True)
                except duckdb.Error as error:
                    print("writable catalog:", str(error)[:170], flush=True)
                conn.execute("DETACH s")
            result = "done"
    except duckdb.Error as error:
        result = "error: " + str(error)[:170].replace("\n", " | ")
    print(f"{mode} {sys.argv[2:]}: {result} in {time.perf_counter() - started:.2f}s", flush=True)
    conn.close()


threading.stack_size(2 * 1024 * 1024)
worker = threading.Thread(target=work)
worker.start()
worker.join()
