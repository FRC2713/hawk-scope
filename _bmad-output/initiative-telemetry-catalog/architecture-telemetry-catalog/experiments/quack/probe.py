"""Disposable correctness probe. No production paths or credentials.
Run: python probe.py. Starts task-owned Quack server; reuses prior private Moto dependencies.
All S3/SQL credentials below are intentionally disposable fixture values.
"""
import os, sys, json, time, pathlib, subprocess, traceback, socket, shutil, threading
ROOT = pathlib.Path(__file__).resolve().parent
RUNTIME = ROOT.parent / 'multiplayer' / 'runtime'
sys.path.insert(0, str(RUNTIME / 'deps'))
import duckdb
import psutil

def save(name, obj):
    (ROOT / name).write_text(json.dumps(obj, indent=2, default=str), encoding='utf-8')

def conn():
    c = duckdb.connect(config={'threads':'1', 'memory_limit':'48MB'})
    c.execute('LOAD ducklake'); c.execute('LOAD quack')
    ext = next((RUNTIME / 'extensions').rglob('httpfs.duckdb_extension'))
    c.execute("LOAD '" + ext.as_posix() + "'")
    c.execute("CREATE SECRET (TYPE s3, KEY_ID 'probe', SECRET 'probe', REGION 'us-east-1', ENDPOINT '127.0.0.1:15009', URL_STYLE 'path', USE_SSL false)")
    c.execute("CREATE SECRET (TYPE quack, TOKEN 'disposable-quack-fixture', SCOPE 'quack:127.0.0.1:19494')")
    c.execute("ATTACH 'ducklake:quack:127.0.0.1:19494' AS lake (DATA_PATH 's3://hawk-probe/data/', DATA_INLINING_ROW_LIMIT 0)")
    c.execute('USE lake')
    return c

def state(c):
    return c.execute('SELECT count(*),sum(v+offset_us),min(revision),max(revision) FROM telemetry CROSS JOIN interpretation').fetchone()

def worker(mode, name):
    result = {'mode':mode, 'pid':os.getpid()}
    c = conn()
    try:
        if mode == 'write':
            c.execute('BEGIN')
            c.execute('INSERT INTO telemetry VALUES (?,?)',[name, 10])
            c.execute('INSERT INTO imports VALUES (?)',[name])
            c.execute('UPDATE interpretation SET offset_us=100,revision=2')
            c.execute('COMMIT')
            result['state']=state(c)
        elif mode in ('append','duplicate-race'):
            c.execute('BEGIN')
            source=name if mode=='append' else 'racing-same-source'
            result['preexisting']=c.execute('SELECT count(*) FROM imports WHERE source=?',[source]).fetchone()[0]
            c.execute('INSERT INTO telemetry VALUES (?,?)',[source, 7])
            c.execute('INSERT INTO imports VALUES (?)',[source])
            (ROOT / (name+'.ready')).write_text('ready')
            deadline=time.time()+30
            barrier='release' if mode=='append' else 'release-duplicate'
            while not (ROOT/barrier).exists():
                if time.time()>deadline: raise TimeoutError('barrier')
                time.sleep(.05)
            c.execute('COMMIT')
            result['committed']=True
        elif mode == 'crash':
            c.execute('BEGIN')
            c.execute("INSERT INTO telemetry VALUES ('crash-source',99)")
            c.execute("INSERT INTO imports VALUES ('crash-source')")
            c.execute('UPDATE interpretation SET offset_us=999,revision=999')
            (ROOT/'crash.ready').write_text('uncommitted writes completed')
            while True: time.sleep(.1)
        elif mode == 'publish_once':
            # Single-owner application protocol: stable source check and marker
            # in same lake transaction. NOT a constraint or distributed lock.
            c.execute('BEGIN')
            present=c.execute('SELECT count(*) FROM imports WHERE source=?',[name]).fetchone()[0]
            if not present:
                c.execute('INSERT INTO telemetry VALUES (?,?)',[name,11])
                c.execute('INSERT INTO imports VALUES (?)',[name])
            c.execute('COMMIT')
            result['already_present']=bool(present)
        elif mode == 'mutate':
            c.execute('BEGIN')
            c.execute("DELETE FROM telemetry WHERE source='seed'")
            c.execute('UPDATE interpretation SET offset_us=200,revision=3')
            c.execute('COMMIT')
            c.execute("CALL ducklake_merge_adjacent_files('lake')")
            result['state']=state(c)
        result['ok']=True
    except Exception as e:
        result.update(ok=False,error=str(e),traceback=traceback.format_exc())
    finally:
        c.close()
        save(name+'.result.json',result)

