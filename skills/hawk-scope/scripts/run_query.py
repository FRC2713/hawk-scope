"""Bounded headless CLI or shared-server runner with immutable pre-dispatch evidence."""
import argparse
import datetime
import json
import subprocess
import time
import uuid
import os
import sys
from pathlib import Path

# Helpers may be loaded by file path; make their sibling modules importable.
if str(Path(__file__).resolve().parent) not in sys.path:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
import remote  # noqa: E402

CATALOGS = ['robots', 'sessions', 'recordings', 'sources', 'fields', 'signals',
            'signal_names', 'alignments', 'source_provenance']


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--cli', type=Path)
    p.add_argument('--library', type=Path)
    p.add_argument('--remote', help='Shared server address instead of --cli and --library')
    p.add_argument('--evidence', type=Path, required=True)
    p.add_argument('--timeout-seconds', type=int, default=30)
    commands = p.add_subparsers(dest='command', required=True)
    commands.add_parser('runtime')
    names = commands.add_parser('names')
    names.add_argument('action', choices=['discover', 'find'])
    names.add_argument('--robot')
    names.add_argument('--text', help='For find: words describing the field')
    names.add_argument('--limit', type=int, default=20)
    catalog = commands.add_parser('catalog')
    catalog.add_argument('kind', choices=CATALOGS)
    catalog.add_argument('--robot')
    commands.add_parser('schema').add_argument('--robot', required=True)
    search = commands.add_parser('search')
    search.add_argument('text')
    search.add_argument('--robot')
    query = commands.add_parser('query')
    sql = query.add_mutually_exclusive_group(required=True)
    sql.add_argument('--sql')
    sql.add_argument('--file', type=Path)
    query.add_argument('--max-rows', type=int, default=10000)
    query.add_argument('--max-bytes', type=int, default=16777216)
    for flag in ('name', 'robot', 'session', 'source'):
        query.add_argument('--' + flag)
    return p


def durable(path, value):
    with path.open('x', encoding='utf-8') as output:
        json.dump(value, output, indent=2)
        output.write('\n')
        output.flush()
        os.fsync(output.fileno())


def classify(code, response, query):
    if code == 130:
        return 'cancelled'
    if not isinstance(response, dict) or response.get('api_version') != 1:
        return 'invalid_response'
    if code != 0 or response.get('ok') is not True:
        return 'error'
    if not query:
        return 'complete'
    data = response.get('data')
    if not isinstance(data, dict) or not all(k in data for k in
            ('rows', 'columns', 'complete', 'run_id', 'snapshot_id')):
        return 'invalid_response'
    if not isinstance(data['rows'], list) or not isinstance(data['columns'], list):
        return 'invalid_response'
    if any(not isinstance(row, list) or len(row) != len(data['columns']) for row in data['rows']):
        return 'invalid_response'
    if data['complete'] is False:
        return 'limited'
    if data['complete'] is not True:
        return 'invalid_response'
    return 'complete' if data['rows'] else 'empty'


def route(args, record):
    """The HTTP request matching a CLI command: method, path, parameters, body."""
    robot = getattr(args, 'robot', None)
    if args.command == 'runtime':
        return 'GET', '/v1/runtime', {}, None
    if args.command == 'names' and args.action == 'find':
        return 'GET', '/v1/fields', {'robot': robot, 'text': args.text, 'limit': args.limit}, None
    if args.command == 'names':
        return 'GET', '/v1/names', {'robot': robot}, None
    if args.command == 'catalog':
        return 'GET', '/v1/catalog/' + args.kind, {'robot': robot}, None
    if args.command == 'schema':
        return 'GET', '/v1/schema', {'robot': robot}, None
    if args.command == 'search':
        return 'GET', '/v1/search', {'text': args.text, 'robot': robot}, None
    body = {'sql': record['sql'], 'max_rows': args.max_rows, 'max_bytes': args.max_bytes,
            'timeout_seconds': args.timeout_seconds}
    for flag in ('name', 'robot', 'session', 'source'):
        if getattr(args, flag, None):
            body[flag] = getattr(args, flag)
    return 'POST', '/v1/query', {}, body


def check_target(args):
    """Choose the local CLI and library or a shared server, never both."""
    if getattr(args, 'remote', None) is not None:
        if args.cli is not None or args.library is not None:
            raise ValueError('Use --remote or --cli with --library, not both')
        return remote.check_base(args.remote)
    if args.cli is None or args.library is None:
        raise ValueError('Supply --cli and --library, or --remote for a shared server')
    return None


def dispatch_remote(args, record, base, route_request, evidence):
    method, path, params, body = route_request(args, record)
    url = remote.address(base, path, params)
    record['command'] = [method, url]
    durable(evidence / (record['attempt_id'] + '-dispatch.json'),
            {**record, 'outcome': 'dispatch_pending'})
    status, text = remote.call(method, url, body, timeout=args.timeout_seconds + 30)
    record.update(stdout=text, http_status=status, exit_code=0 if 200 <= status < 300 else 1)
    try:
        record['response'] = json.loads(text)
    except ValueError:
        pass


