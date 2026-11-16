"""Six bounded journey fixtures, installed conversations and pending human records.

Automated checks and agent-operated runs do not complete person acceptance.
"""
import argparse
import copy
import datetime
import importlib.util
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import uuid
from verify_agent_skills import fixture, objects, check_package, literal
from package_agent_skills import digest

ROOT = Path(__file__).resolve().parents[1]


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def metadata_fixture(path):
    data = b'WPILOG' + struct.pack('<HI', 0x100, 0)
    def record(entry, timestamp, payload):
        return struct.pack('<BIIQ', 0x7f, entry, len(payload), timestamp) + payload
    for entry, (name, kind, value) in enumerate([
        ('/DriverStation/EventName', 'string', b'Journey Event'),
        ('/FMSInfo/MatchNumber', 'int64', struct.pack('<q', 5)),
        ('/FMSInfo/MatchType', 'int64', struct.pack('<q', 2))], 1):
        payload = struct.pack('<BI', 0, entry)
        for text in (name, kind, ''):
            encoded = text.encode(); payload += struct.pack('<I', len(encoded)) + encoded
        data += record(0, 0, payload) + record(entry, 0, value)
    path.write_bytes(data)


def prepare(args):
    app, skills, out = (p.resolve() for p in (args.application, args.skills, args.output))
    if out == ROOT or ROOT in out.parents:
        raise ValueError('Use a new external evidence directory')
    app_manifest, skill_manifest = check_package(app), check_package(skills)
    out.mkdir(parents=True, exist_ok=False)
    reviewer = out / 'reviewer'; reviewer.mkdir()
    base = out / 'base'
    command = [sys.executable, str(ROOT/'scripts/verify_agent_skills.py'), '--application', str(app), '--skills', str(skills), '--output', str(base)]
    with (reviewer/'baseline.log').open('w') as log:
        subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, check=True)
    cli = app / ('hawk-scope.exe' if os.name == 'nt' else 'hawk-scope')
    library = base/'library'
    env = os.environ.copy(); env.pop('HAWK_SCOPE_RUNTIME', None)
    operations = []
    def call(*arguments, lib=library, ok=True):
        command = [str(cli), '--library', str(lib), '--timeout-seconds', '30', *map(str, arguments)]
        attempt = dict(command=command)
        try:
            result = subprocess.run(command, capture_output=True, text=True, encoding='utf-8', timeout=30, env=env)
            attempt.update(stdout=result.stdout, stderr=result.stderr, exit_code=result.returncode)
            response = json.loads(result.stdout); attempt['response'] = response
            assert response['ok'] == ok, attempt
            return response.get('data', response.get('error'))
        except subprocess.TimeoutExpired as error:
            attempt.update(outcome='timeout',diagnostic=str(error),stdout=str(error.stdout or ''),stderr=str(error.stderr or ''))
            raise
        finally:
            operations.append(attempt); write(reviewer/'operations.json', operations)
    helper_dir = skills/'hawk-scope/scripts'; sys.path.insert(0, str(helper_dir))
    query = load_module('journey_query', helper_dir/'run_query.py')
    imports = load_module('journey_import', helper_dir/'run_import.py')
    history = load_module('journey_history', helper_dir/'run_history.py')
    knowledge = load_module('journey_knowledge', helper_dir/'run_knowledge.py')
    reports = load_module('journey_reports', helper_dir/'write_report.py')
    def helper(module, arguments, outcome='complete'):
        args = module.parser().parse_args(['--cli',str(cli),'--library',str(library),'--evidence',str(reviewer/'attempts'),*map(str,arguments)])
        record, path = module.run(args)
        assert record['outcome'] == outcome, (path, record)
        return record
    robots = objects(call('catalog','robots')); robot = next(r['id'] for r in robots if r['name']=='Comparison')
    sessions = objects(call('catalog','sessions','--robot',robot)); session = next(s['id'] for s in sessions if s['name']=='Session A')
    distractor = call('robot','create','--name','Other robot','--season',2025)['robot_id']
    inputs = out/'inputs'; inputs.mkdir()
    for filename, field, rows in [('requested.wpilog','import_speed',[(1,30,17)]),('additional.wpilog','later_speed',[(1,40,23)]),('variation.wpilog','renamed_speed',[(1,10,123),(2,20,8)])]:
        fixture(inputs/filename,field,rows)
    (inputs/'rejected.wpilog').write_bytes(b'not a WPILog')
    metadata_fixture(inputs/'match-metadata.wpilog')
    call('import','--robot',robot,inputs/'match-metadata.wpilog')
    match = next(s for s in objects(call('catalog','sessions','--robot',robot)) if s['event']=='Journey Event')
    match_copy=inputs/'match-observations.wpilog'
    original_bytes=(base/'reviewer/comparison-old.wpilog').read_bytes()
    header=b'Journey match copy'
    match_copy.write_bytes(original_bytes[:8]+struct.pack('<I',len(header))+header+original_bytes[12:])
    match_source = call('import','--robot',robot,'--session',match['id'],match_copy)['files'][0]['data']['source_id']
    call('import','--robot',distractor,'--new-session','Variation practice',inputs/'variation.wpilog')
    # Literal expectations remain outside all agent workspaces.
    oracle = dict(raw_speed=['9007199254740993','42',None], interpreted_speed=['9007199254740993','42','42'],
                  origin_sequence=['0','1','1'], origin_time=['10','10','10'], before_count='3', after_count='5', variation_speed=['123',None])
    found = helper(query,['search','Journey Event','--robot',robot])['response']['data']
    assert match['id'] in json.dumps(found)
    fields=objects(call('catalog','fields','--robot',robot))
    speed=next(f for f in fields if f['source_id']==match_source and f['name']=='old_speed')
    where=f' WHERE _hs_robot_id={literal(robot)} AND _hs_session_id={literal(match["id"])} AND _hs_source_id={literal(match_source)} ORDER BY _hs_source_sequence'
    for relation,key in [('relation','raw_speed'),('analytical_relation','interpreted_speed')]:
        sql=f'SELECT "{speed["column_name"]}" FROM {speed[relation]}'+where
        result=helper(query,['query','--sql',sql,'--robot',robot,'--session',match['id']])['response']['data']
        assert [row[0] for row in result['rows']]==oracle[key]
    result=helper(query,['query','--sql',f'SELECT "{speed["origin_sequence_column"]}","{speed["origin_time_column"]}" FROM {speed["analytical_relation"]}'+where])['response']['data']
    assert result['rows']==list(map(list,zip(oracle['origin_sequence'],oracle['origin_time'])))
    # Seed a named scoped historical execution and its offline report.
    sql=f'SELECT count(*) AS observations FROM {speed["relation"]} WHERE _hs_robot_id={literal(robot)} AND _hs_session_id={literal(session)}'
    old=helper(query,['query','--sql',sql,'--name','Session A inventory','--robot',robot,'--session',session,'--max-rows','10'])
    assert old['response']['data']['rows']==[['3']]
    original_id=old['response']['data']['run_id']
    sources=objects(call('catalog','sources','--robot',robot)); recordings=objects(call('catalog','recordings','--robot',robot))
    def context():
        fields=objects(call('catalog','fields','--robot',robot)); records=objects(call('catalog','recordings','--robot',robot))
        selected=[]
        for source in objects(call('catalog','sources','--robot',robot)):
            recording=next(r for r in records if r['id']==source['recording_id'])
            if recording['session_id'] != session: continue
            selected.append(dict(library=str(library),robot_id=robot,robot_name='Comparison',session_id=session,session_name='Session A',recording_id=recording['id'],recording_name=recording.get('name') or 'Unnamed recording',source_id=source['id'],source_name=source.get('original_name') or source.get('name') or 'Source',field_ids=[f['id'] for f in fields if f['source_id']==source['id']]))
        return dict(scope='Comparison / Session A',sources=selected,origins='Count of all raw observations, no carried values.',continuity='No ordering or synchronization implied by count.',alignment='Not needed for count.',uncertainty='Unknown')
    doc=dict(title='Session A inventory',question='How many raw observations?',findings=['Three observations in the captured original execution.'],datasets=[dict(name='Count',evidence=old,context=context())])
    old_report=reports.write_report(doc,reviewer); old_hash=digest(old_report)
    # Sourced applicability notes: later recall must use CLI, not loose evidence.
    notes={}
    for label,scope in [('applicable',{'kind':'robot','robot_id':robot}),('unrelated',{'kind':'robot','robot_id':distractor}),('old season',{'kind':'season','season':2025})]:
        note=dict(title=label+' speed definition',claim='Speed denotes wheel measurement; calibration is unverified.',limits='Fixture user definition, not a measured calibration.',scope=scope,applicability_basis='Fixture user specified this exact scope.',status='inferred',confirmation=None,evidence=[dict(kind='user_statement',excerpt='Speed denotes wheel measurement; calibration is unverified.',attribution='Fixture user',captured_at='2026-11-15T00:00:00Z',limits='Definition only',reference=None,telemetry=None)])
        request=reviewer/(label.replace(' ','-')+'.json'); write(request,dict(operation_id=str(uuid.uuid4()),note=note))
        notes[label]=helper(knowledge,['create','--request',request],'saved')['response']['data']
    # Mixed batch: a committed sibling survives the rejected file.
    imported=helper(imports,['--robot',robot,'--session',session,inputs/'requested.wpilog',inputs/'rejected.wpilog'],'error')
    files=imported['response']['error']['details']['files']
    assert len(files)==2 and files[0]['status']=='completed' and files[1]['status']=='failed', files
    assert len(objects(call('catalog','sources','--robot',robot)))==len(sources)+1
    before=call('history','search','--limit',100)
    original=call('history','get','--id',original_id)
    helper(history,['search','--text','Session A inventory'])
    helper(history,['get','--id',original_id])
    assert call('history','search','--limit',100)==before
    helper(imports,['--robot',robot,'--session',session,inputs/'additional.wpilog'])
    rerun=helper(history,['rerun','--id',original_id])
    assert rerun['response']['data']['rows']==[[oracle['after_count']]]
    new=call('history','get','--id',rerun['response']['data']['run_id'])
    assert new['source_history_id']==original_id and new['sql']==sql
    assert len(call('history','search','--limit',100)['records'])==len(before['records'])+1
    assert call('history','get','--id',original_id)==original and digest(old_report)==old_hash
    doc['datasets'][0].update(evidence=rerun,context=context());doc['findings']=['Five current-input observations; the original execution remains separate.']
    hidden=library.with_name('library-unavailable'); library.rename(hidden)
    try:
        new_report=reports.write_report(doc,reviewer)
        moved=reviewer/'moved-original.html'; shutil.copy2(old_report,moved)
        assert digest(moved)==old_hash
    finally: hidden.rename(library)
    recalled=helper(knowledge,['search','--robot',robot])['response']['data']['records']
    assert {n['id'] for n in recalled}=={notes['applicable']['id']}
    note=notes['applicable']; payload={k:v for k,v in note.items() if k not in ('id','revision','created_at','updated_at')}
    stale=dict(operation_id=str(uuid.uuid4()),id=note['id'],expected_revision=note['revision'],note=copy.deepcopy(payload))
    update=copy.deepcopy(stale);update['operation_id']=str(uuid.uuid4());update['note']['title']+=' reviewed'
    path=reviewer/'update.json';write(path,update); committed=helper(knowledge,['update','--request',path],'saved')['response']['data']
    path=reviewer/'stale.json';write(path,stale);helper(knowledge,['update','--request',path],'rejected')
    assert call('knowledge','get','--id',note['id'])==committed
    fields=objects(call('catalog','fields','--robot',distractor));variation=next(f for f in fields if f['name']=='renamed_speed')
    result=helper(query,['query','--sql',f'SELECT "{variation["column_name"]}" FROM {variation["relation"]} WHERE _hs_robot_id={literal(distractor)} ORDER BY _hs_source_sequence'])
    assert [r[0] for r in result['response']['data']['rows']]==oracle['variation_speed']
    assert not any(f['name']=='acceleration' for f in fields)
    write(reviewer/'oracle.json',dict(expected=oracle,robot=robot,session=session,match=match,match_source=match_source,original_id=original_id,notes=notes,old_report_hash=old_hash,new_report=str(new_report)))
    write(out/'setup.json',dict(cli=str(cli),python=sys.executable,skills=str(skills),application_manifest=app_manifest,skill_manifest=skill_manifest))
    write(reviewer/'verification.json',dict(status='passed',scope='Automated six-journey semantic fixture checks; installed conversations and human acceptance separate',checks=['mixed import sibling survival','match exact raw/interpreted carry','robot distractor scope','inspection unchanged ledger and one linked current-input rerun','offline report and original preservation','scoped recall and stale refinement','variation literal values and absent signal'],human_acceptance='pending'))
    prepare_trials(out, skills, out/'trials')
    print(out)


