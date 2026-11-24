"""Inspect history without execution; rerun only on explicit request."""
import argparse
import json
import urllib.parse
from pathlib import Path
import run_query


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--cli', type=Path)
    p.add_argument('--library', type=Path)
    p.add_argument('--remote', help='Shared server address instead of --cli and --library')
    p.add_argument('--evidence', required=True, type=Path)
    p.add_argument('--timeout-seconds', type=int, default=30)
    sub = p.add_subparsers(dest='action', required=True)
    search = sub.add_parser('search')
    search.add_argument('--limit', type=int, default=20)
    for flag in ('text', 'outcome', 'robot', 'session', 'source', 'before'):
        search.add_argument('--' + flag)
    for action in ('get', 'rerun'):
        sub.add_parser(action).add_argument('--id', required=True)
    sub.add_parser('retry').add_argument('--operation-id', required=True)
    p.set_defaults(command='history')
    return p


SEARCH_FLAGS = ('text', 'outcome', 'robot', 'session', 'source', 'before', 'limit')


def check_limit(args):
    if args.action == 'search' and not 1 <= args.limit <= 100:
        raise ValueError('History limit must be between 1 and 100')


def inspect_before_rerun(args, record):
    """Inspect the exact SQL and limits first; refuse the rerun if they're missing."""
    inspected = argparse.Namespace(**vars(args))
    inspected.action = 'get'
    previous, path = run(inspected)
    record['history_inspection'] = previous
    record['history_inspection_path'] = str(path)
    if previous['outcome'] != 'complete':
        raise ValueError('History inspection failed; no rerun dispatched. Inspect retained response.')
    history = previous['response'].get('data')
    if not isinstance(history, dict) or history.get('id') != args.id:
        raise ValueError('History identity does not match requested rerun')
    limits = history.get('limits')
    if (not isinstance(history.get('sql'), str) or not history['sql'].strip()
            or not isinstance(limits, dict)
            or any(type(limits.get(key)) is not int or limits[key] <= 0 for key in ('rows', 'bytes'))):
        raise ValueError('History inspection lacks exact SQL or limits; no rerun dispatched')
    record['sql'] = history['sql']
    record['source_history_id'] = args.id
    record['request'].update(max_rows=history['limits']['rows'], max_bytes=history['limits']['bytes'])


def prepare(args, record, command):
    # Robot belongs to history search, after the subcommand.
    if getattr(args, 'robot', None):
        command = command[:-2]
    command += [args.action]
    check_limit(args)
    if args.action == 'search':
        for flag in SEARCH_FLAGS:
            value = getattr(args, flag)
            if value is not None:
                command += ['--' + flag, str(value)]
    elif args.action == 'retry':
        command += ['--operation-id', args.operation_id]
    else:
        command += ['--id', args.id]
        if args.action == 'rerun':
            inspect_before_rerun(args, record)
    return command


def route(args, record):
    check_limit(args)
    if args.action == 'search':
        return 'GET', '/v1/history', {flag: getattr(args, flag) for flag in SEARCH_FLAGS}, None
    if args.action == 'retry':
        raise ValueError("History saving can only be retried on the server's own computer")
    path = '/v1/history/' + urllib.parse.quote(args.id, safe='')
    if args.action == 'get':
        return 'GET', path, {}, None
    inspect_before_rerun(args, record)
    return 'POST', path + '/rerun', {}, None


def run(args):
    return run_query.run(args, prepare, route)


if __name__ == '__main__':
    record, path = run(parser().parse_args())
    print(json.dumps({'evidence': str(path), **record}, indent=2))
    raise SystemExit(0 if record['outcome'] in ('complete', 'empty', 'limited') else 1)
