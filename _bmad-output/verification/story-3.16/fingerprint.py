import hashlib,json,subprocess,sys,platform
from pathlib import Path
paths=set()
for folder in ['src','tests','scripts','.cargo','runtime/windows_amd64']:
 for p in Path(folder).rglob('*'):
  if p.is_file() and '__pycache__' not in str(p) and p.suffix != '.pyc': paths.add(p)
for name in ['Cargo.toml','Cargo.lock','build.rs','rust-toolchain.toml']:
 p=Path(name)
 if p.is_file(): paths.add(p)
entries=[(p.as_posix(),hashlib.sha256(p.read_bytes()).hexdigest()) for p in sorted(paths)]
state={'baseline':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),'fingerprint':hashlib.sha256(json.dumps(entries,separators=(',',':')).encode()).hexdigest(),'inputs':entries,'environment':platform.platform(),'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),'python':sys.version}
Path(sys.argv[1] if len(sys.argv)>1 else '_bmad-output/verification/story-3.16/source-state.json').write_text(json.dumps(state,indent=2),encoding='utf-8')
print(state['fingerprint'],len(entries))
