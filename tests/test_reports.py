"""Small deterministic renderer/publication checks; no installed-agent simulation."""
from concurrent.futures import ThreadPoolExecutor
import copy
import hashlib
from html.parser import HTMLParser
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
WRITER = ROOT / 'skills/hawk-scope/scripts/write_report.py'
spec = importlib.util.spec_from_file_location('reports', WRITER)
reports = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reports)


class Inspection(HTMLParser):
    def __init__(self, content):
        super().__init__(convert_charrefs=True)
        self.embedded, self.active, self.points, self.tags = '', False, [], []
        self.feed(content)

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        self.tags.append((tag, attrs))
        if tag == 'pre' and attrs.get('id') == 'report-evidence':
            self.active = True
        if tag == 'circle':
            self.points.append(attrs)

    def handle_endtag(self, tag):
        if tag == 'pre':
            self.active = False

    def handle_data(self, data):
        if self.active:
            self.embedded += data


def document(library):
    source = dict(library=str(library), robot_id='r', robot_name='Comparison',
                  session_id='s', session_name='Session A', recording_id='rec',
                  recording_name='Recording', source_id='src', source_name='source.wpilog', field_ids=['f'])
    data = dict(columns=[dict(name='sequence', logical_type='BIGINT', encoding='decimal-string'),
                         dict(name='speed', logical_type='BIGINT', encoding='decimal-string')],
                rows=[['0', '9007199254740993'], ['1', '42'], ['2', None]],
                complete=True, run_id='run', snapshot_id='snapshot', limit_reason=None)
    evidence = dict(sql='SELECT captured_values', request=dict(command='query', library=str(library), max_rows=10, max_bytes=4096),
                    exit_code=0, outcome='complete', response=dict(api_version=1, ok=True, data=data))
    return dict(title='Speed', question='Compare speed', findings=['Exact values retained.'], datasets=[dict(
        name='Observations', evidence=evidence, context=dict(scope='Comparison / Session A', sources=[source],
        origins='Captured origin columns', continuity='Source order; unknown between sources',
        alignment='Source clock', uncertainty='Unknown'), charts=[dict(title='Speed', x=0,
        x_label='Source sequence', y_label='Speed (unit unknown)', series=[dict(column=1, label='Raw')])])])


