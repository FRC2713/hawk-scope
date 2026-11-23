# Windows readable SQL acceptance

Use the paired app and skill packages. Use Windows x64, Python 3.11+ with the pinned native DuckDB 2.0.0 module, and the app-local runtime listed in the skill's direct-client.md. From outside the checkout, set these variables to absolute paths. Choose a new evidence directory.

```powershell
$app = 'C:/delivery/app'
$skills = 'C:/delivery/skills'
$trial = 'C:/delivery/readable-trial'
python -B "$app/verification/scripts/verify_readable_delivery.py" --application $app --skills $skills --output $trial
```

The verifier leaves a small current-format library, a relocated restore, the four editable SQL files under `sql`, actual command outputs, and both installed skill layouts. A successful run writes `verification.json`. Keep failed attempts and repeat in a new directory. Record the manifest hashes from `candidate.json` on each acceptance record.

## Four tasks

| Task | Ask the tester to do this | Expected result |
|---|---|---|
| Raw | Inspect the raw old_speed samples for Readable robot in the Duplicate session containing old_speed.wpilog. | One sample at 10 µs with value 10. |
| Session | Inspect filled speed in that session in time order. | At 10 and 20 µs the values are 10 and 10. The second row carries the observation at 10 µs. |
| Comparison | Compare the per-epoch average speed for both Duplicate sessions. | Duplicate = 10.0, Duplicate_2 = 30.0. |
| Rename | Follow speed from old_speed to new_speed across both sessions. | Two rows in each session. The old field gives 10, then 10 carried. The new field gives 30, then 30 carried. |

The full ordered row oracle is `verification/tests/fixtures/readable-expected.json` in the app. Integers are encoded as decimal strings in JSON. This table and the oracle are for the operator. Give the agents the task questions and package and library paths. For the unfamiliar reviewer use only the neutral prompt below.

### Desktop and CLI

Launch `& "$app/hawk-scope.exe" --library "$trial/library"`. In Catalog select Readable robot, the source old_speed.wpilog and its old_speed field. Inspect both Duplicate session entries. For each task use **Raw samples**, **Analytical samples** for speed, **Compare sessions**, and **Query field renames**, respectively. Save the rendered and copied SQL. Confirm selection alone leaves the editor and previous result intact. Make a harmless edit, such as a line break before FROM, and explicitly run it. Save the output and compare ordered column names, logical types and all rows to the oracle. If replacement prompts about an existing edit, keep it once and verify it survives.

In the CLI, run `names discover` for the robot (resolve its ID with `catalog robots`), find both duplicate session keys and copy the field's raw_example and mapped signal's session_example, comparison_example and rename_example. Save, edit and run each statement with the packaged executable. For example:

```powershell
& "$app/hawk-scope.exe" --library "$trial/library" query --file "$trial/sql/raw.sql" --max-rows 100 --max-bytes 1048576
```

For each task on each surface record tester/date, package pair, task, rendered/copied/edited SQL paths, actual output, expected output and pass/fail. Check exact predicates, explicit named columns and robot relation; reject UUIDs, generated robot/field IDs, internal columns, catalog joins or SELECT *. Check complete output, order, names and raw versus analytical meaning. Save any failure and record its rerun separately.

### Independent readability

Give the reviewer only the copied statements and published discovery, with this prompt:

> For each statement, describe what it asks in your own words. Identify the robot, session or sessions and field or signal. Explain what each returned row or summary represents and how you can tell from the SQL and discovery.

Keep the task descriptions, guide, file names that identify tasks, outputs, prior answers and oracle with the operator until answers have been recorded. Record their verbatim answers, reviewer/date and candidate identity. Compare with the four tasks and the literal rows. Record corrections and repeat affected steps.

### Fresh conversations

Close the desktop. Open Codex from the trial's codex directory and Claude Code from its claude directory. Confirm each fresh conversation loaded its project skill and resolved its installed helpers. Give the actual absolute packaged CLI and library paths and request bounded discovery, all four tasks, executed SQL, results and context. Begin with the label Duplicate alone; wait for the agent to show candidates, then specify the session containing old_speed.wpilog. Request that it inspect its own raw run in history and explicitly rerun it once. Check identical stored SQL and a new linked run against current inputs. Preserve prompts, clarification, tool calls, versions, transcripts, typed outputs, limits, run IDs and reviewer verdict per task and agent. Helper logs establish deterministic execution only.

