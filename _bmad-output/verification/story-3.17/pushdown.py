"""Do source filters reach the telemetry scan through the filled view? Read-only, on the copy."""
import json
import sys
from pathlib import Path

import duckdb

repo, root = Path(sys.argv[1]), Path(sys.argv[2])
conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
conn.execute("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET threads=4; SET memory_limit='1GB'")
conn.execute("SET max_temp_directory_size='1GB'")
for name in ("sqlite_scanner", "ducklake"):
    conn.execute(f"LOAD '{(repo / f'runtime/windows_amd64/{name}.duckdb_extension').as_posix()}'")
conn.execute(f"ATTACH 'ducklake:sqlite:{(root / 'catalog.sqlite').as_posix()}' AS lake "
             f"(DATA_PATH '{(root / 'data').as_posix()}', AUTOMATIC_MIGRATION false, READ_ONLY)")
conn.execute("USE lake")


def scans(node):
    if isinstance(node, dict):
        if "SCAN" in str(node.get("type", node.get("name", ""))):
            print("   scan", json.dumps({k: v for k, v in node.items() if k != "children"})[:700])
        for value in node.values():
            scans(value)
    elif isinstance(node, list):
        for value in node:
            scans(value)


for label, where in (("no filter", ""),
                     ("largest log", "WHERE source_id='037941e1f52146f983d2d4144b922987'"),
                     ("smallest log", "WHERE source_id='fc440ea76fa949c18df2b8e182525021'")):
    print("##", label)
    sql = f'SELECT avg("SystemStats/BatteryVoltage") FROM signals."148" {where}'
    scans(json.loads(conn.execute("EXPLAIN (ANALYZE, FORMAT JSON) " + sql).fetchall()[0][1]))
