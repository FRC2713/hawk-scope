import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from package_agent_skills import digest, package
from verify_agent_skills import check_package


class PackageManifest(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
