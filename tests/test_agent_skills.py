"""Tiny runner and portable-bundle regressions; no agent conversations simulated."""
import importlib.util
import json
import subprocess
import tempfile
import sys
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
sys.path.insert(0, str(ROOT / 'skills/hawk-scope/scripts'))
import_runner = module('import_runner', 'skills/hawk-scope/scripts/run_import.py')
history_runner = module('history_runner', 'skills/hawk-scope/scripts/run_history.py')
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

    def test_readable_consumer_discovery_routes_without_guessing(self):
        response = {'api_version': 1, 'ok': True, 'data': {'sessions': [
            {'label': 'Duplicate', 'key': 'first'}, {'label': 'Duplicate', 'key': 'second'}]}}
        with patch.object(runner.subprocess, 'run', return_value=subprocess.CompletedProcess([], 0, json.dumps(response), '')) as launch:
            record, path = runner.run(self.options(['names', 'discover', '--robot', 'exact-id']))
        self.assertEqual(launch.call_args.args[0][-4:], ['names', 'discover', '--robot', 'exact-id'])
        self.assertEqual(record['response'], response)
        self.assertEqual(record['outcome'], 'complete')
        self.assertIsNone(record['sql'])
        self.assertEqual(json.loads(path.read_text())['response'], response)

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
            'hawk-scope/knowledge-contract.md', 'hawk-scope/scripts/run_knowledge.py',
            'hawk-scope/import-contract.md', 'hawk-scope/scripts/run_import.py',
            'hawk-scope/history-contract.md', 'hawk-scope/scripts/run_history.py',
            'hawk-scope/direct-client.md', 'hawk-scope/scripts/read_native.py'})
        for name, digest in manifest['files'].items():
            self.assertEqual(packager.digest(output / name), digest)
            if Path(name).suffix in ('.md', '.py'):
                (output / name).read_text(encoding='utf-8')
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


class WorkflowRunners(unittest.TestCase):
    setUp = AgentSkills.setUp
    options = AgentSkills.options
    def helper_args(self, helper, extra):
        return helper.parser().parse_args(['--cli', str(self.cli), '--library', str(self.library),
            '--evidence', str(self.root / 'evidence'), *extra])

    def test_context_and_search_forwarding(self):
        for extra in (['query', '--sql', 'SELECT 1', '--robot', 'r', '--session', 's', '--source', 'x', '--name', 'Check'],
                      ['search', 'Match 5', '--robot', 'r']):
            with patch.object(runner.subprocess, 'run', return_value=subprocess.CompletedProcess([], 1, '{}', '')) as execute:
                record, _ = runner.run(self.options(extra))
            for value in extra[1:]:
                self.assertIn(value, record['command'])
            dispatch = list((self.root/'evidence').glob('*-dispatch.json'))
            self.assertTrue(dispatch)

    def test_import_partial_and_uncertain_never_retry(self):
        valid=self.root/'valid.wpilog'; valid.write_bytes(b'fixture')
        invalid=self.root/'bad.wpilog'; invalid.write_bytes(b'bad')
        args=self.helper_args(import_runner,['--robot','r','--session','s',str(valid),str(invalid)])
        response={'api_version':1,'ok':False,'error':{'code':'batch_failed','details':{'files':[{'ok':True},{'ok':False}]}}}
        def execute(command, **kwargs):
            self.assertTrue(list((self.root/'evidence').glob('*-dispatch.json')))
            return subprocess.CompletedProcess(command,1,json.dumps(response),'')
        with patch.object(runner.subprocess,'run',side_effect=execute) as launch:
            record,_=import_runner.run(args)
        launch.assert_called_once(); self.assertEqual(record['response'],response)
        with patch.object(runner.subprocess,'run',side_effect=subprocess.TimeoutExpired([],30)) as launch:
            record,_=import_runner.run(args)
        launch.assert_called_once(); self.assertEqual(record['outcome'],'uncertain')
        self.assertEqual(valid.read_bytes(),b'fixture')
        with self.assertRaises(SystemExit):
            self.helper_args(import_runner,['--robot','r',str(valid)])

    def test_history_reads_and_retry_do_not_execute(self):
        for extra in (['search','--robot','r'], ['get','--id','old'], ['retry','--operation-id','op']):
            with patch.object(runner.subprocess,'run',return_value=subprocess.CompletedProcess([],0,json.dumps({'api_version':1,'ok':True,'data':{}}),'')) as launch:
                record,_=history_runner.run(self.helper_args(history_runner,extra))
            launch.assert_called_once()
            self.assertNotIn('query',record['command']); self.assertNotIn('rerun',record['command'])
            self.assertIn(extra[0],record['command'])

    def test_rerun_retains_inspection_sql_limits_and_identity(self):
        history={'id':'old','sql':'SELECT 42','limits':{'rows':7,'bytes':2048}}
        result={'columns':[],'rows':[],'complete':True,'run_id':'new','snapshot_id':'now'}
        def execute(command, **kwargs):
            if 'get' in command: data=history
            else:
                self.assertIn('rerun',command)
                dispatch=[json.loads(p.read_text()) for p in (self.root/'evidence').glob('*-dispatch.json')]
                self.assertTrue(any(d.get('sql')=='SELECT 42' and d.get('source_history_id')=='old' for d in dispatch))
                data=result
            return subprocess.CompletedProcess(command,0,json.dumps({'api_version':1,'ok':True,'data':data}),'')
        with patch.object(runner.subprocess,'run',side_effect=execute) as launch:
            record,_=history_runner.run(self.helper_args(history_runner,['rerun','--id','old']))
        self.assertEqual(launch.call_count,2)
        self.assertEqual(record['request']['command'],'history')
        self.assertEqual(record['request']['max_rows'],7)
        self.assertEqual(record['sql'],'SELECT 42'); self.assertEqual(record['outcome'],'empty')

    def test_malformed_history_never_dispatches_rerun(self):
        for data in ({}, {'id':'old'}, {'id':'old','sql':'SELECT 1','limits':{'rows':0,'bytes':10}}):
            with patch.object(runner.subprocess,'run',return_value=subprocess.CompletedProcess([],0,json.dumps({'api_version':1,'ok':True,'data':data}),'')) as launch:
                record,_=history_runner.run(self.helper_args(history_runner,['rerun','--id','old']))
            launch.assert_called_once(); self.assertEqual(record['outcome'],'setup_error')
            self.assertIn('history_inspection',record)

    def test_history_save_failure_is_separate_from_query_outcome(self):
        data=dict(columns=[],rows=[],complete=True,run_id='new',snapshot_id='now')
        save=dict(saved=False,operation_id='retained',recovery_retained=True,error={'code':'write_failed'})
        for response,code,outcome in [
                ({'api_version':1,'ok':True,'data':data,'history_save':save},0,'empty'),
                ({'api_version':1,'ok':False,'error':{'code':'history_not_run','details':{'sql':'SELECT 1','history_save':save}}},1,'error')]:
            with patch.object(runner.subprocess,'run',return_value=subprocess.CompletedProcess([],code,json.dumps(response),'')) as launch:
                record,_=runner.run(self.options())
            launch.assert_called_once()
            self.assertEqual(record['outcome'],outcome); self.assertEqual(record['response'],response)

    def test_failed_durable_dispatch_prevents_execution(self):
        with patch.object(runner,'durable',side_effect=OSError('disk full')), patch.object(runner.subprocess,'run') as launch:
            with self.assertRaises(OSError): runner.run(self.options())
        launch.assert_not_called()