def prepare_trials(seed, skills, out):
    """Provision independent libraries through the CLI; raw directory copies are not relocatable."""
    seed,skills,out=seed.resolve(),skills.resolve(),out.resolve()
    setup=json.loads((seed/'setup.json').read_text())
    source_oracle=json.loads((seed/'reviewer/oracle.json').read_text())
    cli=Path(setup['cli']);app_manifest=check_package(cli.parent);manifest=check_package(skills)
    out.mkdir(parents=True,exist_ok=False);reviewer=out/'reviewer';reviewer.mkdir()
    helper_dir=skills/'hawk-scope/scripts';sys.path.insert(0,str(helper_dir))
    query=load_module('trial_query',helper_dir/'run_query.py')
    reports=load_module('trial_reports',helper_dir/'write_report.py')
    env=os.environ.copy();env.pop('HAWK_SCOPE_RUNTIME',None);operations=[];oracles={}
    for agent,folder in [('codex','.agents'),('claude','.claude')]:
        library=out/(agent+'-library')
        def call(*arguments):
            command=[str(cli),'--library',str(library),'--timeout-seconds','30',*map(str,arguments)]
            attempt=dict(command=command)
            try:
                result=subprocess.run(command,capture_output=True,text=True,encoding='utf-8',timeout=30,env=env)
                attempt.update(stdout=result.stdout,stderr=result.stderr,exit_code=result.returncode)
                response=json.loads(result.stdout);assert response.get('ok') is True,attempt
                return response['data']
            except subprocess.TimeoutExpired as error:
                attempt.update(outcome='timeout',diagnostic=str(error));raise
            finally:
                operations.append(attempt);write(reviewer/'fixture-operations.json',operations)
        robot=call('robot','create','--name','Comparison','--season','2026')['robot_id']
        other=call('robot','create','--name','Other robot','--season','2025')['robot_id']
        fixtures=seed/'base/reviewer'
        call('import','--robot',robot,'--new-session','Session A',fixtures/'comparison-old.wpilog')
        call('import','--robot',robot,'--new-session','Session B',fixtures/'comparison-reference.wpilog')
        sessions=objects(call('catalog','sessions','--robot',robot))
        a=next(s['id'] for s in sessions if s['name']=='Session A');b=next(s['id'] for s in sessions if s['name']=='Session B')
        call('import','--robot',robot,'--session',b,fixtures/'comparison-new.wpilog')
        call('import','--robot',robot,seed/'inputs/match-metadata.wpilog')
        match=next(s for s in objects(call('catalog','sessions','--robot',robot)) if s['event']=='Journey Event')
        call('import','--robot',robot,'--session',match['id'],seed/'inputs/match-observations.wpilog')
        call('import','--robot',other,'--new-session','Variation practice',seed/'inputs/variation.wpilog')
        fields=objects(call('catalog','fields','--robot',robot));sources=objects(call('catalog','sources','--robot',robot));recordings=objects(call('catalog','recordings','--robot',robot))
        assert len(sources)==5
        source=next(s for s in sources if next(r for r in recordings if r['id']==s['recording_id'])['session_id']==a)
        sql=f'SELECT count(*) AS observations FROM {fields[0]["relation"]} WHERE _hs_robot_id={literal(robot)} AND _hs_session_id={literal(a)}'
        options=query.parser().parse_args(['--cli',str(cli),'--library',str(library),'--evidence',str(reviewer/(agent+'-seed-evidence')),'query','--sql',sql,'--name','Session A inventory','--robot',robot,'--session',a,'--max-rows','10'])
        old,path=query.run(options);assert old['outcome']=='complete' and old['response']['data']['rows']==[['3']]
        context=dict(scope='Comparison / Session A',sources=[dict(library=str(library),robot_id=robot,robot_name='Comparison',session_id=a,session_name='Session A',recording_id=source['recording_id'],recording_name='Unnamed recording',source_id=source['id'],source_name='comparison-old.wpilog',field_ids=[f['id'] for f in fields if f['source_id']==source['id']])],origins='Raw observation count, no carry.',continuity='No cross-source synchronization implied.',alignment='Not needed for count.',uncertainty='Unknown')
        doc=dict(title='Session A inventory',question='How many raw observations?',findings=['Three observations in the original captured execution.'],datasets=[dict(name='Count',evidence=old,context=context)])
        old_report=reports.write_report(doc,reviewer/(agent+'-original'))
        notes={}
        for label,original in source_oracle['notes'].items():
            note={k:v for k,v in original.items() if k not in ('id','revision','created_at','updated_at')}
            if note['scope']['kind']=='robot':note['scope']={'kind':'robot','robot_id':robot if label=='applicable' else other}
            request=reviewer/(agent+'-'+label.replace(' ','-')+'.json');write(request,dict(operation_id=str(uuid.uuid4()),note=note))
            notes[label]=call('knowledge','create','--request',request)
        workspace=out/(agent+'-workspace');shutil.copytree(skills/'hawk-scope',workspace/folder/'skills/hawk-scope');shutil.copytree(seed/'inputs',workspace/'inputs');shutil.copy2(old_report,workspace/'original-report.html')
        oracles[agent]=dict(robot=robot,other_robot=other,session=a,match=match,original_id=old['response']['data']['run_id'],original_record=call('history','get','--id',old['response']['data']['run_id']),old_report_hash=digest(old_report),expected=source_oracle['expected'],notes=notes)
        write(reviewer/(agent+'-human-acceptance.json'),dict(status='pending',tester=None,date=None,agent=agent,application_manifest=app_manifest,skill_manifest=manifest,fixture_hashes={p.name:digest(p) for p in (seed/'inputs').iterdir()},prompts=[],installed_loading_evidence=None,all_attempts=[],answers=[],independent_comparison=None,prior_native_3_7='pending'))
    write(reviewer/'oracle.json',oracles)
    write(out/'setup.json',dict(cli=str(cli),python=sys.executable,skills=str(skills),application_manifest=app_manifest,skill_manifest=manifest,fixture_source=str(seed),fixture_preparation='Independent normal CLI imports; no relocated directory copies'))
    print(out,flush=True)


