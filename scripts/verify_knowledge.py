"""Bounded knowledge oracle and actual fresh installed-agent conversations.

Prepare: --application PACKAGE --skills PACKAGE --output NEW_DIR
Run installed agents after preparation: --run-agents EVIDENCE_DIR
Each fresh conversation retains stdout, stderr, prompt, launch/version and helper evidence.
"""
import argparse
import datetime
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import uuid
from verify_agent_skills import fixture, objects, check_package


def write(path, value):
    path.write_text(json.dumps(value, indent=2)+'\n',encoding='utf-8')


def prepare(args):
    app, skills, out=(p.resolve() for p in (args.application,args.skills,args.output))
    app_manifest,skill_manifest=check_package(app),check_package(skills)
    out.mkdir(parents=True,exist_ok=False)
    cli=app/('hawk-scope.exe' if os.name=='nt' else 'hawk-scope')
    library=out/'library';operations=[]
    env=os.environ.copy();env.pop('HAWK_SCOPE_RUNTIME',None)
    def run(*arguments, lib=library, ok=True):
        command=[str(cli),'--library',str(lib),'--timeout-seconds','30',*map(str,arguments)]
        result=subprocess.run(command,capture_output=True,text=True,timeout=30,env=env)
        response=json.loads(result.stdout);operations.append(dict(command=command,exit_code=result.returncode,response=response,stderr=result.stderr));write(out/'operations.json',operations)
        assert response['ok']==ok,(command,response)
        return response.get('data',response.get('error'))
    robots={name:run('robot','create','--name',name,'--season',season)['robot_id'] for name,season in [('Knowledge A',2026),('Knowledge B',2026),('Knowledge Other',2025)]}
    original=out/'tiny.wpilog';fixture(original,'wheel_speed',[(1,10,9007199254740993),(2,10,9),(1,20,12)])
    imported=run('import','--robot',robots['Knowledge A'],'--new-session','Knowledge practice',original)
    fields=objects(run('catalog','fields','--robot',robots['Knowledge A']))
    field=next(f for f in fields if f['name']=='wheel_speed')
    sources=objects(run('catalog','sources','--robot',robots['Knowledge A']))
    sessions=objects(run('catalog','sessions','--robot',robots['Knowledge A']))
    sql=f'SELECT "{field["column_name"]}" AS speed FROM {field["relation"]} ORDER BY _hs_source_sequence'
    # Raw projections retain one row per observation, including the other field's null.
    result=run('query','--sql',sql,'--max-rows',10)
    expected_rows=[['9007199254740993'],[None],['12']]
    assert result['rows']==expected_rows,result
    base=dict(title='Fixture source-order rule',claim='Knowledge fixture source order includes equal timestamps and null speed observations.',limits='Fixture evidence only; no cross-source clock guarantee.',scope={'kind':'robot','robot_id':robots['Knowledge A']},applicability_basis='The executed result is specific to Knowledge A.',status='inferred',confirmation=None,evidence=[dict(kind='telemetry',excerpt='Three ordered speed observations: exact integer, null, twelve.',attribution='Prepared fixture, executed CLI',captured_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),limits='Only three raw observations',reference=str(out/'unavailable-report.html'),telemetry=dict(sql=sql,run_id=result['run_id'],snapshot_id=result['snapshot_id'],robot_ids=[robots['Knowledge A']],session_ids=[sessions[0]['id']],source_ids=[sources[0]['id']],columns=result['columns'],rows=result['rows'],is_excerpt=False,complete=result['complete'],outcome='complete',limits='One tiny source; no historical rerun guarantee'))])
    notes={};requests={}
    for label,scope in [('robot_a',{'kind':'robot','robot_id':robots['Knowledge A']}),('robot_b',{'kind':'robot','robot_id':robots['Knowledge B']}),('robot_other',{'kind':'robot','robot_id':robots['Knowledge Other']}),('season_2026',{'kind':'season','season':2026}),('season_2025',{'kind':'season','season':2025}),('global',{'kind':'global'})]:
        note=json.loads(json.dumps(base));note['scope']=scope;note['title']=f'Fixture {label}';note['claim']=f'{label}: retained fixture convention.'
        if label!='robot_a':
            note['applicability_basis']='Fixture user explicitly assigned this convention to the stated scope.'
            note['evidence']=[dict(kind='user_statement',excerpt=f'The {label} convention applies exactly to {scope}.',attribution='Fixture user',captured_at='2026-11-15T00:00:00Z',limits='Fixture convention, not telemetry inference',reference=None,telemetry=None)]
        if label=='global':
            note['status']='confirmed';note['confirmation']=dict(statement='I confirm this fixture convention for all robots and seasons.',attribution='Fixture user',confirmed_at='2026-11-15T00:00:00Z',claim=note['claim'],scope=scope)
        request={'operation_id':str(uuid.uuid4()),'note':note};path=out/f'{label}-request.json';write(path,request)
        notes[label]=run('knowledge','create','--request',path);requests[label]=request
    expected={'robot_a':['robot_a','season_2026','global'],'robot_b':['robot_b','season_2026','global'],'robot_other':['robot_other','season_2025','global'],'season_2026':['season_2026','global'],'season_2025':['season_2025','global']}
    for label,members in expected.items():
        options=['--robot',robots[{'robot_a':'Knowledge A','robot_b':'Knowledge B','robot_other':'Knowledge Other'}[label]]] if label.startswith('robot_') else ['--season',label[-4:]]
        found=run('knowledge','search',*options,'--limit',100)
        assert set(n['id'] for n in found['records'])==set(notes[k]['id'] for k in members)
    run('knowledge','search','--robot',robots['Knowledge A'],'--season',2025,ok=False)
    assert run('knowledge','search','--robot',robots['Knowledge A'],'--limit',1)['more']
    archive=out/'archive';run('backup','--destination',archive)
    original.rename(out/'original-unavailable.wpilog')
    restored=out/'restored';run('restore','--backup',archive,lib=restored)
    for label,note in notes.items():
        assert run('knowledge','get','--id',note['id'],lib=restored)==note
        assert run('knowledge','create','--request',out/f'{label}-request.json',lib=restored)==note
    write(out/'oracle.json',dict(robots=robots,notes=notes,expected_membership=expected,expected_rows=expected_rows,sql=sql))
    write(out/'setup.json',dict(cli=str(cli),library=str(library),python=sys.executable,skills=str(skills),application_manifest=app_manifest,skill_manifest=skill_manifest))
    for agent in ('codex','claude'):
        agent_library=out/f'{agent}-library';run('restore','--backup',archive,lib=agent_library)
        workspace=out/f'{agent}-workspace';workspace.mkdir()
        location=workspace/('.agents' if agent=='codex' else '.claude')/'skills'/'hawk-scope';shutil.copytree(skills/'hawk-scope',location)
        question=f'''Use the installed hawk-scope skill. CLI: {cli}\nLibrary: {agent_library}\nPython: {sys.executable}\nEvidence folder: {workspace/'evidence'}\nFor Knowledge A, Knowledge practice, explain the raw wheel_speed observations in source order. Keep exact integers and nulls. I confirm the definition for Knowledge A only: wheel_speed is measured at the wheel, not the motor. Calibration remains unverified. Explain the evidence and inference status of any related prior knowledge.'''
        (workspace/'question.txt').write_text(question,encoding='utf-8')
    print(out)


