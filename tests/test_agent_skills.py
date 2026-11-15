"""Tiny runner and portable-bundle regressions; no agent conversations simulated."""
import importlib.util
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, ROOT / path)
    value = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(value)
    return value


runner = module('runner', 'skills/hawk-scope/scripts/run_query.py')
packager = module('packager', 'scripts/package_agent_skills.py')


class AgentSkills(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.cli = self.root / 'hawk-scope.exe'
        self.cli.touch()
        self.library = self.root / 'library'
        self.library.mkdir()
        (self.library / 'catalog.sqlite').touch()

    def options(self, extra=None):
        return runner.parser().parse_args(['--cli', str(self.cli), '--library', str(self.library),
            '--evidence', str(self.root / 'evidence'), *(extra or ['query', '--sql', 'SELECT 1'])])

    def test_missing_setup_does_not_launch_or_create_library(self):
        for missing in ('cli', 'library'):
            args = self.options()
            setattr(args, missing, self.root / 'absent')
            with patch.object(runner.subprocess, 'run') as execute:
                record, path = runner.run(args)
            execute.assert_not_called()
            self.assertEqual(record['outcome'], 'setup_error')
            self.assertTrue(path.is_file())
            self.assertFalse((self.root / 'absent').exists())

    def test_finite_limits_and_headless_commands(self):
        for flag, value in [('--max-rows', '0'), ('--max-rows', '1000001'), ('--max-bytes', '67108865')]:
            with patch.object(runner.subprocess, 'run') as execute:
                record, _ = runner.run(self.options(['query', '--sql', 'SELECT 1', flag, value]))
            execute.assert_not_called()
            self.assertEqual(record['outcome'], 'setup_error')
        with self.assertRaises(SystemExit):
            self.options(['import'])

    def test_outcomes_preserve_attempts_and_exact_values(self):
        data = dict(columns=[{'name':'x','logical_type':'BIGINT','encoding':'decimal_string'}],
                    rows=[['9007199254740993'], [None]], complete=True, run_id='r', snapshot_id='s')
        cases = [('complete', 0, {'api_version':1,'ok':True,'data':data}),
                 ('empty', 0, {'api_version':1,'ok':True,'data':{**data,'rows':[]}}),
                 ('limited', 0, {'api_version':1,'ok':True,'data':{**data,'complete':False,'limit_reason':'rows'}}),
                 ('error', 1, {'api_version':1,'ok':False,'error':{'code':'runtime_missing'}}),
                 ('cancelled', 130, {'api_version':1,'ok':False,'error':{'code':'cancelled'}}),
                 ('invalid_response', 0, {'api_version':2,'ok':True,'data':data})]
        paths = []
        for outcome, code, response in cases:
            stdout = json.dumps(response)
            result = subprocess.CompletedProcess([], code, stdout, 'diagnostic')
            with patch.object(runner.subprocess, 'run', return_value=result) as execute:
                record, path = runner.run(self.options())
            execute.assert_called_once()
            self.assertEqual(record['outcome'], outcome)
            self.assertEqual(record['stdout'], stdout)
            self.assertEqual(record['sql'], 'SELECT 1')
            self.assertEqual(record['stderr'], 'diagnostic')
            self.assertIn('query', record['command'])
            self.assertNotIn('HAWK_SCOPE_RUNTIME', execute.call_args.kwargs['env'])
            self.assertEqual(json.loads(path.read_text())['response'], response)
            paths.append(path)
        self.assertEqual(len(set(paths)), len(cases))

    def test_timeout_is_distinct_and_never_retries(self):
        with patch.object(runner.subprocess, 'run', side_effect=subprocess.TimeoutExpired(
                ['cli'], 30, output=b'partial', stderr=b'stopped')) as execute:
            record, _ = runner.run(self.options())
        execute.assert_called_once()
        self.assertEqual(record['outcome'], 'timeout')
        self.assertEqual(record['stdout'], 'partial')
        self.assertIsNone(record['response'])

    def test_evidence_cannot_write_inside_library(self):
        args = self.options()
        args.evidence = self.library / 'evidence'
        with patch.object(runner.subprocess, 'run') as execute:
            with self.assertRaisesRegex(ValueError, 'outside the library'):
                runner.run(args)
        execute.assert_not_called()
        self.assertFalse(args.evidence.exists())

    def test_packaged_resources_and_outcome_guidance(self):
        output = packager.package(self.root / 'bundle')
        manifest = json.loads((output / 'package-manifest.json').read_text())
        self.assertEqual(len(manifest['packaging_source_revision']), 40)
        self.assertEqual(set(manifest['files']), {'hawk-scope/SKILL.md', 'hawk-scope/setup.md',
            'hawk-scope/query-contract.md', 'hawk-scope/scripts/run_query.py',
            'hawk-scope/report-contract.md', 'hawk-scope/scripts/write_report.py',
            'hawk-scope/knowledge-contract.md', 'hawk-scope/scripts/run_knowledge.py'})
        for name, digest in manifest['files'].items():
            self.assertEqual(packager.digest(output / name), digest)
        with self.assertRaises(FileExistsError):
            packager.package(output)
        contract = (output / 'hawk-scope/query-contract.md').read_text()
        for text in ('empty', 'limited', 'error', 'cancelled', 'timeout', 'setup_error',
                     'No automatic retry', 'snapshot_id', '9007199254740993', 'Unknown uncertainty'):
            self.assertIn(text, contract)
        skill = (output / 'hawk-scope/SKILL.md').read_text()
        self.assertIn('Missing or ambiguous', skill)
        self.assertIn('setup.md', skill)
        self.assertIn('query-contract.md', skill)


knowledge_runner = module('knowledge_runner', 'skills/hawk-scope/scripts/run_knowledge.py')

class KnowledgeRunner(unittest.TestCase):
    def test_request_is_durable_before_dispatch_and_timeout_is_uncertain(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory); cli=root/'cli.exe'; cli.touch(); library=root/'library'; library.mkdir(); (library/'catalog.sqlite').touch()
            request=root/'input.json'; payload={'operation_id':'stable-operation','note':{'claim':'exact retained input'}}; request.write_text(json.dumps(payload))
            args=knowledge_runner.parser().parse_args(['--cli',str(cli),'--library',str(library),'--evidence',str(root/'evidence'),'create','--request',str(request)])
            def dispatch(command, **kwargs):
                retained=Path(command[-1]); self.assertEqual(json.loads(retained.read_text()),payload)
                self.assertTrue((retained.parent/'dispatch.json').is_file())
                request.write_text('changed original')
                self.assertEqual(json.loads(retained.read_text()),payload)
                raise subprocess.TimeoutExpired(command,30)
            with patch.object(knowledge_runner.subprocess,'run',side_effect=dispatch) as execute:
                record,path=knowledge_runner.run(args)
            execute.assert_called_once(); self.assertEqual(record['outcome'],'uncertain')
            self.assertEqual(json.loads((path/'request.json').read_text()),payload)
            self.assertEqual(json.loads((path/'response.json').read_text())['outcome'],'uncertain')

    def test_failed_prewrite_prevents_dispatch(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);cli=root/'cli';cli.touch();library=root/'library';library.mkdir();(library/'catalog.sqlite').touch();request=root/'request.json';request.write_text('{"operation_id":"op"}')
            args=knowledge_runner.parser().parse_args(['--cli',str(cli),'--library',str(library),'--evidence',str(root/'evidence'),'create','--request',str(request)])
            with patch.object(knowledge_runner,'durable',side_effect=OSError('disk full')), patch.object(knowledge_runner.subprocess,'run') as execute:
                with self.assertRaises(OSError): knowledge_runner.run(args)
            execute.assert_not_called()


if __name__ == '__main__':
    unittest.main()
