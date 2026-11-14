"""Bounded synthetic write-layout experiment; never opens the user's library."""
import argparse
import json
import pathlib
import tempfile
import time

import duckdb


def quote(value):
    return "'" + str(value).replace("'", "''") + "'"


def verify(conn, mode, fields, rows):
    expected = "SELECT sequence,time_us,value,field_id::BIGINT AS field FROM raw" if mode == "narrow" else " UNION ALL ".join(f"SELECT sequence,time_us,f_{i} AS value,{i} AS field FROM raw WHERE f_{i} IS NOT NULL" for i in range(fields))
    count, invalid = conn.execute(f"SELECT count(*),count(*) FILTER (WHERE value IS DISTINCT FROM sequence OR time_us IS DISTINCT FROM sequence*1000 OR sequence % {fields} IS DISTINCT FROM field) FROM ({expected})").fetchone()
    physical_rows, distinct_sequences, invalid_source = conn.execute(f"SELECT count(*), count(DISTINCT sequence),count(*) FILTER (WHERE source_id IS DISTINCT FROM 'source' OR sequence IS NULL OR sequence < 0 OR sequence >= {rows}) FROM raw").fetchone()
    assert count == rows and invalid == 0 and physical_rows == rows and distinct_sequences == rows and invalid_source == 0


def run(mode, fields, rows, old_fields):
    root = pathlib.Path(tempfile.mkdtemp(prefix="hawk-layout-probe-"))
    runtime = pathlib.Path(__file__).resolve().parents[3] / "runtime/windows_amd64"
    conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
    for extension in ("sqlite_scanner", "ducklake"):
        conn.execute(f"LOAD {quote(runtime / (extension + '.duckdb_extension'))}")
    versions = conn.execute("SELECT extension_name,extension_version FROM duckdb_extensions() WHERE loaded").fetchall()
    conn.execute("SET threads=4; SET memory_limit='1GB'; SET preserve_insertion_order=true")
    conn.execute(f"ATTACH {quote('ducklake:sqlite:' + str(root / 'catalog.sqlite'))} AS lake (DATA_PATH {quote(root / 'data')}); USE lake")
    columns = [f"old_{i} DOUBLE" for i in range(old_fields)] + [f"f_{i} DOUBLE" for i in range(fields)]
    if mode == "narrow":
        conn.execute("CREATE TABLE raw (source_id VARCHAR, sequence BIGINT, time_us BIGINT, field_id VARCHAR, value DOUBLE)")
    else:
        conn.execute("CREATE TABLE raw (source_id VARCHAR, sequence BIGINT, time_us BIGINT," + ",".join(columns) + ")")
    projection = ["'source' AS source_id", "i AS sequence", "i * 1000 AS time_us"]
    projection += [f"CASE WHEN i % {fields} = {i} THEN CAST(i AS DOUBLE) END AS f_{i}" for i in range(fields)]
    select = "SELECT " + ",".join(projection) + f" FROM range({rows}) r(i)"
    started = time.perf_counter()
    conn.execute("BEGIN")
    if mode == "narrow":
        conn.execute(f"INSERT INTO raw SELECT 'source',i,i*1000,printf('%032d',i % {fields}),i::DOUBLE FROM range({rows}) r(i)")
    elif mode == "per_field":
        for field in range(fields):
            conn.execute(f"INSERT INTO raw (source_id,sequence,time_us,f_{field}) SELECT 'source',i,i*1000,i::DOUBLE FROM range({rows}) r(i) WHERE i % {fields} = {field}")
    elif mode == "bulk":
        conn.execute("INSERT INTO raw BY NAME " + select)
    elif mode == "parquet":
        staged = root / "source.parquet"
        conn.execute(f"COPY ({select}) TO {quote(staged)} (FORMAT PARQUET, COMPRESSION ZSTD)")
        conn.execute(f"CALL ducklake_add_data_files('lake','raw',{quote(staged)},allow_missing=>true)")
    written = time.perf_counter()
    conn.execute("COMMIT")
    committed = time.perf_counter()
    # Check every observation's exact sparse value and attribution, not just row count.
    verify(conn, mode, fields, rows)
    files = list(root.rglob("*.parquet"))
    result = {"mode": mode, "fields": fields, "old_fields": old_fields, "observations": rows,
              "write_seconds": written-started, "commit_seconds": committed-written,
              "total_seconds": committed-started, "parquet_files": len(files),
              "parquet_bytes": sum(p.stat().st_size for p in files), "exact_check": "pass",
              "engine": duckdb.__version__, "extensions": versions, "artifacts": str(root)}
    conn.close()
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["per_field", "bulk", "parquet", "narrow"])
    parser.add_argument("--fields", type=int, default=128)
    parser.add_argument("--rows", type=int, default=8192)
    parser.add_argument("--old-fields", type=int, default=0)
    args = parser.parse_args()
    print(json.dumps(run(args.mode, args.fields, args.rows, args.old_fields)))
