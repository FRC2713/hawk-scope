"""Recheck saved experiment outputs with null-safe exact assertions, without retiming."""
import json
import pathlib
import duckdb
from ingestion_probe import quote, verify

root = pathlib.Path(__file__).resolve().parent
runtime = root.parents[2] / "runtime/windows_amd64"
with (root / "verification-results.jsonl").open("w", encoding="utf-8") as output:
    for source in ("probe-results.jsonl", "narrow-results.jsonl"):
        for line in (root / source).read_text(encoding="utf-8-sig").splitlines():
            case = json.loads(line)
            catalog = pathlib.Path(case["artifacts"]) / "catalog.sqlite"
            conn = duckdb.connect(config={"allow_unsigned_extensions": "true"})
            for extension in ("sqlite_scanner", "ducklake"):
                conn.execute(f"LOAD {quote(runtime / (extension + '.duckdb_extension'))}")
            conn.execute(f"ATTACH {quote('ducklake:sqlite:' + str(catalog))} AS lake (READ_ONLY); USE lake")
            verify(conn, case["mode"], case["fields"], case["observations"])
            conn.close()
            result = json.dumps({"artifacts": case["artifacts"], "null_safe_exact_check": "pass"})
            output.write(result + "\n")
            output.flush()
            print(result, flush=True)
