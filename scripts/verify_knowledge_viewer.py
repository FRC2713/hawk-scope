"""Create a small native-viewer fixture through the real CLI, or refine its selected note.

Preparation writes oracle.json, commands.json and refine-request.json. No desktop
assertions are claimed here: record those separately during native inspection.
"""
import argparse
import copy
import json
from pathlib import Path
import subprocess
import uuid
from verify_agent_skills import fixture, objects


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--refine", action="store_true")
    args = parser.parse_args()
    out = args.output.resolve()
    binary = args.binary.resolve()
    if not args.refine:
        out.mkdir(parents=True, exist_ok=False)
    library = out / "library"
    commands = []

    def run(*arguments):
        command = [str(binary), "--library", str(library), *map(str, arguments)]
        completed = subprocess.run(command, capture_output=True, text=True, timeout=120)
        response = json.loads(completed.stdout)
        commands.append(dict(command=command, exit_code=completed.returncode,
                             response=response, stderr=completed.stderr))
        write(out / ("refine-commands.json" if args.refine else "commands.json"), commands)
        assert completed.returncode == 0 and response["ok"], response
        return response["data"]

    if args.refine:
        changed = run("knowledge", "update", "--request", out / "refine-request.json")
        write(out / "refined.json", changed)
        print("Refined to revision", changed["revision"])
        return

    robots = {name: run("robot", "create", "--name", name, "--season", season)["robot_id"]
              for name, season in [("Knowledge A", 2026), ("Knowledge B", 2026), ("Knowledge Other", 2025)]}
    original = out / "tiny.wpilog"
    fixture(original, "wheel_speed", [(1, 10, 9007199254740993), (2, 10, 9)])
    run("import", "--robot", robots["Knowledge A"], "--new-session", "Knowledge practice", original)
    fields = objects(run("catalog", "fields", "--robot", robots["Knowledge A"]))
    field = next(f for f in fields if f["name"] == "wheel_speed")
    sources = objects(run("catalog", "sources", "--robot", robots["Knowledge A"]))
    sessions = objects(run("catalog", "sessions", "--robot", robots["Knowledge A"]))
    sql = f'SELECT "{field["column_name"]}" AS exact_value, NULL::BIGINT AS missing_value FROM {field["relation"]} WHERE "{field["column_name"]}" IS NOT NULL' 
    result = run("query", "--sql", sql)
    assert result["rows"] == [["9007199254740993", None]]
    source = dict(kind="telemetry", excerpt="Exact large integer and SQL NULL from a historical result.",
                  attribution="Native viewer CLI fixture", captured_at="2026-11-15T12:00:00Z",
                  limits="One retained row; no robot telemetry inference", reference=str(out / "unavailable-report.html"),
                  telemetry=dict(sql=sql, run_id=result["run_id"], snapshot_id=result["snapshot_id"],
                                 robot_ids=[robots["Knowledge A"]], session_ids=[sessions[0]["id"]], source_ids=[sources[0]["id"]], columns=result["columns"], rows=result["rows"],
                                 is_excerpt=True, complete=result["complete"], outcome="success", limits="One-row retained excerpt"))
    base = dict(title="", claim="", limits="Fixture only. Calibration is unknown.", scope={},
                applicability_basis="Fixture user assigned the convention explicitly.", status="inferred",
                confirmation=None, evidence=[source])
    scopes = [("robot_a", dict(kind="robot", robot_id=robots["Knowledge A"])),
              ("robot_b", dict(kind="robot", robot_id=robots["Knowledge B"])),
              ("robot_other", dict(kind="robot", robot_id=robots["Knowledge Other"])),
              ("season_2026", dict(kind="season", season=2026)),
              ("season_2025", dict(kind="season", season=2025)),
              ("season_2042", dict(kind="season", season=2042)), ("global", dict(kind="global")),
              ("contradiction", dict(kind="robot", robot_id=robots["Knowledge A"]))]
    notes = {}
    for label, scope in scopes:
        note = copy.deepcopy(base)
        note.update(title="Fixture " + label, claim=label + ": wheel speed is source-local.", scope=scope)
        if label == "robot_a":
            note["claim"] += " Retained long claim for scrolling and text selection." * 150 + " END OF CLAIM"
        if label == "contradiction":
            note["claim"] = "Contradictory retained statement: wheel speed is global. Unresolved."
        if label == "global":
            note["status"] = "confirmed"
            note["confirmation"] = dict(statement="I confirm this fixture convention.", attribution="Fixture user",
                                         confirmed_at="2026-11-15T12:00:00Z", claim=note["claim"], scope=scope)
        request = dict(operation_id=str(uuid.uuid4()), note=note)
        path = out / (label + "-request.json")
        write(path, request)
        notes[label] = run("knowledge", "create", "--request", path)
    expected = {"robot_a": ["robot_a", "season_2026", "global", "contradiction"],
                "robot_b": ["robot_b", "season_2026", "global"],
                "robot_other": ["robot_other", "season_2025", "global"],
                "season_2026": ["season_2026", "global"], "season_2042": ["season_2042", "global"]}
    for label, members in expected.items():
        options = ["--robot", robots[{"robot_a": "Knowledge A", "robot_b": "Knowledge B", "robot_other": "Knowledge Other"}[label]]] if label.startswith("robot_") else ["--season", label[-4:]]
        found = run("knowledge", "search", *options, "--limit", 100)
        assert {row["id"] for row in found["records"]} == {notes[key]["id"] for key in members}
    changed = copy.deepcopy(notes["robot_a"])
    note = {key: value for key, value in changed.items() if key not in ("id", "revision", "created_at", "updated_at")}
    note["claim"] = "REFINED: wheel speed is measured at the wheel; high-speed calibration remains unknown."
    note["limits"] = "Revision two limits, kept with revision two claim."
    write(out / "refine-request.json", dict(operation_id=str(uuid.uuid4()), id=changed["id"], expected_revision=changed["revision"], note=note))
    write(out / "oracle.json", dict(robots=robots, notes=notes, expected_membership=expected,
                                   exact_rows=[["9007199254740993", None]], library=str(library), binary=str(binary)))
    print(f'Launch: "{binary}" --library "{library}"')


if __name__ == "__main__":
    main()
