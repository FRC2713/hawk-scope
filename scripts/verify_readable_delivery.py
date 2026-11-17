"""Verify four emitted SQL examples on a fresh Windows package and current archive."""
import argparse
from contextlib import ExitStack, contextmanager
import json
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

from package_agent_skills import digest
from verify_agent_skills import check_package, fixture, objects
from verify_release_recovery import Checks, write


def require(condition, message):
    if not condition:
        raise ValueError(message)


# Literal clauses from the task contract. A single-source fixture can return the
# same rows even when a predicate or ordering clause has disappeared.
TASK_CLAUSES = {
    'raw': """FROM observations."readable_robot" WHERE session_key='duplicate' AND source_key='old_speed' AND "old_speed" IS NOT NULL ORDER BY source_sequence LIMIT 1000""",
    'session': """FROM signals."readable_robot" WHERE session_key='duplicate' ORDER BY source_key, source_sequence LIMIT 1000""",
    'comparison': """FROM signals."readable_robot" WHERE session_key IN ('duplicate','duplicate_2') GROUP BY robot_key, session_key ORDER BY session_key LIMIT 1000""",
    'rename': """FROM signals."readable_robot" WHERE session_key IN ('duplicate','duplicate_2') ORDER BY session_key, source_key, source_sequence LIMIT 1000""",
}


def check_statement(task, statement):
    normalized = ' '.join(statement.split())
    require(normalized.endswith(' ' + TASK_CLAUSES[task]), f'{task} scope or ordering differs')
    if task == 'comparison':
        require('avg("speed") AS sample_row_aggregate' in normalized, 'Comparison requires sample-row average')
    require(not re.search(r'SELECT\s+\*|\bcatalog\.|_hs_|\brobot_[a-f0-9]{8}|\bf_[a-f0-9]{8}|[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}', statement, re.I),
            f'Opaque or wildcard SQL in {task}')


def check_result(surface, task, result, expected):
    type_key = 'type' if surface.startswith('native-') else 'logical_type'
    columns = [[col['name'], col[type_key]] for col in result['columns']]
    require(columns == expected['columns'], f'{surface} {task} result schema differs from oracle')
    require(result['complete'] and result['rows'] == expected['rows'], f'{surface} {task} rows differ from oracle')


@contextmanager
def hide_originals(paths):
    with ExitStack() as stack:
        for path in paths:
            hidden = path.with_suffix(path.suffix + '.unavailable')
            require(not hidden.exists(), f'Cannot move original to occupied path {hidden}')
            path.rename(hidden)
            stack.callback(hidden.rename, path)
        yield


def examples(names):
    sessions = {s['entity_id']: s['key'] for s in names['sessions'] if s['label'] == 'Duplicate'}
    require(sorted(sessions.values()) == ['duplicate', 'duplicate_2'], 'Unexpected session bindings')
    fields = {f['original_path']: f for f in names['fields'] if f['original_path'] in ('old_speed', 'new_speed')}
    for path, key in [('old_speed', 'duplicate'), ('new_speed', 'duplicate_2')]:
        field = fields[path]
        require(field['preferred'] == path and sessions[field['session_id']] == key, f'Wrong binding for {path}')
    signal, = [s for s in names['analytical'] if s['signal_id']]
    require(set(signal['field_ids']) == {f['entity_id'] for f in fields.values()}, 'Wrong signal mapping')
    sql = {'raw': fields['old_speed']['raw_example'],
           **{task: signal[task + '_example'] for task in ('session', 'comparison', 'rename')}}
    for task, statement in sql.items():
        check_statement(task, statement)
    return sql


