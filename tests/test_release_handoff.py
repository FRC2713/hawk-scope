"""Small manifest and release-evidence failure fixtures; real recovery runs in verify_release."""
import argparse
import json
from pathlib import Path
import sys
import tempfile
import unittest
import subprocess
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from package_agent_skills import digest, package
from verify_agent_skills import check_package
from verify_release import external_output, pending_acceptance, run
import verify_release_recovery as recovery


class ReleaseHandoff(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.bundle = package(self.root / 'skills')

    def test_exact_bundle_and_existing_destination(self):
        self.assertEqual(len(check_package(self.bundle)['files']), 17)
        before = digest(self.bundle / 'package-manifest.json')
        with self.assertRaises(FileExistsError):
            package(self.bundle)
        self.assertEqual(digest(self.bundle / 'package-manifest.json'), before)

    def test_missing_changed_added_files(self):
        target = self.bundle / 'hawk-scope/setup.md'
        original = target.read_bytes()
        target.unlink()
        with self.assertRaises(ValueError): check_package(self.bundle)
        target.write_bytes(original + b'changed')
        with self.assertRaises(ValueError): check_package(self.bundle)
        target.write_bytes(original)
        (self.bundle / 'unlisted').touch()
        with self.assertRaises(ValueError): check_package(self.bundle)

    def test_empty_manifest_and_removed_essential_resource(self):
        path = self.bundle / 'package-manifest.json'
        manifest = json.loads(path.read_text())
        path.write_text(json.dumps({'files':{}}))
        with self.assertRaises(ValueError): check_package(self.bundle)
        del manifest['files']['hawk-scope/scripts/run_history.py']
        (self.bundle / 'hawk-scope/scripts/run_history.py').unlink()
        path.write_text(json.dumps(manifest))
        with self.assertRaisesRegex(ValueError, 'essential'): check_package(self.bundle)

    def test_escape_rejected(self):
        path = self.bundle / 'package-manifest.json'
        manifest = json.loads(path.read_text())
        (self.root / 'outside').write_text('outside')
        manifest['files']['../outside'] = digest(self.root / 'outside')
        path.write_text(json.dumps(manifest))
        with self.assertRaises(ValueError): check_package(self.bundle)

    def test_application_missing_runtime_is_not_a_valid_package(self):
        application = self.root / 'application'; application.mkdir()
        (application / 'hawk-scope.exe').write_bytes(b'fixture')
        (application / 'package-manifest.json').write_text(json.dumps(dict(platform='windows_amd64',
            files={'hawk-scope.exe':digest(application / 'hawk-scope.exe')})))
        with self.assertRaisesRegex(ValueError, 'essential'): check_package(application)

    def test_windows_manifest_cannot_omit_each_crt_dependency(self):
        application = self.root / 'application'; application.mkdir()
        names = ['hawk-scope.exe', 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll']
        names += ['runtime/windows_amd64/' + name for name in
                  ('manifest.json', 'ducklake.duckdb_extension', 'sqlite_scanner.duckdb_extension')]
        for name in names:
            path = application / name; path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b'fixture')
        manifest = dict(platform='windows_amd64', files={n:digest(application / n) for n in names})
        path = application / 'package-manifest.json'
        path.write_text(json.dumps(manifest))
        check_package(application)
        for name in ('msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'):
            with self.subTest(dependency=name):
                (application / name).unlink()
                reduced = dict(manifest, files={n:h for n,h in manifest['files'].items() if n != name})
                path.write_text(json.dumps(reduced))
                with self.assertRaisesRegex(ValueError, name): check_package(application)
                (application / name).write_bytes(b'fixture')
        path.write_text(json.dumps(manifest))
        check_package(application)

    def test_output_cannot_overlap_or_overwrite(self):
        for path in (self.bundle, self.bundle / 'evidence', self.root):
            with self.assertRaises(ValueError): external_output(path, [self.bundle])
        existing = self.root / 'existing'; existing.mkdir()
        with self.assertRaises(FileExistsError): external_output(existing, [self.bundle])

    def test_failed_setup_retains_failure_without_acceptance(self):
        output = self.root / 'failed'
        with self.assertRaises(FileNotFoundError):
            run(argparse.Namespace(application=self.root/'missing', skills=self.bundle, output=output))
        record = json.loads((output / 'verification.json').read_text())
        self.assertEqual(record['status'], 'failed')
        self.assertFalse(record['release_accepted'])
        self.assertEqual(record['phases'], [])

    def test_human_and_platform_records_never_claim_automation(self):
        record = pending_acceptance(self.bundle, self.bundle)
        self.assertTrue(record['status'].startswith('blocked'))
        for agent in record['agents'].values():
            self.assertEqual(len(agent['phases']), 7)
            self.assertTrue(all(p['status']=='pending' for p in agent['phases']))
        self.assertTrue(all(p['status']=='not run' for p in record['platforms'].values()))


class RecoveryEvidence(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def test_failed_command_retains_terminal_status_and_output(self):
        for result, exception in [
            (subprocess.CompletedProcess([], 1, '{"ok":false}', 'diagnostic'), AssertionError),
            (subprocess.CompletedProcess([], 0, 'partial JSON', 'parse diagnostic'), json.JSONDecodeError)]:
            with self.subTest(stdout=result.stdout):
                checks = recovery.Checks(self.root/'cli', self.root/'library', self.root)
                with patch.object(recovery.subprocess, 'run', return_value=result):
                    with self.assertRaises(exception): checks.call('runtime')
                entry = json.loads((self.root/'operations.json').read_text())[0]
                self.assertEqual(entry['status'], 'failed')
                self.assertEqual(entry['stdout'], result.stdout)
                self.assertEqual(entry['stderr'], result.stderr)
                self.assertEqual(entry['exit_code'], result.returncode)
                self.assertEqual(entry['error_type'], exception.__name__)

    def test_timeout_retains_partial_bytes_and_failed_status(self):
        checks = recovery.Checks(self.root/'cli', self.root/'library', self.root)
        error = subprocess.TimeoutExpired(['cli'], 45, output=b'partial\xff', stderr=b'stopped')
        with patch.object(recovery.subprocess, 'run', side_effect=error):
            with self.assertRaises(subprocess.TimeoutExpired): checks.call('runtime')
        entry = json.loads((self.root/'operations.json').read_text())[0]
        self.assertEqual(entry['status'], 'failed')
        self.assertEqual(entry['stdout'], 'partial\ufffd')
        self.assertEqual(entry['stderr'], 'stopped')
        self.assertTrue(entry['timed_out'])
        self.assertIsNone(entry['exit_code'])

    def test_standalone_failure_publishes_running_then_failed_summary(self):
        output = self.root/'failure'
        def fail(command, **kwargs):
            self.assertEqual(json.loads((output/'verification.json').read_text())['status'], 'running')
            raise OSError('missing executable')
        with patch.object(recovery.subprocess, 'run', side_effect=fail):
            with self.assertRaises(OSError): recovery.verify(self.root/'missing', self.root/'library', output)
        summary = json.loads((output/'verification.json').read_text())
        self.assertEqual(summary['status'], 'failed')
        self.assertEqual(summary['executed_checks'], 0)
        self.assertEqual(summary['executed_commands'], 1)
        self.assertEqual(summary['error_type'], 'OSError')
        entry = json.loads((output/'operations.json').read_text())[0]
        self.assertEqual(entry['status'], 'failed')
        self.assertIsNone(entry['stdout'])
        with self.assertRaises(FileExistsError): recovery.verify(self.root/'missing', self.root/'library', output)
        self.assertEqual(json.loads((output/'verification.json').read_text()), summary)

    def test_expected_refusal_remains_a_passing_check(self):
        checks = recovery.Checks(self.root/'cli', self.root/'library', self.root)
        with patch.object(recovery.subprocess, 'run', return_value=subprocess.CompletedProcess([], 1, '{"ok":false}', '')):
            self.assertEqual(checks.call('restore', ok=False), {'ok':False})
        self.assertEqual(json.loads((self.root/'operations.json').read_text())[0]['status'], 'passed')


if __name__ == '__main__': unittest.main()