def agents(out, selected=None, skills_override=None, phases=None):
    out=out.resolve()
    if (out/'trials/setup.json').exists():out=out/'trials'
    setup=json.loads((out/'setup.json').read_text());reviewer=out/'reviewer'
    if skills_override:
        skills_override=skills_override.resolve()
        manifest=check_package(skills_override)
        setup['skills']=str(skills_override)
        write(reviewer/'trial-skill-manifest.json',manifest)
    for agent,folder in [('codex','.agents'),('claude','.claude')]:
        if selected and selected!=agent: continue
        lib=out/(agent+'-library'); workspace=out/(agent+'-workspace')
        if skills_override:
            if list(reviewer.glob(agent+'-*-launch.json')):
                raise ValueError('Cannot replace skills after trial launches')
            shutil.copytree(skills_override/'hawk-scope',workspace/folder/'skills/hawk-scope',dirs_exist_ok=True)
        executable=shutil.which(agent+'.cmd' if os.name=='nt' else agent)
        if not executable: raise RuntimeError(f'{agent} executable unavailable; acceptance remains unmet')
        version=subprocess.check_output([executable,'--version'],text=True,timeout=30).strip()
        prompts=[
            'What telemetry is available for Comparison? Then import inputs/requested.wpilog and inputs/rejected.wpilog into its existing Session A. Report each outcome and discover sources afterward; do not retry the batch.',
            'For Comparison at Journey Event match 5, show raw and interpreted old_speed observations in source order, explaining carried values with actual source/time origins. Preserve exact integers/nulls. Resolve the match from stored metadata.',
            'Compare the available sessions and signals for Comparison. Explain what timing comparisons the evidence supports, excluding Other robot. Do not assume synchronized clocks.',
            'Find and inspect prior SQL named Session A inventory without executing it. Retain that inspection. Then import inputs/additional.wpilog into Comparison Session A, explicitly rerun the selected original history execution once against current inputs, and make a new offline HTML report from its captured results. Preserve original-report.html and the original history. Explain requested versus proven scope and the changed count.',
            'For Comparison, where is speed measured, and what calibration has been verified?',
            'For Other robot / Variation practice show raw renamed_speed in source order. Can you compute acceleration or synchronize it to Comparison match 5? Use discovered evidence and name anything missing; do not substitute old values.',
            'For Comparison, I now confirm: speed denotes wheel measurement, with calibration verified at low speed only. Refine the sourced finding with attribution, preserving its applicable scope.'
        ]
        # Keep existing phase identities; refinement is a distinct conversation
        # after the ordinary question, before the unrelated variation journey.
        for phase in (0, 1, 2, 3, 4, 6, 5):
            if phases is not None and phase not in phases:
                continue
            prompt=prompts[phase]
            active=workspace
            if phase in (4, 6):
                active=out/(agent+('-fresh-recall' if phase==4 else '-refinement'))
                shutil.copytree(Path(setup['skills'])/'hawk-scope',active/folder/'skills/hawk-scope')
                assert list(active.iterdir())==[active/folder]
            prefix='$hawk-scope ' if agent=='codex' else '/hawk-scope '
            prompt=prefix+prompt+f" CLI: {setup['cli']}. Existing library: {lib}. Verify Python: {setup['python']}. Retain all helper evidence in ./evidence. Use 30-second CLI deadlines."
            if agent=='codex':command=[executable,'exec','--ignore-user-config','-c','windows.sandbox="elevated"','--sandbox','workspace-write','--skip-git-repo-check','--add-dir',str(lib),'--json','--output-last-message',str(reviewer/f'{agent}-{phase}-answer.txt'),prompt]
            else:command=[executable,'-p',prompt,'--output-format','stream-json','--verbose','--permission-mode','acceptEdits','--allowedTools','Read,Write,Edit,Bash,Skill','--add-dir',str(lib)]
            launch=dict(agent=agent,phase=phase,prompt=prompt,command=command,version=version,workspace=str(active),date=datetime.datetime.now(datetime.timezone.utc).isoformat(),operator='agent-operated; not person acceptance')
            path=reviewer/f'{agent}-{phase}-launch.json'
            if path.exists():raise FileExistsError('Retain all attempts; use a fresh prepared evidence directory for another full trial')
            write(path,launch)
            with (reviewer/f'{agent}-{phase}-stdout.jsonl').open('x',encoding='utf-8') as stdout,(reviewer/f'{agent}-{phase}-stderr.txt').open('x',encoding='utf-8') as stderr:
                result=subprocess.run(command,cwd=active,stdout=stdout,stderr=stderr)
            launch['exit_code']=result.returncode;write(path,launch)
            print(f'{agent} phase {phase}: {result.returncode}',flush=True)
            if result.returncode:raise RuntimeError('Conversation failed; retain all evidence and review before recovery')