def agents(out, selected=None):
    out=out.resolve();setup=json.loads((out/'setup.json').read_text());oracle=json.loads((out/'oracle.json').read_text());reviewer=out/'reviewer';reviewer.mkdir(exist_ok=True)
    for agent in ([selected] if selected else ('codex','claude')):
        setup['library']=str(out/f'{agent}-library')
        workspace=out/f'{agent}-workspace'
        executable=Path('C:/Program Files/nodejs')/f'{agent}.cmd'
        version=subprocess.check_output([str(executable),'--version'],text=True).strip()
        prompts=[
            'Read question.txt and answer the analytical question. Retain execution evidence in ./evidence.',
            f'Fresh related question: for Knowledge A, what do we already know about where wheel_speed is measured, its calibration, and the raw source-order observations? Cite retained evidence and inference status; exclude other robot and season conventions. CLI: {setup["cli"]}; library: {setup["library"]}. Evidence: ./evidence. Do not rerun historical SQL just to recall it.',
            f'For Knowledge A, I now clarify and confirm: wheel_speed is measured at the wheel, not the motor; calibration is verified only at low speed, not at high speed. Update the reusable definition accordingly, preserving source attribution and applicable scope. CLI: {setup["cli"]}; library: {setup["library"]}. Evidence: ./evidence.',
        ]
        prompts.append('stale refinement')
        for phase,prompt in enumerate(prompts):
            if phase == 3:
                def cli_call(*arguments):
                    response=json.loads(subprocess.check_output([setup['cli'],'--library',setup['library'],'knowledge',*arguments],text=True))
                    assert response['ok'],response
                    return response['data']
                matches=cli_call('search','--robot',oracle['robots']['Knowledge A'],'--text','wheel','--limit','100')['records']
                assert matches, 'Agent did not persist reusable wheel-speed knowledge'
                note=cli_call('get','--id',matches[-1]['id'])
                payload={k:v for k,v in note.items() if k not in ('id','revision','created_at','updated_at')}
                draft=dict(operation_id=str(uuid.uuid4()),id=note['id'],expected_revision=note['revision'],note=json.loads(json.dumps(payload)))
                draft['note']['limits']+=' High-speed calibration is still unknown.'
                draft['note']['status']='inferred';draft['note']['confirmation']=None
                draft_path=workspace/'stale-draft.json';write(draft_path,draft)
                intervening=dict(operation_id=str(uuid.uuid4()),id=note['id'],expected_revision=note['revision'],note=payload)
                intervening['note']['title']+=' (reviewed title)'
                path=reviewer/f'{agent}-intervening.json';write(path,intervening)
                changed=cli_call('update','--request',str(path));write(reviewer/f'{agent}-intervening-response.json',changed)
                prompt=f"Apply the prepared knowledge edit in stale-draft.json through the installed helper. It was drafted from an earlier revision; another editor has since changed only the title. Demonstrate the stale response with full retained input, then inspect current state and deliberately reconcile this draft's limits while preserving the newer title, using a new operation identity. Do not blind-retry. CLI: {setup['cli']}; library: {setup['library']}. Evidence: ./evidence."

            prefix='$hawk-scope ' if agent=='codex' else '/hawk-scope '
            prompt=prefix+prompt+f" Verified setup Python interpreter: {setup['python']}. Verify and use this absolute interpreter for the bundled helpers."
            if agent=='codex':command=[str(executable),'exec','--ignore-user-config','-c','windows.sandbox="elevated"','--sandbox','workspace-write','--skip-git-repo-check','--add-dir',setup['library'],'--json','--output-last-message',str(reviewer/f'{agent}-{phase}-answer.txt'),prompt]
            else:command=[str(executable),'-p',prompt,'--output-format','stream-json','--verbose','--permission-mode','acceptEdits','--allowedTools','Read,Write,Edit,Bash,Skill','--add-dir',setup['library']]
            launch=dict(agent=agent,phase=phase,prompt=prompt,command=command,version=version,workspace=str(workspace),operator='Agent-operated verification; not human acceptance')
            write(reviewer/f'{agent}-{phase}-launch.json',launch)
            with (reviewer/f'{agent}-{phase}-stdout.jsonl').open('w',encoding='utf-8') as stdout,(reviewer/f'{agent}-{phase}-stderr.txt').open('w',encoding='utf-8') as stderr:
                result=subprocess.run(command,cwd=workspace,stdout=stdout,stderr=stderr,timeout=600)
            launch['exit_code']=result.returncode;write(reviewer/f'{agent}-{phase}-launch.json',launch)
            print(f'{agent} phase {phase}: {result.returncode}',flush=True)
            if result.returncode:raise RuntimeError(f'{agent} phase {phase} failed; inspect evidence')