knowledge_runner = module('knowledge_runner', 'skills/hawk-scope/scripts/run_knowledge.py')

class KnowledgeRunner(unittest.TestCase):
    def test_changed_operation_input_is_retained_but_never_dispatched(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory); cli=root/'cli'; cli.touch()
            library=root/'library'; library.mkdir(); (library/'catalog.sqlite').touch()
            request=root/'request.json'; payload={'operation_id':'stable','note':{'claim':'original'}}
            request.write_text(json.dumps(payload))
            evidence=root/'evidence'
            args=knowledge_runner.parser().parse_args(['--cli',str(cli),'--library',str(library),'--evidence',str(evidence),'create','--request',str(request)])
            rejection=subprocess.CompletedProcess([],1,'{"api_version":1,"ok":false,"error":{"code":"invalid_arguments"}}','')
            with patch.object(knowledge_runner.subprocess,'run',return_value=rejection) as execute:
                original,first=knowledge_runner.run(args)
                self.assertEqual(original['outcome'],'rejected')
                knowledge_runner.run(args)  # Identical input may be reconciled/retried.
                self.assertEqual(execute.call_count,2)
                payload['note']['claim']='corrected'; request.write_text(json.dumps(payload))
                record,attempt=knowledge_runner.run(args)
                self.assertEqual(execute.call_count,2)
                self.assertFalse(record['dispatched'])
                self.assertEqual(record['outcome'],'rejected')
                self.assertIn('new operation_id',record['diagnostic'])
                self.assertEqual(json.loads((attempt/'request.json').read_text()),payload)
                self.assertEqual(json.loads((first/'request.json').read_text())['note']['claim'],'original')
                request.write_text((first/'request.json').read_text())
                knowledge_runner.run(args)  # A refused change cannot poison the original retry.
                self.assertEqual(execute.call_count,3)
                payload['operation_id']='corrected-operation'; request.write_text(json.dumps(payload))
                knowledge_runner.run(args)
                self.assertEqual(execute.call_count,4)

    def test_operation_binding_is_exclusive_and_unrelated_damage_is_isolated(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory); library=root/'library'; evidence=root/'evidence'; evidence.mkdir()
            request={'operation_id':'same','note':{'claim':'original'}}
            knowledge_runner.bind_operation(evidence,library,'create',request)
            knowledge_runner.bind_operation(evidence,library,'create',dict(request))
            with self.assertRaisesRegex(ValueError,'new operation_id'):
                knowledge_runner.bind_operation(evidence,library,'update',request)
            legacy=evidence/'legacy';legacy.mkdir()
            (legacy/'dispatch.json').write_text('{interrupted')
            knowledge_runner.bind_operation(evidence,library,'create',{'operation_id':'fresh','note':{}})
            knowledge_runner.bind_operation(evidence,root/'other-library','update',request)
            knowledge_runner.bind_operation(evidence,library,'update',{'operation_id':'typed','expected_revision':True})
            with self.assertRaisesRegex(ValueError,'new operation_id'):
                knowledge_runner.bind_operation(evidence,library,'update',{'operation_id':'typed','expected_revision':1})
            from concurrent.futures import ThreadPoolExecutor
            def bind(claim):
                try:
                    knowledge_runner.bind_operation(evidence,library,'create',{'operation_id':'race','note':{'claim':claim}})
                    return True
                except ValueError:
                    return False
            with ThreadPoolExecutor(max_workers=2) as pool:
                self.assertEqual(sum(pool.map(bind,['first','second'])),1)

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
