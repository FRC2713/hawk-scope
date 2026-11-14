"""Compare release CLI lifecycle timings on disposable, populated libraries.

The manifest contains robots (id/name/season/team) and sources
(id/robot_id/input_path/sha256/byte_length/observations). Inputs are hashed before
timing: these are warm-filesystem, fresh-process samples, not cold-disk results.
Native GUI startup/cancellation measurements are separate from these CLI costs.
"""

import argparse
import hashlib
import json
from pathlib import Path
import platform
import queue
import statistics
import subprocess
import threading
import time


METRICS = ("import_seconds", "duplicate_seconds", "first_query_seconds")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--native-executable", type=Path)
    parser.add_argument("--fragmented-library", type=Path)
    args = parser.parse_args()
    executable = args.executable.resolve(strict=True)
    manifest = json.loads(args.manifest.read_text())
    robots, sources = manifest["robots"], manifest["sources"]
    assert robots and sources, "Corpus must contain robots and sources"
    expected = {source["id"]: source for source in sources}
    assert len(expected) == len(sources), "Duplicate source identity"
    if args.baseline:
        manifest_paths = [args.baseline.parent / name for name in ("manifest.json", "corpus-manifest.json")]
        baseline_manifest = next((path for path in manifest_paths if path.is_file()), None)
        if baseline_manifest is None:
            raise ValueError("Baseline requires its frozen manifest beside the results")
        prior_sources = json.loads(baseline_manifest.read_text())["sources"]
        identity = lambda rows: sorted((row["id"], row["robot_id"], row["sha256"],
                                       row["byte_length"], row["observations"]) for row in rows)
        assert identity(prior_sources) == identity(sources), "Baseline corpus differs"
    for source in sources:
        path = Path(source["input_path"])
        assert path.stat().st_size == source["byte_length"], path
        with path.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == source["sha256"], path
    # Exclusive creation prevents accidentally measuring duplicates as new imports.
    args.output.mkdir(parents=True, exist_ok=False)
    args.output.joinpath("manifest.json").write_text(json.dumps(manifest, indent=2))
    with executable.open("rb") as stream:
        binary_hash = hashlib.file_digest(stream, "sha256").hexdigest()
    args.output.joinpath("environment.json").write_text(json.dumps({
        "executable": str(executable), "sha256": binary_hash,
        "machine": platform.platform(), "processor": platform.processor(),
        "cache": "Hash-verified inputs before timing; warm filesystem, fresh CLI process per operation",
    }, indent=2))

    def run(library, *command):
        started = time.perf_counter()
        process = subprocess.run(
            [str(executable), "--library", str(library), "--json",
             "--timeout-seconds", "1800", *command],
            capture_output=True, text=True, timeout=1830,
        )
        elapsed = time.perf_counter() - started
        if process.returncode:
            raise RuntimeError(process.stdout + "\n" + process.stderr)
        result = json.loads(process.stdout)
        if not result["ok"]:
            raise RuntimeError(result)
        return result["data"], elapsed

    results = []
    for sample in range(1, 6):
        library = args.output.resolve() / f"library-{sample}"
        mapping = {}
        for robot in robots:
            command = ["robot", "create", "--name", robot["name"],
                       "--season", str(robot["season"])]
            if robot["team"] is not None:
                command += ["--team", str(robot["team"])]
            result, _ = run(library, *command)
            mapping[robot["id"]] = result["robot_id"]
        record = {"sample": sample, "library": str(library), "robot_map": mapping}
        for phase, status in (("imports", "imported"), ("duplicates", "duplicate_skipped")):
            record[phase] = []
            for source in sources:
                result, elapsed = run(
                    library, "import", "--robot", mapping[source["robot_id"]],
                    "--allow-additional-robot", source["input_path"],
                )
                assert result["status"] == status, result
                assert result["observations"] == source["observations"], result
                record[phase].append({"source": source["id"], "seconds": elapsed, "result": result})
            metric = "import_seconds" if phase == "imports" else "duplicate_seconds"
            record[metric] = sum(item["seconds"] for item in record[phase])
        first_robot = robots[0]["id"]
        result, elapsed = run(library, "query", "--sql",
                              "SELECT count(*) FROM memory.raw.robot_" + mapping[first_robot])
        count = sum(s["observations"] for s in sources if s["robot_id"] == first_robot)
        assert result["complete"] and result["rows"] == [[str(count)]], result
        record["first_query_seconds"] = elapsed
        record["first_query_result"] = result
        results.append(record)
        args.output.joinpath("results.json").write_text(json.dumps(results, indent=2))
        print(json.dumps({"sample": sample, **{key: record[key] for key in METRICS}}), flush=True)

    native = []
    if args.native_executable:
        driver = args.native_executable.resolve(strict=True)

        def native_run(command):
            lines = queue.Queue()
            started = time.perf_counter()
            process = subprocess.Popen(
                [str(driver), *map(str, command)], stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT, text=True, bufsize=1,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )

            def read_output():
                for line in process.stdout:
                    lines.put((time.perf_counter() - started, line))
                lines.put((None, None))

            reader = threading.Thread(target=read_output, daemon=True)
            reader.start()
            events, transcript, first = [], [], None
            try:
                while True:
                    elapsed, line = lines.get(timeout=45)
                    if line is None:
                        break
                    transcript.append(line)
                    try:
                        event = json.loads(line)
                    except json.JSONDecodeError:
                        continue
                    events.append(event)
                    if event.get("phase") == "first_catalog":
                        first = elapsed
                code = process.wait(timeout=5)
                reader.join(timeout=1)
            except Exception:
                process.kill()
                process.wait()
                raise
            record = {"command": list(map(str, command)), "launch_to_first_catalog_seconds": first,
                      "events": events, "exit_code": code, "output": "".join(transcript)}
            native.append(record)
            args.output.joinpath("native.json").write_text(json.dumps(native, indent=2))
            if code:
                raise RuntimeError(record)
            if first is not None and first > 2.0:
                raise RuntimeError(f"Fresh process launch to catalog exceeded 2s: {first}")
            print(json.dumps(record), flush=True)

        for library in (Path(results[0]["library"]), args.fragmented_library):
            if library is None:
                continue
            for sample in range(1, 6):
                native_run([library])
        input_path = max(sources, key=lambda source: source["observations"])["input_path"]
        for phase in ("decode", "write"):
            for sample in range(1, 6):
                native_run([args.output.resolve() / f"cancel-{phase}-{sample}",
                            f"--cancel-{phase}", input_path])

    summary = {key: statistics.median(row[key] for row in results) for key in METRICS}
    regressions = []
    if args.baseline:
        baseline = json.loads(args.baseline.read_text())
        assert len(baseline) == 5, "Baseline must contain five samples"
        for row in baseline:
            assert len(row["imports"]) == len(sources)
            for item in row["imports"]:
                assert item["source"] in expected, "Baseline corpus differs"
                assert item["result"]["status"] == "imported"
                assert item["result"]["observations"] == expected[item["source"]]["observations"]
        for key in METRICS:
            prior = statistics.median(row[key] for row in baseline)
            if summary[key] > prior * 1.10:
                regressions.append({"metric": key, "baseline": prior, "candidate": summary[key]})
    args.output.joinpath("summary.json").write_text(json.dumps({
        "median_seconds": summary, "regressions": regressions,
    }, indent=2))
    print(json.dumps({"median_seconds": summary, "regressions": regressions}), flush=True)
    if regressions:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