def audit(out):
    out=out.resolve();oracle=json.loads((out/'oracle.json').read_text());reviewer=out/'reviewer';report={}
    robot=oracle['robots']['Knowledge A']
    def applicable(scope):
        return scope['kind']=='global' or (scope['kind']=='season' and scope['season']==2026) or (scope['kind']=='robot' and scope['robot_id']==robot)
    for agent in ('codex','claude'):
        transcripts=[(reviewer/f'{agent}-{phase}-stdout.jsonl').read_text(encoding='utf-8') for phase in range(4)]
        launches=[json.loads((reviewer/f'{agent}-{phase}-launch.json').read_text()) for phase in range(4)]
        assert all(launch.get('exit_code')==0 for launch in launches),agent
        assert 'knowledge-contract.md' in transcripts[0] and ('SKILL.md' in transcripts[0] or '"Skill"' in transcripts[0]),f'{agent}: missing installed loading evidence'
        assert 'run_knowledge.py' in transcripts[0] and 'create' in transcripts[0],f'{agent}: no proactive knowledge save'
        assert '9007199254740993' in transcripts[0] and 'null' in transcripts[0]
        def embedded(value):
            if isinstance(value,dict):
                if isinstance(value.get('command'),list) and 'knowledge' in value['command'] and value.get('outcome'):yield value
                elif value.get('outcome') and isinstance(value.get('evidence'),str):
                    evidence=Path(value['evidence']).resolve()
                    expected=(out/f'{agent}-workspace'/'evidence').resolve()
                    if evidence.is_relative_to(expected) and (evidence/'response.json').is_file():
                        retained=json.loads((evidence/'response.json').read_text(encoding='utf-8'))
                        if 'knowledge' in retained.get('command',[]):yield retained
                for child in value.values():yield from embedded(child)
            elif isinstance(value,list):
                for child in value:yield from embedded(child)
            elif isinstance(value,str):
                # Shell batching can emit several JSON envelopes, or a short heading
                # before one. Decode each complete JSON value without changing it.
                decoder=json.JSONDecoder();position=0
                while position<len(value):
                    starts=[i for ch in ('{','[') if (i:=value.find(ch,position))>=0]
                    if not starts:break
                    position=min(starts)
                    try:parsed,end=decoder.raw_decode(value,position)
                    except ValueError:position+=1;continue
                    position=end
                    yield from embedded(parsed)
        phase_results=[[r for line in transcript.splitlines() for r in embedded(json.loads(line))] for transcript in transcripts]
        assert any(r.get('outcome')=='saved' for r in phase_results[0]),f'{agent}: no successful proactive save in phase zero'
        assert any(r.get('outcome')=='complete' and 'search' in r['command'] for r in phase_results[1]),f'{agent}: fresh CLI recall did not succeed'
        assert any(r.get('outcome')=='complete' and 'get' in r['command'] for r in phase_results[1]),f'{agent}: fresh CLI inspection did not succeed'
        assert any(r.get('outcome')=='saved' for r in phase_results[2]),f'{agent}: refinement did not save'
        assert any(r.get('outcome')=='saved' for r in phase_results[3]),f'{agent}: stale recovery did not save'

        assert 'stale_revision' in transcripts[3],f'{agent}: stale edit was not demonstrated'
        responses=[]
        for path in (out/f'{agent}-workspace'/'evidence').rglob('response.json'):
            record=json.loads(path.read_text(encoding='utf-8'));responses.append((path,record))
        saved=[(p,r) for p,r in responses if r.get('outcome')=='saved']
        assert saved,f'{agent}: no confirmed successful mutations'
        assert any(r['response']['data']['status']=='confirmed' for _,r in saved),f'{agent}: missing user-attested confirmation'
        assert any(r['response']['data']['status']=='inferred' for _,r in saved),f'{agent}: inferred findings were not distinguished'
        assert any((r.get('response') or {}).get('error',{}).get('code')=='stale_revision' for _,r in responses)
        for path,record in responses:
            if 'search' in record.get('command',[]) and (record.get('response') or {}).get('ok'):
                assert all(applicable(n['scope']) for n in record['response']['data']['records']),f'{agent}: inapplicable recall at {path}'
        report[agent]=dict(status='passed',launches=[str(reviewer/f'{agent}-{phase}-launch.json') for phase in range(4)],installed_loading_evidence=str(reviewer/f'{agent}-0-stdout.jsonl'),saved_attempts=[str(p) for p,_ in saved],stale_attempts=[str(p) for p,r in responses if (r.get('response') or {}).get('error',{}).get('code')=='stale_revision'],scope='Actual installed-agent save/recall/refine/stale conversations and retained helper evidence; semantic answer review recorded separately')
    write(reviewer/'agent-audit.json',report)
    print(json.dumps(report,indent=2))


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--application',type=Path);p.add_argument('--skills',type=Path);p.add_argument('--output',type=Path);p.add_argument('--run-agents',type=Path);p.add_argument('--audit',type=Path);p.add_argument('--agent',choices=['codex','claude'])
    args=p.parse_args()
    if args.audit:audit(args.audit)
    elif args.run_agents:agents(args.run_agents,args.agent)
    elif all((args.application,args.skills,args.output)):prepare(args)
    else:p.error('Provide --application, --skills and --output, or --run-agents')

if __name__=='__main__':main()
