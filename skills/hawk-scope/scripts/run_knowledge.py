"""Knowledge CLI runner: fsync complete mutation input before dispatch; never blind-retry."""
import argparse
import hashlib
import json
import os
import subprocess
import uuid
from pathlib import Path


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--cli', required=True, type=Path)
    p.add_argument('--library', required=True, type=Path)
    p.add_argument('--evidence', required=True, type=Path)
    p.add_argument('--timeout-seconds', default=30, type=int)
    sub = p.add_subparsers(dest='command', required=True)
    for name in ('create', 'update'):
        sub.add_parser(name).add_argument('--request', required=True, type=Path)
    sub.add_parser('get').add_argument('--id', required=True)
    sub.add_parser('operation').add_argument('--operation-id', required=True)
    search = sub.add_parser('search')
    search.add_argument('--text', default='')
    search.add_argument('--robot')
    search.add_argument('--season', type=int)
    search.add_argument('--all', action='store_true')
    search.add_argument('--limit', default=20, type=int)
    return p


def durable(path, value):
    with path.open('x', encoding='utf-8') as output:
        json.dump(value, output, ensure_ascii=False, indent=2)
        output.write('\n')
        output.flush()
        os.fsync(output.fileno())


def bind_operation(evidence, library, action, request):
    """Bind each submitted operation atomically within this evidence directory."""
    identity = request['operation_id']
    library_key = os.path.normcase(str(library))
    binding = dict(library=library_key, action=action, request=request)
    key = hashlib.sha256(json.dumps([library_key, identity]).encode()).hexdigest()
    bindings = evidence / '.knowledge-operations'
    bindings.mkdir(exist_ok=True)
    path = bindings / (key + '.json')
    def check_binding():
        retained = json.loads(path.read_text(encoding='utf-8'))
        # JSON booleans and numbers are different inputs, unlike Python's True == 1.
        if json.dumps(retained, sort_keys=True) != json.dumps(binding, sort_keys=True):
            raise ValueError('Operation input changed. Use a new operation_id for corrected input; retain earlier attempts.')
    if path.exists():
        check_binding()
        return
    try:
        durable(path, binding)
    except FileExistsError:
        # An incomplete concurrent write fails closed; it cannot authorize dispatch.
        check_binding()


def run(args):
    library, evidence = args.library.resolve(), args.evidence.resolve()
    if evidence == library or library in evidence.parents:
        raise ValueError('Evidence must be outside the library')
    if not args.cli.is_absolute() or not args.cli.is_file():
        raise ValueError('Supply an absolute existing CLI path')
    if not args.library.is_absolute() or not (library / 'catalog.sqlite').is_file():
        raise ValueError('Select an existing library')
    if not 1 <= args.timeout_seconds <= 120:
        raise ValueError('Use a timeout between 1 and 120 seconds')
    attempt = evidence / str(uuid.uuid4())
    attempt.mkdir(parents=True, exist_ok=False)
    command = [str(args.cli), '--library', str(library), '--timeout-seconds', str(args.timeout_seconds), 'knowledge', args.command]
    mutation = args.command in ('create', 'update')
    request = None
    if mutation:
        with args.request.open('rb') as source:
            raw = source.read(1024 * 1024 + 1)
        if len(raw) > 1024 * 1024:
            raise ValueError('Knowledge request exceeds 1 MiB')
        request = json.loads(raw)
        if not isinstance(request, dict) or not request.get('operation_id'):
            raise ValueError('Provide a stable operation_id in the request')
        # Dispatch this immutable retained copy, never the potentially mutable original.
        durable(attempt / 'request.json', request)
        command += ['--request', str(attempt / 'request.json')]
    elif args.command == 'get':
        command += ['--id', args.id]
    elif args.command == 'operation':
        command += ['--operation-id', args.operation_id]
    else:
        command += ['--text', args.text, '--limit', str(args.limit)]
        if args.robot: command += ['--robot', args.robot]
        if args.season is not None: command += ['--season', str(args.season)]
        if args.all: command += ['--all']
    record = dict(command=command, request=request, outcome='uncertain' if mutation else 'error', response=None, stdout='', stderr='', exit_code=None)
    durable(attempt / 'dispatch.json', record)
    if mutation:
        try:
            bind_operation(evidence, library, args.command, request)
        except (OSError, ValueError, IndexError) as error:
            record.update(outcome='rejected', dispatched=False, diagnostic=str(error))
            durable(attempt / 'response.json', record)
            return record, attempt
    env = os.environ.copy()
    env.pop('HAWK_SCOPE_RUNTIME', None)
    try:
        result = subprocess.run(command, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=args.timeout_seconds, env=env)
        record.update(stdout=result.stdout, stderr=result.stderr, exit_code=result.returncode)
        response = json.loads(result.stdout)
        record['response'] = response
        if response.get('api_version') == 1:
            if response.get('ok') is True and result.returncode == 0:
                record['outcome'] = 'saved' if mutation else 'complete'
            elif response.get('ok') is False:
                code = response.get('error', {}).get('code')
                record['outcome'] = 'uncertain' if code == 'commit_uncertain' else 'rejected'
    except (subprocess.TimeoutExpired, OSError, ValueError) as error:
        record['diagnostic'] = str(error)
    durable(attempt / 'response.json', record)
    return record, attempt


def main():
    record, attempt = run(parser().parse_args())
    print(json.dumps({'evidence': str(attempt), **record}, indent=2))
    return 0 if record['outcome'] in ('saved', 'complete') else 1


if __name__ == '__main__':
    raise SystemExit(main())