def launch(mode,name):
    return subprocess.Popen([sys.executable,str(__file__),'worker',mode,name],creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))

def run_worker(mode,name):
    p=launch(mode,name); p.wait(timeout=60)
    r=json.loads((ROOT/(name+'.result.json')).read_text())
    if not r['ok']: raise RuntimeError(r)
    return r

def wait_files(names):
    end=time.time()+45
    while not all((ROOT/n).exists() for n in names):
        if time.time()>end: raise TimeoutError(names)
        time.sleep(.05)

def reconcile(base, left, right):
    """Small proposed app three-way merge model, not DuckLake feature."""
    out={}; conflicts={}
    for k in sorted(base.keys()|left.keys()|right.keys()):
        b,l,r=base.get(k),left.get(k),right.get(k)
        if l==r: out[k]=l
        elif l==b: out[k]=r
        elif r==b: out[k]=l
        else: conflicts[k]={'base':b,'left':l,'right':r}
    return out,conflicts

def main():
    import boto3
    from moto.server import ThreadedMotoServer
    for name in ['writer-a.ready','writer-b.ready','release','crash.ready','duplicate-a.ready','duplicate-b.ready','release-duplicate']:
        (ROOT/name).unlink(missing_ok=True)
    results={'started':time.strftime('%Y-%m-%dT%H:%M:%S'), 'scope':'same Windows host, separate Python clients, Quack DuckDB catalog TCP, Moto HTTP S3 emulator', 'duckdb':duckdb.__version__, 'tests':{}}
    monitor_stop=threading.Event(); peaks={'python_process_tree_rss_bytes':0}
    def monitor():
        while not monitor_stop.wait(.1):
            try:
                root=psutil.Process(); procs=[root]+root.children(recursive=True)
                rss=sum(p.memory_info().rss for p in procs if p.is_running())
                peaks['python_process_tree_rss_bytes']=max(peaks['python_process_tree_rss_bytes'],rss)
            except psutil.Error: pass
    monitor_thread=threading.Thread(target=monitor,daemon=True); monitor_thread.start()
    free=shutil.disk_usage(ROOT).free
    if free<40*1024**3: raise RuntimeError('free-space floor')
    results['free_before']=free
    server=ThreadedMotoServer(ip_address='127.0.0.1',port=15009,verbose=False)
    server.start()
    s3=boto3.client('s3',endpoint_url='http://127.0.0.1:15009',aws_access_key_id='probe',aws_secret_access_key='probe',region_name='us-east-1')
    s3.create_bucket(Bucket='hawk-probe')
    c=None
    try:
        start_catalog()
        c=conn()
        results['extensions']=c.execute("SELECT extension_name,extension_version FROM duckdb_extensions() WHERE loaded").fetchall()
        c.execute('CREATE TABLE telemetry(source VARCHAR,v BIGINT)')
        c.execute('CREATE TABLE imports(source VARCHAR)')
        c.execute('CREATE TABLE interpretation(offset_us BIGINT,revision BIGINT)')
        c.execute('BEGIN'); c.execute("INSERT INTO telemetry VALUES ('seed',1)"); c.execute("INSERT INTO imports VALUES ('seed')"); c.execute('INSERT INTO interpretation VALUES (0,1)'); c.execute('COMMIT')
        c.execute('BEGIN'); before=state(c)
        w=run_worker('write','snapshot')
        held=state(c); c.execute('COMMIT'); after=state(c)
        results['tests']['complete_snapshot']={'pass':before==held and list(after)==[2,211,2,2], 'before':before,'held_after_other_process_commit':held,'new_query':after,'writer':w}
        # Two actual simultaneous append transactions, independent IDs.
        a=launch('append','writer-a'); b=launch('append','writer-b')
        wait_files(['writer-a.ready','writer-b.ready']); (ROOT/'release').write_text('go')
        a.wait(timeout=60); b.wait(timeout=60)
        rows=c.execute("SELECT source,count(*) FROM telemetry WHERE source LIKE 'writer-%' GROUP BY source ORDER BY source").fetchall()
        results['tests']['concurrent_publication']={'pass':rows==[('writer-a',1),('writer-b',1)],'rows':rows,'workers':[json.loads((ROOT/(n+'.result.json')).read_text()) for n in ['writer-a','writer-b']]}
        first=run_worker('publish_once','retry-source'); second=run_worker('publish_once','retry-source')
        n=c.execute("SELECT count(*) FROM telemetry WHERE source='retry-source'").fetchone()[0]
        results['tests']['single_owner_duplicate_retry']={'pass':n==1 and second['already_present'], 'first':first,'retry':second,'rows':n,'qualification':'sequential stable-source application check, not simultaneous same-source uniqueness'}
        prior=state(c); p=launch('crash','crash-worker'); wait_files(['crash.ready']); objects_before_kill=s3.list_objects_v2(Bucket='hawk-probe').get('KeyCount',0); p.kill(); p.wait(timeout=10)
        afterkill=state(c); marker=c.execute("SELECT count(*) FROM imports WHERE source='crash-source'").fetchone()[0]
        recovered=run_worker('publish_once','crash-source')
        n=c.execute("SELECT count(*) FROM telemetry WHERE source='crash-source'").fetchone()[0]
        results['tests']['publication_process_failure']={'pass':prior==afterkill and marker==0 and n==1,'prior':prior,'after_kill':afterkill,'uncommitted_marker_count':marker,'object_count_before_kill':objects_before_kill,'retry':recovered,'qualification':'process kill before commit, not power loss or lost successful commit response'}
        # Retention protocol: non-destructive dry-run while held reader; then
        # expire history and reclaim only once reader has explicitly released.
        c.execute('BEGIN'); old=state(c); mutation=run_worker('mutate','maintenance')
        held=state(c)
        c.execute('COMMIT')
        current=state(c)
        exp=c.execute("CALL ducklake_expire_snapshots('lake', older_than => now())").fetchall()
        dry=c.execute("CALL ducklake_cleanup_old_files('lake', cleanup_all => true, dry_run => true)").fetchall()
        cleanup=c.execute("CALL ducklake_cleanup_old_files('lake', cleanup_all => true)").fetchall()
        final=state(c)
        results['tests']['coordinated_reader_retention']={'pass':old==held and current==final and current!=old,'held':held,'after_mutation':current,'expiration':exp,'cleanup_dry_run':dry,'cleanup':cleanup,'qualification':'application deferred expiration and deletion until held reader finished; does not prove automatic active-reader pinning'}
        # Explicitly show duplicate-source race risk, using same immutable ID in
        # two independent transactions. No UNIQUE constraint is claimed.
        a=launch('duplicate-race','duplicate-a'); b=launch('duplicate-race','duplicate-b')
        wait_files(['duplicate-a.ready','duplicate-b.ready']); (ROOT/'release-duplicate').write_text('go')
        a.wait(timeout=60); b.wait(timeout=60)
        dup=c.execute("SELECT count(*) FROM imports WHERE source='racing-same-source'").fetchone()[0]
        races=[json.loads((ROOT/(n+'.result.json')).read_text()) for n in ['duplicate-a','duplicate-b']]
        results['tests']['no_implicit_source_uniqueness']={'pass':dup==2 and all(r.get('ok') and r.get('preexisting')==0 for r in races),'observed_duplicate_rows':dup,'workers':races,'meaning':'expected counterexample: both clients saw no existing source then committed it; application needs an authority/idempotency protocol'}
        # Restart same persistent catalog while keeping the object emulator alive.
        committed=state(c); c.close(); c=None
        shutdown=stop_catalog(graceful=True); start_catalog(); c=conn()
        restored=state(c)
        results['tests']['graceful_catalog_restart']={'pass':committed==restored and not shutdown['forced'] and shutdown['exit_code']==0,'before':committed,'after':restored,'shutdown':shutdown}
        c.execute('BEGIN'); c.execute("INSERT INTO telemetry VALUES ('uncommitted-restart',777)")
        c.execute('UPDATE interpretation SET revision=777')
        stop_catalog(graceful=False)
        try: c.close()
        except Exception: pass
        c=None; start_catalog(); c=conn()
        recovered_state=state(c)
        absent=c.execute("SELECT count(*) FROM telemetry WHERE source='uncommitted-restart'").fetchone()[0]
        results['tests']['killed_catalog_recovery']={'pass':recovered_state==committed and absent==0,'before':committed,'after':recovered_state,'uncommitted_rows':absent,'qualification':'catalog process kill with open client transaction; no power loss or lost commit response'}
        base={'description':'motor','offset':0,'rename':'voltage'}
        left=dict(base,description='drive motor'); right=dict(base,offset=10)
        merged,conflicts=reconcile(base,left,right); swapped=reconcile(base,right,left)
        _,bad=reconcile(base,dict(base,offset=10),dict(base,offset=20))
        _,deleted=reconcile(base,dict(base,rename=None),dict(base,rename='battery'))
        seen=set(); applied=[]
        for event in [{'id':'edit-1','field':'description','value':'drive motor'}]*2:
            if event['id'] not in seen: seen.add(event['id']); applied.append(event)
        results['tests']['offline_reconciliation_model']={'pass':merged=={'description':'drive motor','offset':10,'rename':'voltage'} and not conflicts and swapped==(merged,conflicts) and 'offset' in bad and 'rename' in deleted and len(applied)==1,'merged':merged,'same_field_conflict':bad,'delete_edit_conflict':deleted,'replayed_events_applied':applied,'qualification':'bespoke in-memory three-way model, not production sync or DuckLake builtin merge; no transport persistence tested'}
        objects=s3.list_objects_v2(Bucket='hawk-probe').get('Contents',[])
        keys=[o['Key'] for o in objects]
        descriptor={'analysis_id':'analysis-probe','parent':None,'context':'disposable combined data and interpretation probe','sql':'SELECT count(*),sum(v+offset_us) FROM telemetry CROSS JOIN interpretation','lake_id':'disposable-hawk-probe','snapshot':c.execute('SELECT max(snapshot_id) FROM lake.snapshots()').fetchone()[0],'interpretation':c.execute('SELECT * FROM interpretation').fetchall(),'results':state(c),'engine':duckdb.__version__,'available_object_keys':keys}
        save('analysis-descriptor.json',descriptor)
        # S3 transport availability only; not proof every object is necessary.
        available=all(s3.head_object(Bucket='hawk-probe',Key=k)['ContentLength']>0 for k in keys)
        results['tests']['analysis_descriptor_availability']={'pass':available and len(keys)>0,'object_count':len(keys),'qualification':'saved context/results/snapshot and checked current object availability; no browser renderer, portable lake export or historical retention promise'}
        # Plain publication primitive control, actual HTTP requests to emulator.
        s3.put_object(Bucket='hawk-probe',Key='manifest/head',Body=b'v1',IfNoneMatch='*')
        etag=s3.head_object(Bucket='hawk-probe',Key='manifest/head')['ETag']
        s3.put_object(Bucket='hawk-probe',Key='manifest/head',Body=b'v2',IfMatch=etag)
        conflict=False
        try: s3.put_object(Bucket='hawk-probe',Key='manifest/head',Body=b'bad',IfMatch=etag)
        except Exception as e: conflict='PreconditionFailed' in str(e)
        results['tests']['manifest_compare_swap_emulation']={'pass':conflict,'stale_etag_rejected':conflict,'qualification':'Moto behavior only; not validation of AWS or another provider'}
        results['object_bytes']=sum(o['Size'] for o in s3.list_objects_v2(Bucket='hawk-probe').get('Contents',[]))
        results['status']='passed' if all(t['pass'] for t in results['tests'].values()) else 'failed'
    except Exception as e:
        results.update(status='error',error=str(e),traceback=traceback.format_exc())
    finally:
        if c: c.close()
        server.stop()
        stop_catalog(graceful=True)
        monitor_stop.set(); monitor_thread.join(timeout=2)
        results['resource_sample']=dict(peaks, sample_interval_seconds=.1, qualification='RSS samples include Quack server child and may miss brief peaks; no Docker used')
        results['free_after']=shutil.disk_usage(ROOT).free
        results['private_file_bytes']=sum(f.stat().st_size for f in ROOT.rglob('*') if f.is_file())
        save('results.json',results)
        print(json.dumps({'status':results.get('status'),'tests':{k:v['pass'] for k,v in results['tests'].items()},'error':results.get('error')},indent=2))


