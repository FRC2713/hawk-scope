"""Copy the complete shared skill into a new portable output directory."""
import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source_state():
    names = subprocess.check_output(['git', 'ls-files', '-z', '--cached', '--others',
                                     '--exclude-standard'], cwd=ROOT).decode().split('\0')
    files = {name: digest(ROOT / name) for name in sorted(set(names))
             if name and (ROOT / name).is_file()}
    return dict(revision=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT,
                text=True).strip(), files=files, sha256=hashlib.sha256(
                    json.dumps(files, sort_keys=True).encode()).hexdigest())


def package(output):
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    shutil.copytree(ROOT / 'skills/hawk-scope', output / 'hawk-scope',
                    ignore=shutil.ignore_patterns('__pycache__', '*.pyc'))
    manifest = {'packaging_source_state': source_state(), 'packaging_source_revision': subprocess.check_output(
        ['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'packaging_source_modified': bool(subprocess.check_output(
            ['git', 'status', '--porcelain'], cwd=ROOT, text=True).strip()),
        'files': {p.relative_to(output).as_posix(): digest(p)
                  for p in sorted(output.rglob('*')) if p.is_file()}}
    (output / 'package-manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    print(package(parser.parse_args().output))
