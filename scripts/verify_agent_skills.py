"""Small real-CLI oracle checks; never substitutes for installed-agent acceptance."""
import argparse
import importlib.util
import json
import os
import shutil
import struct
import subprocess
import sys
from pathlib import Path
from package_agent_skills import digest

ROOT = Path(__file__).resolve().parents[1]
QUESTION = ('For robot Comparison, Session A, show the raw old_speed and its interpreted '
            'value at each observation in source order. Explain any carried value using its '
            'source observation time, and include the executed SQL and source context. '
            'Keep integer values exact.')


def objects(table):
    return [dict(zip((c['name'] for c in table['columns']), row)) for row in table['rows']]


def identifier(value):
    return '"' + value.replace('"', '""') + '"'


def literal(value):
    return "'" + value.replace("'", "''") + "'"


def fixture(path, name, rows):
    def record(entry, timestamp, payload):
        return struct.pack('<BIIQ', 0x7f, entry, len(payload), timestamp) + payload
    data = b'WPILOG' + struct.pack('<HI', 0x100, 0)
    for entry, field in ((1, name), (2, 'y')):
        payload = struct.pack('<BI', 0, entry)
        for text in (field, 'int64', ''):
            encoded = text.encode()
            payload += struct.pack('<I', len(encoded)) + encoded
        data += record(0, 0, payload)
    for entry, timestamp, value in rows:
        data += record(entry, timestamp, struct.pack('<q', value))
    path.write_bytes(data)


