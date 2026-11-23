"""Real CLI A/C report oracle checks. Installed agents and browser remain separate."""
import argparse
import datetime
from decimal import Decimal, InvalidOperation
from html.parser import HTMLParser
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
from package_agent_skills import digest
from verify_agent_skills import check_package, fixture, identifier, literal, objects

ROOT = Path(__file__).resolve().parents[1]
QUESTION = ('Create an offline HTML report for robot Comparison, Session A. Compare raw '
            'old_speed and its interpreted value at each observation in source order, include '
            'a chart and explain any carried value using its origin time. Include executed '
            'SQL and source context. Keep exact values inspectable.')


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    value = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(value)
    return value


class ReportParser(HTMLParser):
    """Independent HTML evidence/point extraction, also reusable for agent reports."""
    def __init__(self, path):
        super().__init__(convert_charrefs=True)
        self.active = False
        self.evidence = ''
        self.points = []
        self.text = []
        self.resources = []
        self.in_cell = False
        self.cell = ''
        self.cells = []
        self.feed(Path(path).read_text(encoding='utf-8'))

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        if tag == 'pre' and attrs.get('id') == 'report-evidence':
            self.active = True
        if tag == 'circle':
            self.points.append(attrs)
        if tag == 'td':
            self.in_cell, self.cell = True, ''
        if tag in ('script', 'iframe', 'img', 'link') or any(k in attrs for k in ('src', 'href', 'onload')):
            self.resources.append((tag, attrs))

    def handle_endtag(self, tag):
        if tag == 'pre':
            self.active = False
        if tag == 'td':
            self.cells.append(self.cell)
            self.in_cell = False

    def handle_data(self, value):
        self.text.append(value)
        if self.active:
            self.evidence += value
        if self.in_cell:
            self.cell += value