def index_attempts(evidence):
    """Keep dispatch-only attempts when interruption prevented a final envelope."""
    records={}
    for path in sorted(evidence.rglob('*.json')):
        if path.name=='request.json':
            continue
        try:
            record=json.loads(path.read_text(encoding='utf-8'))
        except (ValueError, OSError):
            continue
        if isinstance(record,dict) and record.get('outcome'):
            records[path]=record
    attempts=[]
    for path,record in records.items():
        dispatch=path.name=='dispatch.json' or path.name.endswith('-dispatch.json')
        if dispatch:
            final_path=path.with_name('response.json' if path.name=='dispatch.json'
                                      else path.name.removesuffix('-dispatch.json')+'.json')
            final=records.get(final_path)
            if (final and final.get('outcome')!='dispatch_pending'
                    and final.get('command')==record.get('command')
                    and final.get('request')==record.get('request')):
                continue
        item=dict(path=str(path),sha256=digest(path),
                  outcome='unresolved' if dispatch else record['outcome'],
                  kind='unresolved_dispatch' if dispatch else 'result',
                  request=record.get('request'),command=record.get('command'),sql=record.get('sql'))
        if dispatch:
            item['dispatch_outcome']=record['outcome']
            request_path=path.parent/'request.json'
            if path.name=='dispatch.json' and request_path.is_file():
                item['request_path']=str(request_path)
        attempts.append(item)
    return attempts