### Fresh native attachment

Close all Hawk Scope processes. Follow the packaged skill's direct-client.md. For each library and task start a new interpreter:

```powershell
foreach ($lib in 'library','restored-library') {
  foreach ($task in 'raw','session','comparison','rename') {
    python -B "$skills/hawk-scope/scripts/read_native.py" --library "$trial/$lib" --runtime "$app/runtime/windows_amd64" --file "$trial/sql/$task.sql" > "$trial/person-native-$lib-$task.json"
    if ($LASTEXITCODE) { throw "Native read failed for $lib/$task" }
  }
}
```

Inspect the discovered observations and signals relations, their columns, sessions and mapped fields. Compare complete results on both paths with the literal oracle. Record tester/date, SQL, path, output, runtime version and hashes, and separate verdicts. The verifier records the exact backup and relocated restore commands in operations.json. This journey uses a current-format archive.

Fill in `acceptance.json` in the trial directory as each journey is performed. Keep separate dispositions for the desktop, CLI, independent reviewer, each fresh agent and the person's native attachments. Record a missing journey as pending with its reason. The 3.7 native comparison gate requires its owner's separate decision. Linux/macOS release verification and full regression are deferred.

### Session query cost as the library grows

Robot 148's Q72 log contained 935,869 observations. With ten sessions in the library, the desktop took 97.02 seconds to return 20 aligned voltage readings. The query plan estimated 11,600,277 rows at the telemetry scan and applied the session filter downstream. This case applies to both the current DuckLake layout and a proposed native DuckDB database.

```sql
SELECT session_time_us, systemstats_5vrail_voltage
FROM signals.robot_148
WHERE session_key = 'qualification_72'
  AND systemstats_5vrail_voltage IS NOT NULL
LIMIT 20;
```

To check a storage or view change, run the preview on Q72 alone, then rerun it after importing unrelated sessions for the same robot. Record end-to-end time and the actual rows scanned at the telemetry operator from DuckDB's query profile in both runs. Check that the session restriction reaches the telemetry scan or prunes its input files, and that adding other sessions leaves the scan work approximately constant. A 20-row result alone cannot establish this.

Use this full-session aggregate to check that optimizing the preview preserves the aligned timeline. On the recorded library it returned 935,869 timeline rows, 935,693 paired rows and a correlation of approximately -0.855768. Two release CLI runs took 72.54 and 68.16 seconds. These timings document the original behavior, before story 3.17 replaced the filled views with `epochs` and `signals`. On a copy of the ten-match library, the replacement's three-signal summary over all ten matches took 1.04 s and 192 MiB in DuckDB (`_bmad-output/verification/story-3.17/results-2.md` in git history). Published names now keep their recorded spelling, such as `"SystemStats/BatteryVoltage"`.

```sql
SELECT count(*) AS timeline_rows,
       count(systemstats_batteryvoltage + powerdistribution_totalcurrent) AS paired_rows,
       corr(systemstats_batteryvoltage, powerdistribution_totalcurrent) AS correlation
FROM signals.robot_148
WHERE session_key = 'qualification_72';
```

In a storage comparison on November 19, 2026, the same DuckDB client ran both statements against the live read-only DuckLake library and a temporary 289 MiB native DuckDB copy of its catalog and telemetry tables. The copy used the same analytical and signals view definitions. Each query ran once per layout on a fresh connection with four threads and a 2 GB memory limit. Timings include fetching all results and exclude connection setup.

| Q72 query | Native DuckDB | DuckLake |
|---|---:|---:|
| 20 aligned voltage readings | 104.40 s | 85.04 s |
| Full-session correlation | 91.74 s | 125.18 s |

Both aggregates matched the counts and correlation above. The preview has no ordering clause, so either layout can return a different set of 20 readings. The slow preview reproduced on native storage. The native runs came first, filesystem caches were uncontrolled, and the trial did not cover a 10 GiB library.