def inspect_report(path, expected=None):
    path = Path(path)
    parsed = ReportParser(path)
    document = json.loads(parsed.evidence)
    if expected is not None:
        assert document == expected, 'Embedded evidence changed'
    assert not parsed.resources, parsed.resources
    expected_cells = [json.dumps(value, ensure_ascii=True, allow_nan=False, separators=(',', ':'))
                      for dataset in document['datasets'] for row in dataset['evidence']['response']['data']['rows'] for value in row]
    assert parsed.cells == expected_cells, 'Displayed result table differs from exact captured values'
    actual = [(int(p['data-dataset']), int(p['data-row']), int(p['data-x-column']), int(p['data-y-column'])) for p in parsed.points]
    expected_points = []
    for di, dataset in enumerate(document['datasets']):
        data = dataset['evidence']['response']['data']
        for chart in dataset.get('charts', []):
            for series in chart['series']:
                for ri, row in enumerate(data['rows']):
                    indices = (chart['x'], series['column'])
                    values = [row[i] for i in indices]
                    kinds = [data['columns'][i]['logical_type'] for i in indices]
                    try:
                        plottable = all(v is not None and not isinstance(v, (bool, list)) and not k.endswith('[]')
                            and any(t in k for t in ('INT', 'DECIMAL', 'FLOAT', 'DOUBLE')) and Decimal(str(v)).is_finite()
                            for v,k in zip(values,kinds))
                    except InvalidOperation:
                        plottable = False
                    if plottable:
                        expected_points.append((di, ri, *indices))
    assert actual == expected_points, (actual, expected_points)
    return dict(path=str(Path(path).resolve()), sha256=digest(path), datasets=len(document['datasets']),
                chart_points=len(actual), exact_embedding='passed', point_associations='passed',
                displayed_exact_cells='passed',
                static_resource_check='passed; actual browser inspection still required')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--application', type=Path, required=True)
    parser.add_argument('--skills', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    app, skills, output = (p.resolve() for p in (args.application, args.skills, args.output))
    if output == ROOT or ROOT in output.parents:
        raise ValueError('Use a new external output directory')
    app_manifest, skill_manifest = check_package(app), check_package(skills)
    output.mkdir(parents=True, exist_ok=False)
    library, evidence = output / 'library', output / 'reviewer'
    evidence.mkdir()
    cli = app / ('hawk-scope.exe' if os.name == 'nt' else 'hawk-scope')
    runner = module('report_query', skills / 'hawk-scope/scripts/run_query.py')
    writer = module('report_writer', skills / 'hawk-scope/scripts/write_report.py')
    operations = []
    env = os.environ.copy()
    env.pop('HAWK_SCOPE_RUNTIME', None)

    def prepare(arguments):
        command = [str(cli), '--library', str(library), '--timeout-seconds', '30', *arguments]
        record = dict(command=command)
        try:
            result = subprocess.run(command, capture_output=True, text=True, encoding='utf-8', timeout=30, env=env, cwd=output)
            record.update(stdout=result.stdout, stderr=result.stderr, exit_code=result.returncode)
            response = json.loads(result.stdout)
            assert result.returncode == 0 and response['ok'], record
            return response['data']
        except subprocess.TimeoutExpired as error:
            record.update(outcome='timeout', diagnostic=str(error))
            raise
        finally:
            operations.append(record)
            (evidence / 'fixture-operations.json').write_text(json.dumps(operations, indent=2), encoding='utf-8')

    def run(arguments):
        options = runner.parser().parse_args(['--cli', str(cli), '--library', str(library), '--evidence', str(evidence / 'runs'), *arguments])
        record, path = runner.run(options)
        assert record['outcome'] == 'complete', (path, record)
        return record

    fixtures = [('A', 'comparison-old.wpilog', 'old_speed', [(1,10,9007199254740993),(1,10,42),(2,20,7)]),
                ('B', 'comparison-reference.wpilog', 'reference_speed', [(1,10,3),(2,20,4)]),
                ('C', 'comparison-new.wpilog', 'new_speed', [(1,110,5),(2,120,6),(2,2,9),(1,3,8)])]
    for _, filename, field, rows in fixtures:
        fixture(evidence / filename, field, rows)
    robot = prepare(['robot', 'create', '--name', 'Comparison', '--season', '2026'])['robot_id']
    imported = {}
    for label, filename, field, rows in fixtures[:2]:
        imported[label] = prepare(['import', '--robot', robot, '--new-session', 'Session ' + label, str(evidence / filename)])['files'][0]['data']['source_id']
    sources = objects(run(['catalog', 'sources', '--robot', robot])['response']['data'])
    recordings = objects(run(['catalog', 'recordings', '--robot', robot])['response']['data'])
    ref = next(s for s in sources if s['id'] == imported['B'])
    session_b = next(r for r in recordings if r['id'] == ref['recording_id'])['session_id']
    imported['C'] = prepare(['import', '--robot', robot, '--session', session_b, str(evidence / fixtures[2][1])])['files'][0]['data']['source_id']
    run(['runtime'])
    run(['catalog', 'robots'])
    discovered = {kind: objects(run(['catalog', kind, '--robot', robot])['response']['data']) for kind in runner.CATALOGS[1:]}
    fields = objects(run(['schema', '--robot', robot])['response']['data']['fields'])
    oracle_text = (ROOT / 'tests/fixtures/comparison-expected.json').read_text(encoding='utf-8')
    discovery = run(['names', 'discover', '--robot', robot])['response']['data']
    key = lambda kind, entity: next(b['key'] for b in discovery[kind] if b['entity_id'] == entity)
    tokens = {'ROBOT': robot, 'ROBOT_KEY': key('robots', robot)}
    selected = {}
    for label in ('A', 'C'):
        source = next(s for s in discovered['sources'] if s['id'] == imported[label])
        recording = next(r for r in discovered['recordings'] if r['id'] == source['recording_id'])
        session = next(s for s in discovered['sessions'] if s['id'] == recording['session_id'])
        speed = next(f for f in fields if f['source_id'] == source['id'] and f['name'] in ('old_speed', 'new_speed'))
        y = next(f for f in fields if f['source_id'] == source['id'] and f['name'] == 'y')
        selected[label] = source, recording, session, speed, y
        tokens.update({f'SESSION_{label}': session['id'], f'RECORDING_{label}': recording['id'], f'SOURCE_{label}': source['id'], f'FIELD_{label}': speed['id'],
                       f'SESSION_KEY_{label}': key('sessions', session['id']), f'SOURCE_KEY_{label}': key('sources', source['id'])})
    for token,value in tokens.items():
        oracle_text = oracle_text.replace('@' + token + '@', value)
    oracle = json.loads(oracle_text)
    documents, comparisons = [], []
    for label in ('A', 'C'):
        source, recording, session, x, y = selected[label]
        identity = literal(label) + ' AS fixture,_hs_robot_id AS robot,_hs_session_id AS session,_hs_recording_id AS recording,_hs_source_id AS source,_hs_source_sequence AS sequence,_hs_source_time_us AS time'
        where = ' WHERE _hs_robot_id=' + literal(robot) + ' AND _hs_session_id=' + literal(session['id']) + ' AND _hs_source_id=' + literal(source['id'])
        raw = 'SELECT ' + identity + ',' + identifier(x['column_name']) + ' AS speed,' + identifier(y['column_name']) + ' AS y FROM ' + x['relation'] + where
        binding = next(b for b in discovery['analytical'] if x['id'] in b['field_ids'] and not b['signal_id'])
        speed_name = binding['column']
        analytical = (literal(label) + ' AS fixture,robot_key AS robot,session_key AS session,source_key AS source,segment_id AS segment,source_time_us AS time,session_time_us AS session_time,'
            + identifier(speed_name) + ' AS speed,' + identifier(speed_name + '_origin_time_us') + ' AS speed_origin_time,y,y_origin_time_us AS y_origin_time FROM ' + binding['relation']
            + ' WHERE session_key=' + literal(tokens[f'SESSION_KEY_{label}']) + ' AND source_key=' + literal(tokens[f'SOURCE_KEY_{label}']))
        analytical = 'SELECT ' + analytical
        datasets = []
        for name, sql, row_key, column_key, order in [('Raw', raw, 'raw_rows', 'raw_columns', '_hs_source_sequence'), ('Interpreted', analytical, 'before_rows', 'columns', 'segment_id,source_time_us')]:
            record = run(['query', '--sql', sql + ' ORDER BY ' + order, '--max-rows', '100', '--max-bytes', '65536'])
            data = record['response']['data']
            assert data['rows'] == [r for r in oracle[row_key] if r[0] == label], (label,name,data)
            assert [c['name'] for c in data['columns']] == oracle[column_key]
            comparisons.append(dict(fixture=label, kind=name, rows='literal oracle passed', run_id=data['run_id'], snapshot_id=data['snapshot_id']))
            context = dict(scope='Comparison / ' + session['name'], sources=[dict(library=str(library),
                robot_id=robot, robot_name='Comparison', session_id=session['id'], session_name=session['name'],
                recording_id=recording['id'], recording_name=recording.get('name') or 'Recording ' + label,
                source_id=source['id'], source_name=fixtures[0 if label == 'A' else 2][1], field_ids=[x['id'],y['id']])],
                origins='Interpreted rows are epochs; speed_origin_time is the source time each filled value was logged. Raw values are observations.',
                continuity='Source sequence orders observations; the interpreted segment column preserves resets. No lines connect observations.',
                alignment='A is its source reference; C has unknown session placement. Datasets retain separate snapshots.',
                uncertainty='Unknown; interpreted uncertainty is null, not zero.')
            datasets.append(dict(name=name, evidence=record, context=context, charts=[dict(title=name + ' speed', x=5,
                x_label='Source sequence' if name == 'Raw' else 'Source time (us)', y_label='Speed (unit unknown)', series=[dict(column=7, label=name)])]))
        findings = (['Raw speed is 9007199254740993, 42, then null. Interpreted speed is 42 at 10 us, where 42 was logged last, and 42 carried at 20 us.',
                     'At time 20 us, interpreted speed carries from time 10 us. Timing uncertainty is unknown.']
                    if label == 'A' else ['C resets at source time 2 us. Speed and its origin are absent there; the earlier speed is not carried across the reset.',
                                          'Session placement and timing uncertainty remain unknown.'])
        documents.append(dict(title='Comparison / ' + session['name'] + ' / ' + label, question=QUESTION if label == 'A' else 'Inspect C reset continuity.', findings=findings, datasets=datasets))
    # Render with the library unavailable. The writer has no CLI dependency.
    unavailable = output / 'library-unavailable'
    library.rename(unavailable)
    checks = []
    try:
        for index, document in enumerate(documents):
            (evidence / f'report-input-{index}.json').write_text(json.dumps(document, indent=2), encoding='utf-8')
            path = writer.write_report(document, output)
            checks.append(inspect_report(path, document))
        first = Path(checks[0]['path'])
        before = digest(first)
        second = writer.write_report(documents[0], output)
        assert digest(first) == before
        checks.append(inspect_report(second, documents[0]))
        moved = output / 'moved' / first.name
        moved.parent.mkdir()
        first.rename(moved)
        assert digest(moved) == before
        checks[0] = inspect_report(moved, documents[0])
    finally:
        unavailable.rename(library)
    for agent, folder in [('codex','.agents'), ('claude','.claude')]:
        workspace = output / (agent + '-workspace')
        shutil.copytree(skills / 'hawk-scope', workspace / folder / 'skills/hawk-scope')
        (workspace / 'question.txt').write_text(f'CLI: {cli}\nLibrary: {library}\nOutput root: {workspace}\n\n{QUESTION}\n', encoding='utf-8')
    summary = dict(status='passed', scope='Agent-operated real CLI oracle and static report checks only',
        date=datetime.datetime.now(datetime.timezone.utc).isoformat(), application_manifest=app_manifest, skill_manifest=skill_manifest,
        fixture_sha256={f[1]:digest(evidence / f[1]) for f in fixtures}, oracle_sha256=digest(ROOT / 'tests/fixtures/comparison-expected.json'),
        comparisons=comparisons, reports=checks, earlier_report_unchanged=True, retained_render_with_library_unavailable=True,
        installed_agents='unmet: run fresh conversations separately', offline_browser='unmet: actual rendered/network inspection required',
        human_acceptance_5_1_and_3_7='pending independently')
    (evidence / 'verification.json').write_text(json.dumps(summary, indent=2), encoding='utf-8')
    print(output)


if __name__ == '__main__':
    main()
