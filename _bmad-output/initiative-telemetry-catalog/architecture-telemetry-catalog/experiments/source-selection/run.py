"""Bounded source-selection experiment; owns copied data, never cleans source lakes."""
import hashlib, json, random, shutil, statistics, sys, time
from pathlib import Path
import duckdb

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
BIG = ROOT.parent / 'bigdata'
sys.path.insert(0, str(BIG / 'bench/experiments'))
from storage_layout_followup import scan, replace_scan
from ducklake_comparison import lit, ident, equivalent

def save(name, value):
    (HERE / name).write_text(json.dumps(value, indent=2, default=str), encoding='utf-8')

def guard():
    assert shutil.disk_usage(HERE).free > 40*1024**3, '40 GiB free floor'
    assert sum(p.stat().st_size for p in HERE.rglob('*') if p.is_file()) < 1024**3, '1 GiB budget'

def connect():
    guard()
    c=duckdb.connect(config={'threads':2,'memory_limit':'1GB'})
    c.execute(f"SET temp_directory={lit(HERE/'spill')}; SET max_temp_directory_size='128MiB'")
    return c

def correctness():
    c=connect()
    c.execute('CREATE TABLE samples(origin VARCHAR, segment INTEGER, t BIGINT, seq INTEGER, value DOUBLE)')
    c.execute("INSERT INTO samples VALUES ('wpilog',0,0,0,10),('wpilog',0,10,1,20),('hoot',0,2,0,100),('hoot',0,4,1,110),('hoot',0,4,2,120),('hoot',0,8,3,130),('wpilog',1,0,2,NULL),('hoot',1,1,4,999)")
    w="SELECT segment,t,seq,last_value(value IGNORE NULLS) OVER(PARTITION BY segment ORDER BY t,seq ROWS UNBOUNDED PRECEDING) v FROM samples WHERE origin='wpilog'"
    before=c.execute(w+' ORDER BY segment,t,seq').fetchall()
    c.execute("INSERT INTO samples VALUES ('hoot',0,6,5,123)")
    assert c.execute(w+' ORDER BY segment,t,seq').fetchall()==before
    assert before[-1][-1] is None, 'reset boundary must not fill'
    # Correct filtering retains predecessor; deliberately early filtering loses it.
    c.execute("INSERT INTO samples VALUES ('wpilog',0,5,3,NULL)")
    assert c.execute('SELECT v FROM ('+w+') WHERE segment=0 AND t=5').fetchone()==(10.0,)
    assert c.execute("SELECT last_value(value IGNORE NULLS) OVER(ORDER BY t,seq ROWS UNBOUNDED PRECEDING) FROM samples WHERE origin='wpilog' AND segment=0 AND t=5").fetchone()==(None,)
    # Explicit aligned lookup: +1 offset, tie resolved by sequence; no future or reset crossing.
    result=c.execute("SELECT w.segment,w.t,h.v FROM samples w LEFT JOIN LATERAL (SELECT value v FROM samples h WHERE h.origin='hoot' AND h.segment=w.segment AND h.t+1<=w.t ORDER BY h.t DESC,h.seq DESC LIMIT 1) h ON true WHERE w.origin='wpilog' ORDER BY w.segment,w.t").fetchall()
    assert result==[(0,0,None),(0,5,120.0),(0,10,130.0),(1,0,None)],result
    # Unknown alignment is excluded, never represented as established zero.
    unknown=c.execute("SELECT count(*) FROM samples WHERE origin='hoot' AND (t+NULL::BIGINT)<=10").fetchone()[0]
    assert unknown==0
    c.close()
    return {'passed':True,'assertions':['unrelated-source invariance','reset boundary','predecessor retention','early-filter negative control','offset as-of and sequence tie','no future/reset-crossing match','unknown alignment exclusion'], 'asof':result, 'limit':'Small proposed semantic fixture, not production alignment implementation.'}