class Reports(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.library = self.root / 'library'
        self.library.mkdir()
        self.doc = document(self.library)
        self.before = copy.deepcopy(self.doc)

    def write(self, value=None):
        return reports.write_report(self.doc if value is None else value, self.root)

    def test_rerun_offline_identity_and_rejected_nonexecutions(self):
        evidence=self.doc['datasets'][0]['evidence']
        evidence['request'].update(command='history',action='rerun',id='old')
        evidence['source_history_id']='old'
        evidence['history_inspection']={'outcome':'complete','exit_code':0,'response':{'api_version':1,'ok':True,'data':{
            'id':'old','sql':evidence['sql'],'limits':{'rows':10,'bytes':4096}}}}
        self.library.rmdir()
        path=self.write()
        self.assertIn('old',path.read_text())
        for action in ('get','search','retry'):
            evidence['request']['action']=action
            with self.assertRaises(reports.ReportError): self.write()
        evidence['request']['action']='rerun'
        evidence['response']['data']['run_id']='old'
        with self.assertRaises(reports.ReportError): self.write()

    def test_exact_embedding_positions_and_offline_assets(self):
        path = self.write()
        content = path.read_text(encoding='utf-8')
        parsed = Inspection(content)
        self.assertEqual(json.loads(parsed.embedded), self.doc)
        self.assertEqual(self.doc, self.before)
        self.assertEqual([(p['data-row'], p['data-x-column'], p['data-y-column']) for p in parsed.points], [('0','0','1'), ('1','0','1')])
        self.assertIn('9007199254740993', content)
        self.assertIn('Coordinates are approximate', content)
        self.assertIn('Omitted observations: 1', content)
        self.assertFalse(any(t in ('script', 'link', 'img', 'iframe') or 'src' in a or 'href' in a for t, a in parsed.tags))
        self.assertIn("default-src 'none'", content)
        self.assertTrue(path.is_absolute())
        self.assertEqual(path.parent, self.root / 'reports')

    def test_complex_types_duplicates_markup_and_multiple_snapshots(self):
        dataset = self.doc['datasets'][0]
        data = dataset['evidence']['response']['data']
        kinds = [('DECIMAL(30,4)', 'decimal-string', '9007199254740993.0100'),
                 ('BIGINT[][]', 'decimal-string', [['1', None], ['2']]),
                 ('BLOB', 'base64', 'AAH/'), ('DOUBLE', 'json', 'NaN'),
                 ('VARCHAR', 'json', '</pre><script>alert(1)</script><img src="https://bad">')]
        data['columns'] += [dict(name='speed', logical_type=k, encoding=e) for k,e,v in kinds]
        for row in data['rows']:
            row.extend(copy.deepcopy(v) for k,e,v in kinds)
        dataset['charts'][0]['series'] += [dict(column=5, label='Nonfinite'), dict(column=3, label='List')]
        self.doc['title'] = '<svg onload="alert(1)">'
        other = copy.deepcopy(dataset)
        other['evidence']['response']['data']['snapshot_id'] = 'other-snapshot'
        self.doc['datasets'].append(other)
        parsed = Inspection(self.write().read_text())
        self.assertEqual(json.loads(parsed.embedded), self.doc)
        self.assertFalse(any(t == 'script' or 'onload' in a or 'src' in a for t,a in parsed.tags))
        self.assertEqual({p['data-dataset'] for p in parsed.points}, {'0', '1'})

    def test_empty_limited_and_invalid_evidence(self):
        evidence = self.doc['datasets'][0]['evidence']
        data = evidence['response']['data']
        data.update(rows=[], complete=True)
        evidence['outcome'] = 'empty'
        content = self.write().read_text()
        self.assertIn('No data.', content)
        self.assertNotIn('<svg ', content)
        data.update(rows=[['0','42']], complete=False, limit_reason=dict(kind='rows', limit=1))
        evidence['outcome'] = 'limited'
        self.assertIn('Partial results.', self.write().read_text())
        for mutate in (lambda d: d['datasets'][0]['evidence'].update(outcome='cancelled'),
                       lambda d: d['datasets'][0]['evidence'].update(sql=''),
                       lambda d: d['datasets'][0]['context'].update(sources=[]),
                       lambda d: d['datasets'][0]['charts'][0].update(x='sequence'),
                       lambda d: d['datasets'][0]['evidence']['response']['data'].update(rows=[['0', 9007199254740993]])):
            invalid = copy.deepcopy(self.doc)
            mutate(invalid)
            old = set((self.root / 'reports').iterdir())
            with self.assertRaises(reports.ReportError):
                self.write(invalid)
            self.assertEqual(set((self.root / 'reports').iterdir()), old)

    def test_exact_row_boundary(self):
        self.doc['datasets'][0]['charts'] = []
        data = self.doc['datasets'][0]['evidence']['response']['data']
        data['rows'] = [['0', None]] * 10000
        self.write()
        data['rows'].append(['0', None])
        with self.assertRaisesRegex(reports.ReportError, '10001 rows'):
            self.write()

    def test_exact_utf8_byte_boundary(self):
        # Fixed chunks isolate the publication byte counter, including multibyte text.
        count = reports.MAX_BYTES
        with patch.object(reports, 'render', return_value=iter(['é' * (count // 2)])):
            path = self.write()
        self.assertEqual(path.stat().st_size, count)
        before = hashlib.sha256(path.read_bytes()).hexdigest()
        with patch.object(reports, 'render', return_value=iter(['é' * (count // 2), 'x'])):
            with self.assertRaisesRegex(reports.ReportError, str(count + 1)):
                self.write()
        self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), before)
        self.assertEqual(len(list(path.parent.glob('*.html'))), 1)
        self.assertFalse(list(path.parent.glob('*.tmp')))

    def test_repeated_series_expansion_is_bounded_before_rendering(self):
        dataset = self.doc['datasets'][0]
        chart = dataset['charts'][0]
        data = dataset['evidence']['response']['data']
        chart['series'] *= 10000
        original = reports.number
        calls = 0
        def bounded_number(value, column):
            nonlocal calls
            calls += 1
            self.assertLessEqual(calls, 2 * len(data['rows']),
                                 'Repeated series must not expand captured rows during preflight')
            return original(value, column)
        # A scaled byte budget makes the guaranteed-output rejection tiny and
        # deterministic. It must occur before the first chart chunk is yielded.
        with patch.object(reports, 'MAX_BYTES', 1024), patch.object(reports, 'number', side_effect=bounded_number):
            with self.assertRaisesRegex(reports.ReportError, 'Chart alone requires at least.*Narrow the query or chart selection'):
                next(reports.chart_html(chart, data, 0))
        self.assertEqual(calls, 2 * len(data['rows']))
        chart['series'] = chart['series'][:2]
        content = self.write().read_text()
        self.assertEqual(len(Inspection(content).points), 4)
        self.assertIn('Omitted observations: 2', content)

    def test_library_default_custom_and_link_destinations(self):
        with self.assertRaisesRegex(reports.ReportError, 'outside every'):
            reports.write_report(self.doc, self.library)
        with patch.object(reports.Path, 'cwd', return_value=self.library):
            with self.assertRaises(reports.ReportError):
                reports.write_report(self.doc)
        second = self.root / 'second-library'
        second.mkdir()
        self.doc['datasets'][0]['context']['sources'][0]['library'] = str(second)
        with self.assertRaises(reports.ReportError):
            reports.write_report(self.doc, second)
        alias = self.root / 'alias'
        try:
            alias.symlink_to(self.library, target_is_directory=True)
        except OSError:
            if os.name != 'nt':
                raise
            result = subprocess.run(['cmd', '/c', 'mklink', '/J', str(alias), str(self.library)], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
        with self.assertRaises(reports.ReportError):
            reports.write_report(self.doc, alias)
        # Remove junction explicitly before TemporaryDirectory cleanup.
        if os.name == 'nt' and not alias.is_symlink():
            os.rmdir(alias)

        # A reports link leading outside cannot make an in-library root valid.
        external = self.root / 'external-reports'
        external.mkdir()
        escape = self.library / 'reports'
        try:
            escape.symlink_to(external, target_is_directory=True)
        except OSError:
            if os.name != 'nt':
                raise
            result = subprocess.run(['cmd', '/c', 'mklink', '/J', str(escape), str(external)], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
        try:
            with self.assertRaisesRegex(reports.ReportError, 'Output root'):
                reports.write_report(self.doc, self.library)
        finally:
            if os.name == 'nt' and not escape.is_symlink():
                os.rmdir(escape)
            else:
                escape.unlink()

    def test_collision_concurrency_and_old_hash(self):
        old = self.write()
        digest = hashlib.sha256(old.read_bytes()).hexdigest()
        original = reports.os.link
        attempts = []
        def collide_once(source, target):
            attempts.append(target)
            if len(attempts) == 1:
                raise FileExistsError()
            original(source, target)
        with patch.object(reports.os, 'link', side_effect=collide_once) as link:
            self.assertTrue(self.write().is_file())
            self.assertEqual(link.call_count, 2)
        with patch.object(reports.os, 'link', side_effect=FileExistsError()):
            with self.assertRaisesRegex(reports.ReportError, 'collisions'):
                self.write()
        with ThreadPoolExecutor(max_workers=4) as pool:
            paths = list(pool.map(lambda _: self.write(), range(4)))
        self.assertEqual(len(set(paths)), 4)
        self.assertTrue(all(json.loads(Inspection(p.read_text()).embedded) == self.doc for p in paths))
        self.assertEqual(hashlib.sha256(old.read_bytes()).hexdigest(), digest)

    def test_render_write_flush_link_and_cleanup_faults(self):
        old = self.write()
        original_bytes = old.read_bytes()
        def broken(*args):
            yield 'partial'
            raise OSError('injected rendering/write failure')
        for target, replacement in [('render', broken), ('os.fsync', OSError('flush')), ('os.link', OSError('publish'))]:
            owner, name = (reports.os, target[3:]) if target.startswith('os.') else (reports, target)
            kwargs = dict(side_effect=replacement) if isinstance(replacement, Exception) else dict(new=replacement)
            with patch.object(owner, name, **kwargs):
                with self.assertRaises(reports.ReportError):
                    self.write()
            self.assertEqual(list(old.parent.glob('*.html')), [old])
            self.assertFalse(list(old.parent.glob('*.tmp')))
            self.assertEqual(old.read_bytes(), original_bytes)
            self.assertEqual(self.doc, self.before)
        with patch.object(reports.os, 'link', side_effect=OSError('publish')), patch.object(reports.Path, 'unlink', side_effect=OSError('cleanup')):
            with self.assertRaisesRegex(reports.ReportError, r'Temporary cleanup failed:.*\.tmp'):
                self.write()

    def test_actual_write_and_flush_faults_and_path_recheck(self):
        old = self.write()
        before = old.read_bytes()
        original = reports.tempfile.NamedTemporaryFile
        class FailingOutput:
            def __init__(self, failure, *args, **kwargs):
                self.output = original(*args, **kwargs)
                self.failure = failure
                self.name = self.output.name
            def __enter__(self):
                return self
            def __exit__(self, *args):
                self.output.close()
            def write(self, data):
                if self.failure == 'write':
                    self.output.write(data[:5])
                    raise OSError('disk write failed')
                return self.output.write(data)
            def flush(self):
                raise OSError('flush failed')
        for failure in ('write', 'flush'):
            with patch.object(reports.tempfile, 'NamedTemporaryFile', side_effect=lambda *a, **kw: FailingOutput(failure, *a, **kw)):
                with self.assertRaises(reports.ReportError):
                    self.write()
            self.assertEqual(old.read_bytes(), before)
            self.assertEqual(list(old.parent.glob('*.html')), [old])
            self.assertFalse(list(old.parent.glob('*.tmp')))
        with patch.object(reports, 'destination', side_effect=[old.parent, self.library / 'reports']):
            with self.assertRaisesRegex(reports.ReportError, 'path changed'):
                self.write()
        self.assertEqual(old.read_bytes(), before)

    def test_process_interruption_never_exposes_partial_html(self):
        old = self.write()
        original = old.read_bytes()
        input_path = self.root / 'input.json'
        input_path.write_text(json.dumps(self.doc))
        ready = self.root / 'ready'
        script = self.root / 'interrupt.py'
        script.write_text('import importlib.util,time\nfrom pathlib import Path\n'
            f's=importlib.util.spec_from_file_location("w",{str(WRITER)!r})\nw=importlib.util.module_from_spec(s)\ns.loader.exec_module(w)\n'
            f'd=w.load_document({str(input_path)!r})\n'
            'def render(*args):\n yield "partial"\n'
            f' Path({str(ready)!r}).touch()\n time.sleep(30)\nw.render=render\n'
            f'w.write_report(d,{str(self.root)!r})\n')
        process = subprocess.Popen([sys.executable, str(script)])
        try:
            deadline = time.monotonic() + 10
            while not ready.exists() and time.monotonic() < deadline:
                time.sleep(.02)
            self.assertTrue(ready.exists())
        finally:
            process.kill()
            process.wait(timeout=5)
        self.assertEqual(list(old.parent.glob('*.html')), [old])
        self.assertEqual(old.read_bytes(), original)
        self.assertEqual(json.loads(input_path.read_text()), self.doc)
        self.assertTrue(list(old.parent.glob('*.tmp')))


if __name__ == '__main__':
    unittest.main()
