"""Actual bounded helpers in both installed layouts; not model conversations."""
import importlib.util
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from package_agent_skills import package
from verify_agent_skills import fixture
from verify_readable_delivery import check_result, check_statement, hide_originals

class ReadableConsumers(unittest.TestCase):
    def test_delivery_rejects_unscoped_or_unordered_sql(self):
        bad_sql = {
            'raw': """SELECT source_time_us, "old_speed" FROM observations."readable_robot" WHERE session_key='duplicate' AND "old_speed" IS NOT NULL ORDER BY source_sequence LIMIT 1000""",
            'session': """SELECT "speed" FROM signals."readable_robot" ORDER BY source_key, source_sequence LIMIT 1000""",
            'comparison': """SELECT avg("speed") AS sample_row_aggregate FROM signals."readable_robot" WHERE session_key IN ('duplicate','duplicate_2') GROUP BY robot_key, session_key LIMIT 1000""",
            'rename': """SELECT "speed" FROM signals."readable_robot" WHERE session_key IN ('duplicate','duplicate_2') ORDER BY session_key LIMIT 1000""",
        }
        for task, statement in bad_sql.items():
            with self.subTest(task=task), self.assertRaisesRegex(ValueError, 'scope or ordering'):
                check_statement(task, statement)

    def test_delivery_rejects_schema_changes_with_identical_rows(self):
        expected = {'columns': [['speed', 'BIGINT']], 'rows': [['10']]}
        for surface, key in [('cli', 'logical_type'), ('native-relocated', 'type')]:
            for name, kind in [('new_name', 'BIGINT'), ('speed', 'VARCHAR')]:
                with self.subTest(surface=surface, name=name, kind=kind), self.assertRaisesRegex(ValueError, 'schema'):
                    check_result(surface, 'raw', {'columns': [{'name': name, key: kind}],
                                 'rows': [['10']], 'complete': True}, expected)

    def test_delivery_returns_originals_after_restore_or_setup_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            paths = [Path(directory) / n for n in ('library', 'old_speed.wpilog', 'new_speed.wpilog')]
            paths[0].mkdir()
            for path in paths[1:]:
                path.write_bytes(b'fixture')
            with self.assertRaisesRegex(RuntimeError, 'read failed'):
                with hide_originals(paths):
                    self.assertTrue(all(not p.exists() for p in paths))
                    raise RuntimeError('read failed')
            paths[-1].with_suffix('.wpilog.unavailable').touch()
            with self.assertRaisesRegex(ValueError, 'occupied'):
                with hide_originals(paths):
                    self.fail('Partial move must unwind')
            self.assertTrue(paths[0].is_dir())
            self.assertEqual([p.read_bytes() for p in paths[1:]], [b'fixture', b'fixture'])

    def test_readable_consumer_native_nonfinite_scalar_nested_and_packaged_execution(self):
        spec = importlib.util.spec_from_file_location('native', ROOT / 'skills/hawk-scope/scripts/read_native.py')
        native = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(native)
        expected = ['NaN', 'Infinity', '-Infinity', {'values': ['NaN', 'Infinity', '-Infinity', 1.25, None, True, '9007199254740993']}]
        converted = native.exact([float('nan'), float('inf'), -float('inf'), {'values': (float('nan'), float('inf'), -float('inf'), 1.25, None, True, 9007199254740993)}])
        self.assertEqual(converted, expected)
        def reject_constant(value):
            raise AssertionError('Non-JSON token: ' + value)
        self.assertEqual(json.loads(json.dumps(converted, allow_nan=False), parse_constant=reject_constant), expected)
        with tempfile.TemporaryDirectory(prefix='readable-nonfinite-') as directory:
            root = Path(directory)
            library = root / 'library'
            cli = ROOT / 'target/debug/hawk-scope.exe'
            setup = subprocess.run([str(cli), '--library', str(library), 'robot', 'create', '--name', 'Native', '--season', '2026'], capture_output=True, text=True, timeout=60)
            self.assertEqual(setup.returncode, 0, setup.stdout + setup.stderr)
            bundle = package(root / 'package')
            sql = root / 'nonfinite.sql'
            sql.write_text("SELECT 'NaN'::DOUBLE, 'Infinity'::DOUBLE, '-Infinity'::DOUBLE, {'values': ['NaN'::DOUBLE, 'Infinity'::DOUBLE, '-Infinity'::DOUBLE, 1.25, NULL]} AS nested", encoding='utf-8')
            result = subprocess.run([sys.executable, str(bundle / 'hawk-scope/scripts/read_native.py'), '--library', str(library), '--runtime', str(ROOT / 'runtime/windows_amd64'), '--file', str(sql)], capture_output=True, text=True, timeout=60)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            output = json.loads(result.stdout, parse_constant=reject_constant)
            self.assertEqual(output['result']['rows'], [['NaN', 'Infinity', '-Infinity', {'values': ['NaN', 'Infinity', '-Infinity', 1.25, None]}]])

    def test_readable_consumer_both_installed_helpers_execute_published_tasks(self):
        cli = ROOT / 'target/debug/hawk-scope.exe'
        self.assertTrue(cli.is_file(), 'Build the CLI before this real helper fixture')
        with tempfile.TemporaryDirectory(prefix='readable-consumers-') as directory:
            root = Path(directory)
            library = root / 'library'
            def invoke(args):
                result = subprocess.run([str(cli), '--library', str(library), *args], capture_output=True, text=True, timeout=60)
                value = json.loads(result.stdout)
                self.assertEqual(result.returncode, 0, value)
                return value['data']
            robot = invoke(['robot', 'create', '--name', 'Readable robot', '--season', '2026'])['robot_id']
            for name, value in [('old_speed', 10), ('new_speed', 30)]:
                path = root / (name + '.wpilog')
                fixture(path, name, [(1, 10, value), (2, 20, 1)])
                invoke(['import', '--robot', robot, '--new-session', 'Duplicate', str(path)])
            names = invoke(['names', 'discover', '--robot', robot])
            fields = [f['entity_id'] for f in names['fields'] if f['original_path'] in ('old_speed', 'new_speed')]
            invoke(['robot', 'signal', '--robot', robot, 'create', '--name', 'speed', '--field', fields[0], '--field', fields[1], '--assert-equivalent'])
            bundle = package(root / 'package')
            emitted = []
            for layout in ('.agents', '.claude'):
                skill = root / layout / 'skills/hawk-scope'
                shutil.copytree(bundle / 'hawk-scope', skill)
                def helper(args):
                    result = subprocess.run([sys.executable, str(skill / 'scripts/run_query.py'), '--cli', str(cli), '--library', str(library), '--evidence', str(root / ('evidence' + layout)), *args], capture_output=True, text=True, timeout=60)
                    value = json.loads(result.stdout)
                    self.assertEqual(result.returncode, 0, value)
                    self.assertEqual(value['outcome'], 'complete')
                    self.assertTrue(Path(value['evidence']).is_file())
                    return value['response']['data']
                names = helper(['names', 'discover', '--robot', robot])
                candidates = [s for s in names['sessions'] if s['label'] == 'Duplicate']
                self.assertEqual({s['key'] for s in candidates}, {'duplicate', 'duplicate_2'})
                raw = next(f for f in names['fields'] if f['original_path'] == 'old_speed')
                self.assertEqual(raw['preferred'], 'old_speed')
                self.assertEqual(next(s['key'] for s in candidates if s['entity_id'] == raw['session_id']), 'duplicate')
                signal = next(b for b in names['analytical'] if b['signal_id'])
                sql = [raw['raw_example'], signal['session_example'], signal['comparison_example'], signal['rename_example']]
                emitted.append(sql)
                oracle = json.loads((ROOT / 'tests/fixtures/readable-expected.json').read_text())
                expected = [oracle[task]['rows'] for task in ('raw', 'session', 'comparison', 'rename')]
                for statement, rows in zip(sql, expected, strict=True):
                    for forbidden in ('SELECT *', '_hs_', 'catalog.', robot):
                        self.assertNotIn(forbidden, statement)
                    result = helper(['query', '--sql', statement, '--max-rows', '100', '--max-bytes', '1048576'])
                    self.assertEqual(result['rows'], rows)
                    self.assertTrue(result['run_id'])
                    self.assertTrue(result['snapshot_id'])
            self.assertEqual(emitted[0], emitted[1])

if __name__ == '__main__':
    unittest.main()
