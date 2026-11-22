"""Fresh external reader: extensions and ATTACH only, no USE, no Hawk Scope code.

Usage: external_view.py RUNTIME ROOT ALIAS  (SQL on stdin, with {alias} for the attachment name)
"""
import sys
from pathlib import Path

import duckdb

runtime, root, alias = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
conn.execute("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; "
             "SET threads=2; SET memory_limit='256MB'")
for name in ("sqlite_scanner", "ducklake"):
    conn.execute(f"LOAD '{(runtime / (name + '.duckdb_extension')).as_posix()}'")
conn.execute(f"ATTACH 'ducklake:sqlite:{(root / 'catalog.sqlite').as_posix()}' AS {alias} "
             f"(DATA_PATH '{(root / 'data').as_posix()}', AUTOMATIC_MIGRATION false, READ_ONLY)")
print(conn.execute(sys.stdin.read().replace("{alias}", alias)).fetchone()[0])