def run(args, prepare=None, route_request=route):
    evidence = args.evidence.resolve()
    base = None
    try:
        base = check_target(args)
    except ValueError as error:
        target_error = str(error)
    else:
        target_error = None
    library = args.library.resolve() if args.library is not None else None
    if library is not None and (evidence == library or library in evidence.parents):
        raise ValueError('Evidence must be outside the library')
    evidence.mkdir(parents=True, exist_ok=True)
    record = dict(attempt_id=str(uuid.uuid4()), utc=datetime.datetime.now(
        datetime.timezone.utc).isoformat(), request={k: str(v) if isinstance(v, Path)
        else [str(item) if isinstance(item, Path) else item for item in v] if isinstance(v, list)
        else v for k, v in vars(args).items()}, command=[], sql=None, stdout='',
        stderr='', exit_code=None, response=None, outcome='setup_error')
    started = time.monotonic()
    mutating = args.command == 'import' or (args.command == 'history' and args.action in ('rerun', 'retry'))
    try:
        if target_error is not None:
            raise ValueError(target_error)
        if not 1 <= args.timeout_seconds <= 120:
            raise ValueError('timeout-seconds must be between 1 and 120')
        if base is not None:
            if args.command == 'names' and args.action == 'find' and (not args.robot or not args.text):
                raise ValueError('names find needs --robot and --text')
            if args.command == 'query':
                record['sql'] = args.sql if args.sql is not None else args.file.read_text(encoding='utf-8')
                if not 1 <= args.max_rows <= 1000000 or not 1 <= args.max_bytes <= 67108864:
                    raise ValueError('Use finite limits: 1..1000000 rows and 1..67108864 bytes')
            dispatch_remote(args, record, base, route_request, evidence)
            record['outcome'] = classify(record['exit_code'], record['response'],
                args.command == 'query' or (args.command == 'history' and args.action == 'rerun'))
            code = (record['response'] or {}).get('error', {}).get('code') if isinstance(record['response'], dict) else None
            if code in ('cancelled', 'timeout'):
                record['outcome'] = code
            if record['outcome'] == 'invalid_response' and mutating:
                record['outcome'] = 'uncertain'
        else:
            if not args.cli.is_absolute() or not args.cli.is_file():
                raise ValueError('Supply the absolute path to an existing Hawk Scope executable')
            if not args.library.is_absolute() or not library.is_dir() or not (library / 'catalog.sqlite').is_file():
                raise ValueError('Select an existing library containing catalog.sqlite; do not create one')
            command = [str(args.cli), '--library', str(library), '--timeout-seconds',
                       str(args.timeout_seconds), args.command]
            if args.command == 'names':
                command.append(args.action)
            if args.command == 'catalog':
                command.append(args.kind)
            if args.command == 'search':
                command.append(args.text)
            if getattr(args, 'robot', None):
                command += ['--robot', args.robot]
            if args.command == 'names' and args.action == 'find':
                if not args.robot or not args.text:
                    raise ValueError('names find needs --robot and --text')
                command += ['--limit', str(args.limit), args.text]
            if args.command == 'query':
                record['sql'] = args.sql if args.sql is not None else args.file.read_text(encoding='utf-8')
                if not 1 <= args.max_rows <= 1000000 or not 1 <= args.max_bytes <= 67108864:
                    raise ValueError('Use finite limits: 1..1000000 rows and 1..67108864 bytes')
                command += ['--sql', record['sql'], '--max-rows', str(args.max_rows),
                            '--max-bytes', str(args.max_bytes)]
                for flag in ('name', 'session', 'source'):
                    if getattr(args, flag, None):
                        command += ['--' + flag, getattr(args, flag)]
            if prepare is not None:
                command = prepare(args, record, command)
            record['command'] = command
            durable(evidence / (record['attempt_id'] + '-dispatch.json'),
                    {**record, 'outcome': 'dispatch_pending'})
            env = os.environ.copy()
            env.pop('HAWK_SCOPE_RUNTIME', None)
            result = subprocess.run(command, capture_output=True, text=True, encoding='utf-8',
                                    errors='replace', timeout=args.timeout_seconds, env=env)
            record.update(stdout=result.stdout, stderr=result.stderr, exit_code=result.returncode)
            try:
                record['response'] = json.loads(result.stdout)
            except (ValueError, TypeError):
                pass
            record['outcome'] = classify(result.returncode, record['response'],
                args.command == 'query' or (args.command == 'history' and args.action == 'rerun'))
            if record['outcome'] == 'invalid_response' and mutating:
                record['outcome'] = 'uncertain'
    except TimeoutError as error:
        record['outcome'] = 'uncertain' if mutating else 'timeout'
        record['diagnostic'] = str(error)
    except remote.Unreachable as error:
        record['outcome'] = 'setup_error'
        record['diagnostic'] = str(error)
    except subprocess.TimeoutExpired as error:
        record['outcome'] = 'uncertain' if mutating else 'timeout'
        for key in ('stdout', 'stderr'):
            value = getattr(error, key) or ''
            record[key] = value.decode('utf-8', errors='replace') if isinstance(value, bytes) else value
    except (OSError, ValueError) as error:
        record['diagnostic'] = str(error)
    finally:
        record['seconds'] = time.monotonic() - started
        path = evidence / (record['attempt_id'] + '.json')
        durable(path, record)
    return record, path


def report(record, path):
    """Print what the agent needs; the full record stays in the evidence file."""
    shown = {'evidence': str(path), 'outcome': record['outcome']}
    for key in ('command', 'sql', 'http_status', 'diagnostic', 'response'):
        if record.get(key) is not None:
            shown[key] = record[key]
    if record.get('response') is None and record.get('stderr'):
        shown['stderr'] = record['stderr'][-2000:]
    print(json.dumps(shown, ensure_ascii=False))


def main():
    record, path = run(parser().parse_args())
    report(record, path)
    return 0 if record['outcome'] in ('complete', 'empty', 'limited') else 1


if __name__ == '__main__':
    raise SystemExit(main())
