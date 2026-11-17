import sys, subprocess, hashlib, json, time, re, os
from pathlib import Path
root=Path.cwd(); out=Path(os.environ.get('HAWK_VERIFY_OUTPUT',root/'_bmad-output/verification/remove-legacy-compatibility'))
name=sys.argv[1]; command=sys.argv[2:]
files=subprocess.check_output(['git','ls-files','-z','src','tests','examples','scripts','runtime','skills/hawk-scope','Cargo.toml','Cargo.lock','build.rs','.cargo']).decode().split('\0')
hashes={f:hashlib.sha256((root/f).read_bytes()).hexdigest() for f in files if f and (root/f).is_file()}
state=hashlib.sha256(json.dumps(hashes,sort_keys=True).encode()).hexdigest()
(out/(name+'.source.json')).write_text(json.dumps({'source_hash':state,'files':hashes},indent=2))
start=time.time()
with (out/(name+'.log')).open('w',encoding='utf-8') as log:
 log.write('COMMAND: '+subprocess.list2cmdline(command)+'\nSOURCE: '+state+'\n');log.flush()
 proc=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT)
text=(out/(name+'.log')).read_text(encoding='utf-8')
counts=re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
summary={'command':command,'source_hash':state,'exit_code':proc.returncode,'seconds':time.time()-start,'test_results':counts,'executed':sum(int(x[1])+int(x[2]) for x in counts) + sum(map(int,re.findall(r'Ran (\d+) tests?',text)))}
(out/(name+'.json')).write_text(json.dumps(summary,indent=2));print(json.dumps(summary));print(text[-6000:]);sys.exit(proc.returncode)
