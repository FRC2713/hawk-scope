"""Build the two offline DuckDB extensions, including SQLite's WAL-reset fix.
Build tooling may download sources. The resulting application never downloads extensions.
"""
import argparse, gzip, hashlib, json, os, platform, shutil, subprocess, urllib.request, zipfile
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
DUCKDB = 'd54cbbe3df17e8e5ce68312f483b4155836112aa'
SQLITE_EXTENSION = 'e223dc01493414cef6d5960744f1e048d59fc592'
DUCKLAKE_SHA256 = {
    'windows_amd64': '7911b129dc10b725c7d8ba59b840f5dadf64622f751ebed250aa9d28242b1bbf',
    'linux_amd64': '4b497cf95d768004d34a97e7098d33f687e994dc523945948c321af25061b39b',
    'osx_arm64': '78736bf48c045548444dd31ce8e5176dfbcb8df4eb58d8518ce93cb40c3a39bc',
}
SQLITE_ZIP_SHA256 = '0a9c8e34352dad46006aa82836d5383bff9dc6bc9ce5a60553c05aa30e6ad1f9'
def run(*args): subprocess.run([str(a) for a in args],check=True,cwd=ROOT)
def checkout(url,revision,path):
    if not (path/'.git').exists():
        path.mkdir(parents=True,exist_ok=True)
        run('git','-C',path,'init')
        run('git','-C',path,'remote','add','origin',url)
        run('git','-C',path,'fetch','--depth','1','origin',revision)
        run('git','-C',path,'checkout','--detach','FETCH_HEAD')
    actual=subprocess.check_output(['git','-C',str(path),'rev-parse','HEAD'],text=True).strip()
    if actual!=revision: raise RuntimeError(f'{path}: unexpected source revision {actual}')
def digest(path): return hashlib.file_digest(path.open('rb'),'sha256').hexdigest()
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--existing-sqlite',type=Path,help='Use an already-built SQLite 3.54.1 extension; runtime validation still enforces its version');args=parser.parse_args()
    system=platform.system();target={'Windows':'windows_amd64','Linux':'linux_amd64','Darwin':'osx_arm64'}[system]
    dest=ROOT/'runtime'/target;dest.mkdir(parents=True,exist_ok=True)
    if args.existing_sqlite:
        if not (dest/'sqlite_scanner.duckdb_extension').exists() or digest(args.existing_sqlite) != digest(dest/'sqlite_scanner.duckdb_extension'):
            shutil.copy2(args.existing_sqlite,dest/'sqlite_scanner.duckdb_extension')
    else:
        work=ROOT/'target'/'runtime-package';work.mkdir(parents=True,exist_ok=True)
        duckdb=work/'duckdb';sqlite=work/'sqlite';build=work/'build'
        checkout('https://github.com/duckdb/duckdb',DUCKDB,duckdb)
        checkout('https://github.com/duckdb/sqlite_scanner',SQLITE_EXTENSION,sqlite)
        run('git','-C',sqlite,'submodule','update','--init','--depth','1','database-connector')
        archive=work/'sqlite.zip'
        if not archive.exists(): run('curl','--fail','--location','--silent','--show-error','-o',archive,'https://www.sqlite.org/2026/sqlite-amalgamation-3540100.zip')
        if digest(archive)!=SQLITE_ZIP_SHA256: raise RuntimeError('SQLite source archive hash mismatch')
        with zipfile.ZipFile(archive) as z:
            for name in ['sqlite3.c','sqlite3.h','sqlite3ext.h']:
                (sqlite/'src'/'sqlite'/name).write_bytes(z.read('sqlite-amalgamation-3540100/'+name))
        config=work/'extensions.cmake';config.write_text(f'duckdb_extension_load(sqlite_scanner SOURCE_DIR "{sqlite.as_posix()}")\n')
        flags=['-DBUILD_UNITTESTS=OFF','-DBUILD_SHELL=OFF','-DDUCKDB_EXPLICIT_VERSION=v2.0.0',f'-DDUCKDB_EXTENSION_CONFIGS={config.as_posix()}']
        if system=='Windows': flags+=['-G','Visual Studio 17 2022','-A','x64']
        else: flags+=['-DCMAKE_BUILD_TYPE=Release']
        run('cmake','-S',duckdb,'-B',build,*flags)
        run('cmake','--build',build,'--config','Release','--target','sqlite_scanner_loadable_extension','--parallel','2')
        shutil.copy2(build/'extension'/'sqlite_scanner'/'sqlite_scanner.duckdb_extension',dest/'sqlite_scanner.duckdb_extension')
    lake=dest/'ducklake.duckdb_extension'
    if not lake.exists():
        url=f'https://extensions.duckdb.org/v2.0.0/{target}/ducklake.duckdb_extension.gz'
        compressed = dest/'ducklake.duckdb_extension.gz'
        run('curl','--fail','--location','--silent','--show-error','-o',compressed,url)
        lake.write_bytes(gzip.decompress(compressed.read_bytes()))
        compressed.unlink()
    if digest(lake) != DUCKLAKE_SHA256[target]: raise RuntimeError('DuckLake package hash mismatch')
    manifest={'duckdb_version':'v2.0.0','duckdb_commit':DUCKDB,'sqlite_extension_commit':SQLITE_EXTENSION,'sqlite_version':'3.54.1','sqlite_archive_sha256':SQLITE_ZIP_SHA256,'platform':target,'extensions':{p.name:digest(p) for p in dest.glob('*.duckdb_extension')}}
    (dest/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    print(json.dumps(manifest,indent=2))
if __name__=='__main__': main()