def check_package(path):
    path = path.resolve(strict=True)
    manifest = json.loads((path / 'package-manifest.json').read_text(encoding='utf-8'))
    files = manifest.get('files')
    if not isinstance(files, dict) or not files:
        raise ValueError('Package manifest must contain files')
    actual = set()
    for item in path.rglob('*'):
        if item.is_symlink() or (hasattr(item, 'is_junction') and item.is_junction()):
            raise ValueError(f'Package links are not permitted: {item}')
        if item.is_file() and item != path / 'package-manifest.json':
            actual.add(item.relative_to(path).as_posix())
    if actual != set(files):
        raise ValueError('Package file membership mismatch')
    if 'platform' in manifest:
        executable = 'hawk-scope.exe' if manifest['platform'] == 'windows_amd64' else 'hawk-scope'
        required = {executable, *(f"runtime/{manifest['platform']}/{name}" for name in
                    ('manifest.json', 'ducklake.duckdb_extension', 'sqlite_scanner.duckdb_extension'))}
        if manifest['platform'] == 'windows_amd64':
            required.update(('msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'))
    else:
        required = {'hawk-scope/' + name for name in ('SKILL.md', 'query-contract.md',
            'setup.md', 'import-contract.md', 'history-contract.md', 'knowledge-contract.md',
            'report-contract.md', 'scripts/run_query.py',
            'scripts/run_import.py', 'scripts/run_history.py', 'scripts/run_knowledge.py',
            'scripts/write_report.py')}
    if not required <= set(files):
        raise ValueError(f'Package missing essential resources: {sorted(required - set(files))}')
    for name, expected in files.items():
        candidate = (path / name).resolve()
        if ('\\' in name or Path(name).is_absolute() or '..' in Path(name).parts
                or path not in candidate.parents or digest(candidate) != expected):
            raise ValueError(f'Package hash mismatch: {name}')
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--application', required=True, type=Path)
    parser.add_argument('--skills', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    app, skills, output = (p.resolve() for p in (args.application, args.skills, args.output))
    if output == ROOT or ROOT in output.parents:
        raise ValueError('Use a new evidence directory outside the checkout')
    app_manifest, skill_manifest = check_package(app), check_package(skills)
    output.mkdir(parents=True, exist_ok=False)
    os.chdir(output)
    library = output / 'library'
    cli = app / ('hawk-scope.exe' if os.name == 'nt' else 'hawk-scope')
    evidence = output / 'reviewer'
    evidence.mkdir()
    operations = []
    env = os.environ.copy()
    env.pop('HAWK_SCOPE_RUNTIME', None)

    def prepare(arguments):
        command = [str(cli), '--library', str(library), '--timeout-seconds', '30', *arguments]
        record = {'command': command}
        try:
            result = subprocess.run(command, capture_output=True, text=True, timeout=30, env=env)
            record.update(stdout=result.stdout, stderr=result.stderr, exit_code=result.returncode)
            response = json.loads(result.stdout)
            assert result.returncode == 0 and response['api_version'] == 1 and response['ok'], record
            return response['data']
        except subprocess.TimeoutExpired as error:
            record.update(outcome='timeout', diagnostic=str(error))
            raise
        finally:
            operations.append(record)
            (evidence / 'fixture-operations.json').write_text(json.dumps(operations, indent=2), encoding='utf-8')

    spec = importlib.util.spec_from_file_location('runner', skills / 'hawk-scope/scripts/run_query.py')
    runner = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(runner)

    def run(arguments, expected='complete'):
        options = runner.parser().parse_args(['--cli', str(cli), '--library', str(library),
            '--evidence', str(evidence / 'runs'), *arguments])
        record, path = runner.run(options)
        assert record['outcome'] == expected, (path, record)
        return record['response']['data'] if expected in ('complete', 'empty', 'limited') else record

    fixtures = [('comparison-old.wpilog', 'old_speed', [(1,10,9007199254740993),(1,10,42),(2,20,7)]),
                ('comparison-reference.wpilog', 'reference_speed', [(1,10,3),(2,20,4)]),
                ('comparison-new.wpilog', 'new_speed', [(1,110,5),(2,120,6),(2,2,9),(1,3,8)])]
    for filename, name, rows in fixtures:
        fixture(evidence / filename, name, rows)
    robot = prepare(['robot', 'create', '--name', 'Comparison', '--season', '2026'])['robot_id']
    source_a = prepare(['import', '--robot', robot, '--new-session', 'Session A',
                        str(evidence / fixtures[0][0])])['files'][0]['data']['source_id']
    source_b = prepare(['import', '--robot', robot, '--new-session', 'Session B',
                        str(evidence / fixtures[1][0])])['files'][0]['data']['source_id']
    sources = objects(run(['catalog', 'sources', '--robot', robot]))
    recordings = objects(run(['catalog', 'recordings', '--robot', robot]))
    source = next(s for s in sources if s['id'] == source_a)
    recording = next(r for r in recordings if r['id'] == source['recording_id'])
    reference = next(s for s in sources if s['id'] == source_b)
    session_b = next(r for r in recordings if r['id'] == reference['recording_id'])['session_id']
    prepare(['import', '--robot', robot, '--session', session_b, str(evidence / fixtures[2][0])])
    runtime = run(['runtime'])
    run(['catalog', 'robots'])
    for kind in runner.CATALOGS[1:]:
        run(['catalog', kind, '--robot', robot])
    schema = run(['schema', '--robot', robot])
    fields = objects(schema['fields'])
    x = next(f for f in fields if f['source_id'] == source_a and f['name'] == 'old_speed')
    y = next(f for f in fields if f['source_id'] == source_a and f['name'] == 'y')
    tokens = {'ROBOT': robot, 'SESSION_A': recording['session_id'],
              'RECORDING_A': source['recording_id'], 'SOURCE_A': source_a, 'FIELD_A': x['id']}
    oracle = (ROOT / 'tests/fixtures/comparison-expected.json').read_text(encoding='utf-8')
    for key, value in tokens.items():
        oracle = oracle.replace('@' + key + '@', value)
    oracle = json.loads(oracle)
    identity = "'A' AS fixture,_hs_robot_id AS robot,_hs_session_id AS session,_hs_recording_id AS recording,_hs_source_id AS source,_hs_source_sequence AS sequence,_hs_source_time_us AS time"
    where = ' WHERE _hs_robot_id=' + literal(robot) + ' AND _hs_session_id=' + literal(recording['session_id']) + ' AND _hs_source_id=' + literal(source_a)
    raw = 'SELECT ' + identity + ',' + identifier(x['column_name']) + ' AS speed,' + identifier(y['column_name']) + ' AS y FROM ' + x['relation'] + where
    columns = [('column_name', 'speed'), ('origin_field_column', 'origin_field'),
               ('origin_source_column', 'origin_source'), ('origin_sequence_column', 'origin_sequence'),
               ('origin_time_column', 'origin_time'), ('origin_session_time_column', 'origin_session_time')]
    analytical = ('SELECT ' + identity + ',_hs_segment_id AS segment,_hs_session_time_us AS session_time,_hs_offset_us AS offset,_hs_alignment_method AS method,_hs_uncertainty_us AS uncertainty,'
        + ','.join(identifier(x[key]) + ' AS ' + alias for key, alias in columns)
        + ',' + identifier(y['column_name']) + ' AS y,' + identifier(y['origin_sequence_column']) + ' AS y_origin_sequence,'
        + identifier(y['origin_time_column']) + ' AS y_origin_time FROM ' + x['analytical_relation'] + where)
    for name, sql, row_key, column_key in [('raw', raw, 'raw_rows', 'raw_columns'),
                                        ('analytical', analytical, 'before_rows', 'columns')]:
        sql += ' ORDER BY _hs_source_sequence'
        (evidence / (name + '.sql')).write_text(sql, encoding='utf-8')
        result = run(['query', '--sql', sql])
        assert result['rows'] == [r for r in oracle[row_key] if r[0] == 'A'], name
        assert [c['name'] for c in result['columns']] == oracle[column_key], name
    # Execute the shipped guidance example, not a second hand-written equivalent.
    contract = (skills / 'hawk-scope/query-contract.md').read_text(encoding='utf-8')
    example = contract.split('```sql\n', 1)[1].split('```', 1)[0]
    for key, value in {'robot_id': robot, 'session_id': recording['session_id'],
                       'source_id': source_a, 'value_column': x['column_name'],
                       'origin_sequence_column': x['origin_sequence_column']}.items():
        example = example.replace('<' + key + '>', value)
    joined = run(['query', '--sql', example])
    raw_expected = [dict(zip(oracle['raw_columns'], row)) for row in oracle['raw_rows'] if row[0] == 'A']
    interpreted_expected = [dict(zip(oracle['columns'], row)) for row in oracle['before_rows'] if row[0] == 'A']
    assert joined['rows'] == [
        [r['robot'], r['session'], r['recording'], r['source'], r['sequence'], r['time'],
         a['segment'], r['speed'], a['speed'], a['origin_sequence']]
        for r, a in zip(raw_expected, interpreted_expected)]
    for relation, analytical_side in [(x['relation'], False), (x['analytical_relation'], True)]:
        probe = run(['query', '--sql', 'SELECT * FROM ' + relation + where + ' AND 1=0'], 'empty')
        names = {c['name'] for c in probe['columns']}
        assert ('_hs_segment_id' in names) == analytical_side
        assert (x['origin_sequence_column'] in names) == analytical_side
    run(['query', '--sql', raw + ' AND 1=0'], 'empty')
    limited = run(['query', '--sql', raw + ' ORDER BY _hs_source_sequence', '--max-rows', '2'], 'limited')
    assert len(limited['rows']) == 2 and limited['limit_reason']
    run(['query', '--sql', 'SELECT nonexistent_agent_skill_field FROM ' + x['relation']], 'error')
    run(['query', '--sql', 'DELETE FROM ' + x['relation']], 'error')
    probes = {}
    for agent in ('codex', 'claude'):
        executable = shutil.which(agent + '.cmd' if os.name == 'nt' else agent)
        try:
            probe = subprocess.run([executable, '--version'], capture_output=True, text=True, timeout=30) if executable else None
            probes[agent] = {'status': 'version probe only', 'stdout': probe.stdout if probe else None,
                             'stderr': probe.stderr if probe else None, 'exit_code': probe.returncode if probe else None}
        except (OSError, subprocess.TimeoutExpired) as error:
            probes[agent] = {'status': 'unavailable', 'diagnostic': str(error)}
    # These workspaces deliberately contain no oracle, SQL, generated IDs or answers.
    for agent, folder in [('codex', '.agents'), ('claude', '.claude')]:
        workspace = output / (agent + '-workspace')
        shutil.copytree(skills / 'hawk-scope', workspace / folder / 'skills/hawk-scope')
        (workspace / 'question.txt').write_text(f'CLI: {cli}\nLibrary: {library}\n\n{QUESTION}\n', encoding='utf-8')
        template = dict(status='pending', tester=None, date=None, agent=agent, agent_version=None,
            version_probe=probes[agent], skill_manifest_sha256=digest(skills / 'package-manifest.json'),
            cli_manifest_sha256=digest(app / 'package-manifest.json'), library=str(library),
            fixture_sha256={f[0]: digest(evidence / f[0]) for f in fixtures}, prompt=QUESTION,
            installed_skill_loading_evidence=None, discovery_commands=[], query_commands=[], raw_responses=[],
            final_answer=None, reviewer=None, review_date=None, independent_row_context_check=None)
        (evidence / (agent + '-human-acceptance.json')).write_text(json.dumps(template, indent=2), encoding='utf-8')
    (evidence / 'verification.json').write_text(json.dumps(dict(status='passed',
        scope='Automated CLI and literal oracle checks only', runtime=runtime,
        application_manifest=app_manifest, skill_manifest=skill_manifest,
        agent_version_probes=probes, both_agent_human_acceptance='pending',
        cancellation='Run existing deterministic CLI dispatch harness separately; no OS cancellation claim'), indent=2), encoding='utf-8')
    print(output)


if __name__ == '__main__':
    main()