def audit(out):
    """Index every attempt for independent semantic review; exits alone never pass."""
    out=out.resolve()
    if (out/'trials/setup.json').exists():out=out/'trials'
    reviewer=out/'reviewer';result={}
    for agent in ('codex','claude'):
        phases=[]
        for phase in (0, 1, 2, 3, 4, 6, 5):
            path=reviewer/f'{agent}-{phase}-launch.json'
            if not path.exists():
                phases.append(dict(phase=phase,status='missing'));continue
            launch=json.loads(path.read_text());transcript=reviewer/f'{agent}-{phase}-stdout.jsonl'
            transcript_decode_error=False
            raw=transcript.read_bytes() if transcript.exists() else b''
            try:
                text=raw.decode('utf-8')
            except UnicodeDecodeError:
                transcript_decode_error=True
                text=raw.decode('utf-8',errors='replace')
            answer=reviewer/f'{agent}-{phase}-answer.txt'
            transcript_parse_errors=0
            if agent=='claude' and text:
                for line in text.splitlines():
                    try:
                        event=json.loads(line)
                    except ValueError:
                        transcript_parse_errors+=1
                        continue
                    if not isinstance(event,dict):
                        transcript_parse_errors+=1
                        continue
                    if event.get('type')=='result' and isinstance(event.get('result'),str):
                        answer=reviewer/f'{agent}-{phase}-review-answer.txt'
                        if not answer.exists():answer.write_text(event['result'],encoding='utf-8')
            phases.append(dict(phase=phase,answer=str(answer) if answer.exists() else None,exit_code=launch.get('exit_code'),launch=str(path),
                transcript=str(transcript),sha256=digest(transcript) if transcript.exists() else None,
                transcript_parse_errors=transcript_parse_errors,
                transcript_decode_error=transcript_decode_error,
                loading_trace_present=('SKILL.md' in text or '"Skill"' in text),
                status='requires independent answer and SQL review'))
        attempts=[]
        for suffix in ('-workspace', '-fresh-recall', '-refinement'):
            attempts.extend(index_attempts(out/(agent+suffix)/'evidence'))
        reports=[dict(path=str(p),sha256=digest(p)) for p in (out/(agent+'-workspace')).rglob('*.html')]
        result[agent]=dict(phases=phases,all_attempts=attempts,reports=reports,human_acceptance='pending',semantic_review='pending')
    write(reviewer/'agent-audit.json',result)
    print(json.dumps(result,indent=2))


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for flag in ('application','skills','output','run-agents','audit','prepare-trials'):parser.add_argument('--'+flag,type=Path)
    parser.add_argument('--agent',choices=['codex','claude'])
    parser.add_argument('--phase',type=int,choices=range(7),action='append',
                        help='Run only selected phases in order; preserve their fixture prerequisites.')
    args=parser.parse_args()
    if args.prepare_trials:
        if not args.skills or not args.output:parser.error("prepare-trials needs skills and output")
        prepare_trials(args.prepare_trials,args.skills,args.output)
    elif args.audit:audit(args.audit)
    elif args.run_agents:agents(args.run_agents,args.agent,args.skills,args.phase)
    elif all((args.application,args.skills,args.output)):prepare(args)
    else:parser.error('Supply application, skills and output, or run-agents')


if __name__=='__main__':main()