def main():
    base=BIG/'target/ducklake-comparison-20261108-230004'
    layout=BIG/'target/storage-layout-followup-20261108'
    setup=json.loads((layout/'setup.json').read_text())['robots']['meimcounting']
    schema=setup['schema']; rid=setup['id']
    views=dict(json.loads((layout/'app-views.json').read_text())['data']['rows'])
    paths=[Path(p) for p in json.loads((base/'registered-files.json').read_text()) if '/robot=meimcounting/event=2026marea/match=ef11/' in p]
    assert len(paths)==6
    owned=[]; manifest=[]
    for p in paths:
        guard(); rel=Path(p.as_posix().split('/files/',1)[1]); dest=HERE/'data'/rel
        dest.parent.mkdir(parents=True,exist_ok=True)
        if not dest.exists(): shutil.copy2(p,dest)
        assert dest.stat().st_size==p.stat().st_size
        h=lambda x:hashlib.file_digest(x.open('rb'),'sha256').hexdigest()
        assert h(p)==h(dest)
        owned.append(dest.as_posix()); manifest.append({'source':str(p),'copy':str(dest),'bytes':dest.stat().st_size,'sha256':h(dest)})
    save('manifest.json',manifest)
    cat=HERE/'selection.ducklake'
    assert not cat.exists(), 'Use a fresh run folder; do not silently reuse changed tables'
    c=connect();c.execute('LOAD ducklake')
    c.execute(f"ATTACH {lit('ducklake:'+cat.as_posix())} AS lake (DATA_PATH {lit(HERE/'lake-data')})")
    registration={}
    for name,ps in [('mixed',owned),('wpilog',[p for p in owned if '/origin=wpilog/' in p]),('hoot',[p for p in owned if '/origin=hoot/' in p])]:
        t=time.perf_counter()
        c.execute(f'CREATE TABLE lake.{name} AS SELECT * FROM {scan(ps)} LIMIT 0')
        c.execute(f'ALTER TABLE lake.{name} SET PARTITIONED BY (robot,event,"match",origin,source)')
        c.execute(f"CALL ducklake_add_data_files('lake',{lit(name)},[{','.join(lit(p) for p in ps)}],allow_missing=>true)")
        registration[name]={'ms':(time.perf_counter()-t)*1000,'files':len(ps),'rows':c.execute(f'SELECT count(*) FROM lake.{name}').fetchone()[0]}
    c.close()
    result={'duckdb':duckdb.__version__,'registration':registration,'correctness':correctness(),'cases':{},'limits':{'threads':2,'memory':'1GB','spill':'128MiB','repetitions':3,'cache':'OS cache not flushed; copied files already warm','process':'Python engine, not production app','concurrency':'small multiplayer experiment runs concurrently; screening only','semantics':'Exact exported app views after pre-window source selection; old continuity behavior is not endorsed'}}
    references={}
    jobs=[(scope,variant,rep) for scope in ['wpilog','hoot','combined'] for variant in ['parquet','lake_mixed','lake_split'] for rep in range(3)]
    random.Random(724).shuffle(jobs)
    for scope,variant,rep in jobs:
        t=time.perf_counter();c=connect()
        selected=owned if scope=='combined' else [p for p in owned if f'/origin={scope}/' in p]
        if variant=='parquet': source=scan(selected)
        else:
            c.execute('LOAD ducklake'); c.execute(f"ATTACH {lit('ducklake:'+cat.as_posix())} AS lake (READ_ONLY)")
            if variant=='lake_mixed': source='(SELECT * FROM lake.mixed'+('' if scope=='combined' else f' WHERE origin={lit(scope)}')+')'
            else: source='(SELECT * FROM lake.wpilog UNION ALL BY NAME SELECT * FROM lake.hoot)' if scope=='combined' else 'lake.'+scope
        cols={x[0] for x in c.execute('DESCRIBE SELECT * FROM '+source).fetchall()}
        padded='(SELECT '+','.join(f'CAST({ident(n) if n in cols else "NULL"} AS {typ}) AS {ident(n)}' for n,typ,*_ in schema)+' FROM '+source+')'
        c.execute(replace_scan(views[f'v_r{rid}_raw'],padded)); c.execute(views[f'v_r{rid}_fields'])
        names=[x[0] for x in c.execute(f'DESCRIBE v_r{rid}_fields').fetchall()]
        battery=next(n for n in names if n.replace('_','')=='systemstatsbatteryvoltage')
        motor=next(n for n in names if 'device_43_motor_voltage' in n)
        signals=[battery] if scope=='wpilog' else [motor] if scope=='hoot' else [battery,motor]
        q='SELECT count(*),min(timestamp),max(timestamp),'+','.join(f'count({ident(n)}),min({ident(n)}),max({ident(n)}),avg({ident(n)})' for n in signals)+f' FROM v_r{rid}_fields'
        prep=(time.perf_counter()-t)*1000
        profile=HERE/f'profile-{scope}-{variant}-{rep}.json'
        c.execute("PRAGMA enable_profiling='json'"); c.execute(f'PRAGMA profiling_output={lit(profile)}')
        t=time.perf_counter();rows=c.execute(q).fetchall();ms=(time.perf_counter()-t)*1000
        c.execute('PRAGMA disable_profiling')
        if scope in references: assert equivalent(references[scope],rows),(scope,variant,rows,references[scope])
        else: references[scope]=rows
        key=scope+'/'+variant
        item=result['cases'].setdefault(key,{'query':q,'results':rows,'samples':[]})
        prof=json.loads(profile.read_text())
        item['samples'].append({'rep':rep,'setup_ms':prep,'query_ms':ms,'total_ms':prep+ms,'engine_peak_buffer_bytes':prof.get('system_peak_buffer_memory'),'engine_peak_spill_bytes':prof.get('system_peak_temp_dir_size'),'total_bytes_read':prof.get('total_bytes_read')})
        if rep==0:
            plan=c.execute('EXPLAIN ANALYZE '+q).fetchall();(HERE/f'plan-{scope}-{variant}.txt').write_text(str(plan),encoding='utf-8')
        c.close();save('results.json',result);print(key,rep,round(ms,2),rows,flush=True)
    for case in result['cases'].values():
        case['median_query_ms']=statistics.median(x['query_ms'] for x in case['samples'])
        case['median_setup_ms']=statistics.median(x['setup_ms'] for x in case['samples'])
        case['median_total_ms']=statistics.median(x['total_ms'] for x in case['samples'])
    result['all_backend_equivalence_checks_passed']=True
    result['harness_sha256']=hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    save('results.json',result)
    print('COMPLETE',flush=True)

if __name__=='__main__':main()
