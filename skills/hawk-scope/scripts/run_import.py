"""Import only named files into explicit placement. Never retry automatically."""
import argparse
import json
from pathlib import Path
import run_query


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    for flag in ('cli', 'library', 'evidence'):
        p.add_argument('--' + flag, required=True, type=Path)
    p.add_argument('--timeout-seconds', type=int, default=30)
    p.add_argument('--robot', required=True)
    placement = p.add_mutually_exclusive_group(required=True)
    placement.add_argument('--session')
    placement.add_argument('--new-session')
    p.add_argument('paths', nargs='+', type=Path)
    p.set_defaults(command='import')
    return p


def prepare(args, record, command):
    for path in args.paths:
        if not path.is_absolute() or not path.is_file():
            raise ValueError('Supply absolute existing requested file paths')
    command += ['--session', args.session] if args.session else ['--new-session', args.new_session]
    record['request']['paths'] = [str(p) for p in args.paths]
    return command + [str(p) for p in args.paths]


def run(args):
    return run_query.run(args, prepare)


if __name__ == '__main__':
    record, path = run(parser().parse_args())
    print(json.dumps({'evidence': str(path), **record}, indent=2))
    raise SystemExit(0 if record['outcome'] == 'complete' else 1)