CATALOG_PROCESS=None
def start_catalog():
    global CATALOG_PROCESS
    for name in ['catalog.ready','catalog.stop']:
        (ROOT/name).unlink(missing_ok=True)
    log=(ROOT/'catalog.log').open('a',encoding='utf-8')
    CATALOG_PROCESS=subprocess.Popen([sys.executable,str(__file__),'catalog'],stdout=log,stderr=log,creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
    log.close()
    end=time.time()+30
    while not (ROOT/'catalog.ready').exists():
        if CATALOG_PROCESS.poll() is not None: raise RuntimeError('catalog failed; inspect catalog.log')
        if time.time()>end: raise TimeoutError('catalog startup')
        time.sleep(.1)

def stop_catalog(graceful):
    global CATALOG_PROCESS
    if CATALOG_PROCESS is None: return
    forced=False
    if CATALOG_PROCESS.poll() is None:
        if graceful:
            (ROOT/'catalog.stop').write_text('stop')
            try: CATALOG_PROCESS.wait(timeout=10)
            except subprocess.TimeoutExpired: forced=True; CATALOG_PROCESS.kill()
        else: CATALOG_PROCESS.kill()
        CATALOG_PROCESS.wait(timeout=10)
    outcome={'requested_graceful':graceful,'forced':forced,'exit_code':CATALOG_PROCESS.returncode}
    with (ROOT/'server-lifecycle.jsonl').open('a',encoding='utf-8') as log: log.write(json.dumps(outcome)+'\n')
    CATALOG_PROCESS=None
    return outcome

def catalog():
    c=duckdb.connect(str(ROOT/'metadata-final.duckdb'),config={'threads':'1','memory_limit':'96MB'})
    c.execute('LOAD ducklake');c.execute('LOAD quack')
    ext=next((RUNTIME/'extensions').rglob('httpfs.duckdb_extension'))
    c.execute("LOAD '"+ext.as_posix()+"'")
    c.execute("CREATE SECRET (TYPE s3, KEY_ID 'probe', SECRET 'probe', REGION 'us-east-1', ENDPOINT '127.0.0.1:15009', URL_STYLE 'path', USE_SSL false)")
    c.execute("CALL quack_serve('quack:127.0.0.1:19494', token => 'disposable-quack-fixture', disable_ssl => true)").fetchall()
    (ROOT/'catalog.ready').write_text('ready')
    while not (ROOT/'catalog.stop').exists():time.sleep(.1)
    c.close()

if __name__=='__main__':
    if len(sys.argv)>1 and sys.argv[1]=='worker': worker(sys.argv[2],sys.argv[3])
    elif len(sys.argv)>1 and sys.argv[1]=='catalog': catalog()
    else:
        main()
        sys.exit(0 if json.loads((ROOT/'results.json').read_text())['status']=='passed' else 1)
