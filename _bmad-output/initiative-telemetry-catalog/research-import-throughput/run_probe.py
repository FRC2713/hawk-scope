"""Run small cases sequentially with independent process and time limits."""
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent
with (root / "probe-results.jsonl").open("w", encoding="utf-8") as output:
    for old in (0, 1024):
        for repeat, modes in enumerate((('per_field', 'bulk', 'parquet'), ('parquet', 'bulk', 'per_field'))):
            for mode in modes:
                command = [sys.executable, str(root / "ingestion_probe.py"), mode, "--old-fields", str(old)]
                try:
                    result = subprocess.run(command, capture_output=True, text=True, timeout=60)
                    data = json.loads(result.stdout) if result.returncode == 0 else {"mode": mode, "old_fields": old, "error": result.stderr, "exit_code": result.returncode}
                except subprocess.TimeoutExpired:
                    data = {"mode": mode, "old_fields": old, "error": "60-second process limit"}
                data["repeat"] = repeat
                line = json.dumps(data)
                output.write(line + "\n")
                output.flush()
                print(line, flush=True)
