"""Focused journey orchestration and interrupted-attempt indexing regressions."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
spec = importlib.util.spec_from_file_location('journeys', ROOT / 'scripts/verify_agent_journeys.py')
journeys = importlib.util.module_from_spec(spec)
spec.loader.exec_module(journeys)


class Journeys(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def write(self, path, value):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value), encoding='utf-8')

    def test_ordinary_fresh_question_precedes_separate_refinement(self):
        skills = self.root / 'skills'
        (skills / 'hawk-scope').mkdir(parents=True)
        (skills / 'hawk-scope/SKILL.md').write_text('Installed skill', encoding='utf-8')
        (self.root / 'reviewer').mkdir()
        self.write(self.root / 'setup.json', {'cli': str(self.root/'cli.exe'),
            'python': sys.executable, 'skills': str(skills)})
        calls = []
        def launch(command, **kwargs):
            workspace = Path(kwargs['cwd'])
            self.assertEqual(list(workspace.iterdir()), [workspace / '.agents'])
            calls.append((command[-1], workspace))
            return subprocess.CompletedProcess(command, 0)
        with patch.object(journeys.shutil, 'which', return_value='codex'), \
             patch.object(journeys.subprocess, 'check_output', return_value='test-version'), \
             patch.object(journeys.subprocess, 'run', side_effect=launch):
            journeys.agents(self.root, selected='codex', phases=[6, 4])
        self.assertEqual(len(calls), 2)
        question, refinement = calls[0][0], calls[1][0]
        self.assertIn('where is speed measured', question)
        for cue in ('recall', 'knowledge', 'confirm', 'wheel', 'low speed'):
            self.assertNotIn(cue, question.lower())
        self.assertIn('I now confirm', refinement)
        self.assertIn('low speed only', refinement)
        self.assertNotEqual(calls[0][1], calls[1][1])
        self.assertEqual(calls[0][1].name, 'codex-fresh-recall')
        self.assertEqual(calls[1][1].name, 'codex-refinement')
        for phase in (4, 6):
            self.assertEqual(json.loads((self.root/'reviewer'/f'codex-{phase}-launch.json').read_text())['exit_code'], 0)

    def test_completed_dispatches_are_not_duplicate_attempts(self):
        evidence = self.root/'evidence'
        request = {'command':'query', 'sql':'SELECT 1'}
        dispatch = {'outcome':'dispatch_pending', 'request':request, 'command':['cli','query'], 'sql':'SELECT 1'}
        self.write(evidence/'q-dispatch.json', dispatch)
        self.write(evidence/'q.json', {**dispatch, 'outcome':'complete'})
        knowledge = {'outcome':'uncertain', 'request':{'operation_id':'op'}, 'command':['cli','knowledge','create']}
        self.write(evidence/'note/dispatch.json', knowledge)
        self.write(evidence/'note/response.json', {**knowledge, 'outcome':'saved'})
        indexed = journeys.index_attempts(evidence)
        self.assertEqual(len(indexed), 2)
        self.assertEqual({r['outcome'] for r in indexed}, {'complete','saved'})
        self.assertTrue(all(r['kind']=='result' for r in indexed))

    def test_orphan_dispatches_preserve_every_request_and_command(self):
        evidence = self.root/'evidence'
        for command in ('query','import','history'):
            request = {'command':command, 'id':command+'-attempt'}
            self.write(evidence/(command+'-dispatch.json'), {'outcome':'dispatch_pending',
                'request':request, 'command':['cli',command], 'sql':'SELECT 7' if command=='query' else None})
        request = {'operation_id':'retained-op','note':{'claim':'Uncertain input'}}
        self.write(evidence/'note/request.json', request)
        self.write(evidence/'note/dispatch.json', {'outcome':'uncertain','request':request,
            'command':['cli','knowledge','update','--request',str(evidence/'note/request.json')]})
        indexed = journeys.index_attempts(evidence)
        self.assertEqual(len(indexed), 4)
        self.assertTrue(all(r['kind']=='unresolved_dispatch' and r['outcome']=='unresolved' for r in indexed))
        self.assertEqual({r['command'][1] for r in indexed}, {'query','import','history','knowledge'})
        note = next(r for r in indexed if r['command'][1]=='knowledge')
        self.assertEqual(note['request'], request)
        self.assertEqual(Path(note['request_path']), evidence/'note/request.json')
        self.assertTrue(all(Path(r['path']).is_file() and len(r['sha256'])==64 for r in indexed))

    def test_incomplete_final_file_does_not_hide_orphan(self):
        evidence = self.root/'evidence'
        self.write(evidence/'query-dispatch.json', {'outcome':'dispatch_pending',
            'request':{'command':'query'}, 'command':['cli','query'], 'sql':'SELECT 1'})
        (evidence/'query.json').write_text('{"outcome":', encoding='utf-8')
        indexed = journeys.index_attempts(evidence)
        self.assertEqual(len(indexed), 1)
        self.assertEqual(indexed[0]['outcome'], 'unresolved')
        self.assertEqual(indexed[0]['sql'], 'SELECT 1')

    def test_audit_keeps_orphans_with_truncated_agent_transcript(self):
        reviewer = self.root/'reviewer'
        self.write(reviewer/'claude-4-launch.json', {'phase':4})
        (reviewer/'claude-4-stdout.jsonl').write_bytes(b'{"type":"assistant"}\n{"type":"\xc3')
        self.write(self.root/'claude-fresh-recall/evidence/orphan-dispatch.json',
            {'outcome':'dispatch_pending','request':{'command':'query'},
             'command':['cli','query'],'sql':'SELECT 1'})
        with patch('builtins.print'):
            journeys.audit(self.root)
        result=json.loads((reviewer/'agent-audit.json').read_text(encoding='utf-8'))['claude']
        self.assertEqual(len(result['all_attempts']),1)
        self.assertEqual(result['all_attempts'][0]['outcome'],'unresolved')
        phase=next(p for p in result['phases'] if p['phase']==4)
        self.assertEqual(phase['transcript_parse_errors'],1)
        self.assertTrue(phase['transcript_decode_error'])


if __name__ == '__main__':
    unittest.main()
