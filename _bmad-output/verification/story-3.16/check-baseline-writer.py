"""Execute the unmodified baseline writer against a disposable upgraded library."""
import hashlib, json, os, subprocess, sys, tempfile
from pathlib import Path
ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / 'scripts'))
import probe_external_raw as native
baseline, current = map(Path, sys.argv[1:3])
env = dict(os.environ, HAWK_SCOPE_RUNTIME=str(ROOT / 'runtime/windows_amd64'))

def cli(exe, root, args, success=True):
    command = [str(exe), '--library', str(root), *args]
    result = subprocess.run(command, capture_output=True, text=True, env=env)
    response = json.loads(result.stdout)
    print(json.dumps({'command':command, 'exit':result.returncode, 'response':response}), flush=True)
    assert (result.returncode == 0) == success
    assert response['ok'] == success
    return response

def snapshot(root):
    with native.connect() as conn:
        native.attach(conn, root, 'verification', True)
        conn.execute('USE verification; BEGIN')
        tables = conn.execute("SELECT table_schema,table_name FROM information_schema.tables WHERE table_catalog='verification' AND table_type='BASE TABLE' ORDER BY ALL").fetchall()
        rows = {}
        for schema, name in tables:
            quoted = '.'.join('"' + s.replace('"','""') + '"' for s in (schema,name))
            rows[quoted] = conn.execute(f'SELECT * FROM {quoted} ORDER BY ALL').fetchall()
        views = conn.execute("SELECT schema_name,view_name,sql FROM duckdb_views() WHERE database_name='verification' ORDER BY ALL").fetchall()
        raw = conn.execute('SELECT * FROM observations.robot ORDER BY ALL').fetchall()
        signals = conn.execute('SELECT * FROM signals.robot ORDER BY ALL').fetchall()
        snapshots = conn.execute("SELECT to_json(s)::VARCHAR FROM ducklake_snapshots('verification') s ORDER BY snapshot_id").fetchall()
    files = {p.relative_to(root).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in root.joinpath('data').rglob('*') if p.is_file()}
    return {'tables':rows,'views':views,'raw':raw,'signals':signals,'snapshots':snapshots,'data_files':files}

with tempfile.TemporaryDirectory(prefix='hawk-scope-old-writer-') as directory:
    root = Path(directory) / 'library'
    robot = cli(baseline, root, ['robot','create','--name','Robot','--season','2026'])['data']['robot_id']
    cli(baseline, root, ['import','--robot',robot,'--new-session','Baseline fixture',str(ROOT/'tests/fixtures/synthetic-two-double.hoot')])
    cli(current, root, ['upgrade'])
    before = snapshot(root)
    assert before['tables']['"catalog"."library"'][0][1] == 11
    assert len(before['raw']) > 0 and len(before['signals']) > 0
    rejected = cli(baseline, root, ['robot','create','--name','Must not be written','--season','2026'], False)
    assert rejected['error']['code'] == 'unsupported_schema'
    after = snapshot(root)
    assert before == after, 'Rejected old writer changed publication, metadata, snapshots or data'
    cli(current, root, ['upgrade'])
    assert snapshot(root) == before, 'Repeat upgrade changed the preserved publication'
    print(json.dumps({'result':'PASS','executed':1,'baseline_revision':'515ce347ebad5f9193e95aeabb31b03ab8fd80ff', 'baseline_executable_sha256':hashlib.sha256(baseline.read_bytes()).hexdigest(),'current_executable_sha256':hashlib.sha256(current.read_bytes()).hexdigest(),'raw_rows':len(before['raw']),'signal_rows':len(before['signals']),'tables_compared':len(before['tables']),'views_compared':len(before['views']),'data_files_compared':len(before['data_files'])}),flush=True)