def verify(app, skills, output):
    app_manifest = check_package(app)
    check_package(skills)
    require(app_manifest['platform'] == 'windows_amd64' and app_manifest['build_evidence'],
            'Supply a Windows application with build provenance')
    require(all(p != output and p not in output.parents for p in (app, skills)), 'Use a separate evidence directory')
    output.mkdir(parents=True, exist_ok=False)
    identity = dict(application=str(app), skills=str(skills), platform=platform.platform(),
                    python=sys.version, executable=app_manifest['files']['hawk-scope.exe'],
                    build_source=app_manifest['build_evidence']['source_state']['sha256'],
                    application_manifest=digest(app / 'package-manifest.json'),
                    skills_manifest=digest(skills / 'package-manifest.json'))
    write(output / 'candidate.json', identity)
    expected = json.loads((app / 'verification/tests/fixtures/readable-expected.json').read_text())
    journeys = {}
    for journey in ('desktop', 'cli', 'unfamiliar-reviewer', 'codex-conversation',
                    'claude-conversation', 'native-original', 'native-relocated'):
        journeys[journey] = dict(status='pending', tester=None, date=None, transcript=None,
                                 tasks={task: dict(status='pending', sql=None, output=None,
                                                   answers=None, findings=None) for task in expected})
    write(output / 'acceptance.json', dict(candidate=identity, journeys=journeys,
          story_3_7='pending separate owner decision', linux='deferred', macos='deferred'))
    library = output / 'library'
    restored = output / 'restored-library'
    cli = app / 'hawk-scope.exe'
    checks = Checks(cli, library, output)
    checks.env['PYTHONDONTWRITEBYTECODE'] = '1'
    tasks = []

    def external(label, command):
        command = list(map(str, command))
        log = output / (label + '.json')
        record = dict(command=command, status='running')
        write(log, record)
        try:
            proc = subprocess.run(command, cwd=output, env=checks.env, capture_output=True, text=True, timeout=150)
            record.update(exit_code=proc.returncode, stdout=proc.stdout, stderr=proc.stderr)
            require(proc.returncode == 0, f'{label} failed; see {log}')
            return json.loads(proc.stdout)
        finally:
            record['status'] = 'finished' if 'exit_code' in record else 'interrupted'
            write(log, record)

    def compare(surface, task, result):
        check_result(surface, task, result, expected[task])
        tasks.append([surface, task])

    robot = checks.data('robot', 'create', '--name', 'Readable robot', '--season', '2026')['robot_id']
    write(output / 'runtime.json', checks.data('runtime'))
    for name, value in [('old_speed', 10), ('new_speed', 30)]:
        path = output / (name + '.wpilog')
        fixture(path, name, [(1, 10, value), (2, 20, 1)])
        checks.data('import', '--robot', robot, '--new-session', 'Duplicate', path)
    names = checks.data('names', 'discover', '--robot', robot)
    fields = {f['original_path']: f['entity_id'] for f in names['fields']}
    checks.data('robot', 'signal', '--robot', robot, 'create', '--name', 'speed', '--field',
                fields['old_speed'], '--field', fields['new_speed'], '--assert-equivalent')
    sql = examples(checks.data('names', 'discover', '--robot', robot))
    require(set(sql) == set(expected), 'Missing task or oracle')
    sql_dir = output / 'sql'
    sql_dir.mkdir()
    history = {}
    for task, statement in sql.items():
        path = sql_dir / (task + '.sql')
        path.write_text(statement, encoding='utf-8')
        result = checks.data('query', '--file', path, '--max-rows', 100, '--max-bytes', 1048576)
        compare('cli', task, result)
        record = checks.data('history', 'get', '--id', result['run_id'])
        require(record['sql'] == statement and result['snapshot_id'], f'CLI history differs for {task}')
        history[result['run_id']] = record

    for agent, layout in [('codex', '.agents'), ('claude', '.claude')]:
        skill = output / agent / layout / 'skills/hawk-scope'
        shutil.copytree(skills / 'hawk-scope', skill)
        helper = [sys.executable, '-B', skill / 'scripts/run_query.py', '--cli', cli, '--library', library,
                  '--evidence', output / (agent + '-helper-evidence')]
        def call_helper(label, args):
            response = external(agent + '-' + label, [*helper, *args])
            require(response['outcome'] == 'complete' and Path(response['evidence']).is_file(), label)
            return response['response']['data']
        emitted = examples(call_helper('discovery', ['names', 'discover', '--robot', robot]))
        require(emitted == sql, f'{agent} discovery differs from CLI')
        for task, statement in emitted.items():
            result = call_helper(task, ['query', '--sql', statement, '--max-rows', 100, '--max-bytes', 1048576])
            compare(agent + '-helper', task, result)

    def native(stage, destination):
        for task, statement in sql.items():
            result = external('native-' + stage + '-' + task, [
                sys.executable, '-B', skills / 'hawk-scope/scripts/read_native.py', '--library', destination,
                '--runtime', app / 'runtime/windows_amd64', '--file', sql_dir / (task + '.sql')])
            columns = result['discovery']['columns']
            bindings = {(r['relation_name'], r['column_name']) for r in objects(columns)}
            require(columns['complete'] and {('observations."readable_robot"', 'old_speed'),
                    ('signals."readable_robot"', 'speed')} <= bindings, 'Missing native discovery bindings')
            require(result['sql'] == statement, 'Native SQL differs')
            compare('native-' + stage, task, result['result'])
    native('original', library)
    archive = output / 'archive'
    checks.data('backup', '--destination', archive)
    originals = [library, output / 'old_speed.wpilog', output / 'new_speed.wpilog']
    with hide_originals(originals):
        require(all(not path.exists() for path in originals), 'Original inputs remain accessible')
        checks.data('restore', '--backup', archive, library=restored)
        for run_id, record in history.items():
            require(checks.data('history', 'get', '--id', run_id, library=restored) == record,
                    f'Restore changed history {run_id}')
        native('relocated', restored)
        require(all(not path.exists() for path in originals), 'Original paths reappeared during restore')
    require(all(path.exists() for path in originals), 'Originals were not returned')
    check_package(app)
    check_package(skills)
    write(output / 'verification.json', dict(candidate=identity, status='passed', task_checks=tasks,
          cli_operations=len(checks.operations), expected=expected, hidden_during_restore=list(map(str, originals)), native_duckdb_version='2.0.0'))
    print(f'{len(tasks)} task results passed; {len(checks.operations)} CLI operations; evidence in {output}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ('application', 'skills', 'output'):
        parser.add_argument('--' + option, type=Path, required=True)
    args = parser.parse_args()
    verify(args.application.resolve(), args.skills.resolve(), args.output.resolve())
