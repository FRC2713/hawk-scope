"""Installed process/lock and combined archive checks; no product fault hooks."""
import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import shutil
import subprocess
import time
import uuid

from package_agent_skills import digest
from verify_agent_skills import objects


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')


@contextmanager
def writer_lock(library):
    # fs2 locks the whole file. A one-byte Windows range overlaps that lock.
    with (library / 'writer.lock').open('a+b') as lock:
        lock.seek(0)
        if os.name == 'nt':
            import msvcrt
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        try:
            yield
        finally:
            lock.seek(0)
            if os.name == 'nt':
                msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                fcntl.flock(lock, fcntl.LOCK_UN)


class Checks:
    def __init__(self, cli, library, output):
        self.cli, self.library, self.output = cli, library, output
        self.env = os.environ.copy()
        self.env.pop('HAWK_SCOPE_RUNTIME', None)
        self.operations, self.checks = [], []

    def command(self, arguments, library=None, timeout=30):
        return [str(self.cli), '--library', str(library or self.library),
                '--timeout-seconds', str(timeout), *map(str, arguments)]

    def call(self, *arguments, library=None, ok=True):
        lifecycle = arguments[0] in ('backup', 'restore') or arguments[:2] == ('history', 'recover')
        budget = 120 if lifecycle else 30
        command = self.command(arguments, library, timeout=budget)
        entry = dict(command=command, status='running', stdout=None, stderr=None, exit_code=None)
        self.operations.append(entry)
        write(self.output / 'operations.json', self.operations)
        started = time.monotonic()
        try:
            result = subprocess.run(command, cwd=self.output, env=self.env,
                                    capture_output=True, text=True, timeout=budget + 15)
            entry.update(stdout=result.stdout, stderr=result.stderr, exit_code=result.returncode)
            response = json.loads(result.stdout)
            assert response['ok'] == ok and (result.returncode == 0) == ok, entry
            entry['status'] = 'passed'
            return response
        except BaseException as error:
            entry.update(status='failed', error=str(error), error_type=type(error).__name__)
            if isinstance(error, subprocess.TimeoutExpired):
                def text(value):
                    return value.decode('utf-8', errors='replace') if isinstance(value, bytes) else value
                entry.update(stdout=text(error.stdout), stderr=text(error.stderr), timed_out=True)
            raise
        finally:
            entry['seconds'] = time.monotonic() - started
            write(self.output / 'operations.json', self.operations)

    def data(self, *arguments, **kwargs):
        return self.call(*arguments, **kwargs)['data']

    def passed(self, name):
        self.checks.append(name)
        write(self.output / 'checks.json', self.checks)

    @contextmanager
    def query_child(self, name, timeout):
        label = name + '-' + uuid.uuid4().hex
        command = self.command(['query', '--sql',
            'SELECT sum(i * 0.123456789) FROM range(1000000000000) t(i)', '--name', label], timeout=timeout)
        entry = dict(command=command, status='running')
        self.operations.append(entry)
        write(self.output / 'operations.json', self.operations)
        with (self.output / (name + '-stdout.json')).open('w') as stdout, (self.output / (name + '-stderr.log')).open('w') as stderr:
            child = subprocess.Popen(command, stdout=stdout, stderr=stderr, cwd=self.output, env=self.env)
            try:
                deadline = time.monotonic() + 25
                while time.monotonic() < deadline:
                    assert child.poll() is None, 'Query child exited before running snapshot'
                    records = self.data('history', 'search', '--text', label)['records']
                    running = [r for r in records if r['outcome'] == 'running' and r['snapshot_id']]
                    if running:
                        yield child, running[0]
                        break
                    time.sleep(.05)
                else:
                    raise AssertionError('Query child did not reach running snapshot')
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait(timeout=15)
                entry.update(exit_code=child.returncode, stdout_path=name + '-stdout.json',
                             stderr_path=name + '-stderr.log', status='finished')
                write(self.output / 'operations.json', self.operations)


def verify(cli, library, output):
    output.mkdir(parents=True, exist_ok=False)
    c = Checks(cli, library, output)
    write(output / 'verification.json', dict(status='running', executed_checks=0, executed_commands=0))
    try:
        _verify(c)
    except BaseException as error:
        write(output / 'verification.json', dict(status='failed', error=str(error),
            error_type=type(error).__name__, checks=c.checks, executed_checks=len(c.checks),
            executed_commands=len(c.operations), operations='operations.json'))
        raise


def _verify(c):
    library, output = c.library, c.output
    # The comparison verifier supplied real telemetry, explicit signal bindings and reviewed placement.
    robot = next(r['id'] for r in objects(c.data('catalog', 'robots')) if r['name'] == 'Comparison')
    with c.query_child('release-owner', 120) as (child, running):
        c.data('history', 'recover')
        assert c.data('history', 'get', '--id', running['id']) == running
        child.kill(); child.wait(timeout=15)
    c.data('history', 'recover')
    interrupted = c.data('history', 'get', '--id', running['id'])
    assert interrupted['outcome'] == 'interrupted' and interrupted['error']['code'] == 'outcome_unknown'
    assert interrupted['sql'] == running['sql'] and interrupted['snapshot_id'] == running['snapshot_id']
    assert interrupted['ended_ms'] is None
    c.passed('live owner preserved; killed owner interrupted with unknown outcome and original SQL/snapshot')

    before = c.data('history', 'search', '--limit', 100)
    sql = "SELECT 'initial-save must not execute'"
    with writer_lock(library):
        failed = c.call('query', '--sql', sql, ok=False)['error']
    assert failed['code'] == 'history_not_run' and failed['details']['sql'] == sql
    assert c.data('history', 'search', '--limit', 100) == before
    operation = failed['details']['history_save']['operation_id']
    assert failed['details']['history_save']['recovery_retained']
    retry_input = library / 'history-recovery' / (operation + '.json')
    retry_hash = digest(retry_input)
    retried = c.data('history', 'retry', '--operation-id', operation)
    assert retried['outcome'] == 'not_run' and retried['snapshot_id'] is None and retried['sql'] == sql
    assert digest(retry_input) == retry_hash
    assert len(c.data('history', 'search', '--limit', 100)['records']) == len(before['records']) + 1
    c.passed('initial-save failure prevents query; retained save retry produces only not_run')

    # Let a real bounded query time out while another process holds the writer lock.
    # This tests a post-query failure outcome independently of terminal persistence.
    with c.query_child('release-terminal-save', 8) as (child, terminal_running):
        with writer_lock(library):
            child.wait(timeout=35)
    response = json.loads((output / 'release-terminal-save-stdout.json').read_text())
    assert not response['ok'] and response['error']['code'] == 'timeout', response
    save = response['error']['details']['history_save']
    assert not save['saved'] and save['recovery_retained'], response
    assert c.data('history', 'get', '--id', terminal_running['id'])['outcome'] == 'running'
    terminal = c.data('history', 'retry', '--operation-id', save['operation_id'])
    assert terminal['outcome'] == 'timeout' and terminal['id'] == terminal_running['id']
    ledger = c.data('history', 'search', '--limit', 100)
    assert c.data('history', 'retry', '--operation-id', save['operation_id']) == terminal
    assert c.data('history', 'search', '--limit', 100) == ledger
    c.passed('post-query timeout and failed save are distinct; terminal retry is immutable and does not execute')

    queries = [f'SELECT * FROM memory.{kind}.robot_{robot} ORDER BY _hs_source_id,_hs_source_sequence'
               for kind in ('raw', 'analytical')]
    queries += ['SELECT * FROM catalog.signals ORDER BY id',
                'SELECT * FROM catalog.signal_aliases ORDER BY signal_id,name',
                'SELECT * FROM catalog.signal_fields ORDER BY signal_id,field_id',
                'SELECT * FROM catalog.alignments ORDER BY source_id,segment_id',
                'SELECT * FROM catalog.sessions ORDER BY id',
                'SELECT * FROM catalog.sources ORDER BY id']
    baseline = []
    for sql in queries:
        result = c.data('query', '--sql', sql)
        assert result['complete']
        baseline.append(dict(columns=result['columns'], rows=result['rows']))
    assert all(baseline[i]['rows'] for i in range(6)), 'Recovery fixture lacks telemetry/mapping/placement'
    result = c.data('query', '--sql', queries[0], '--robot', robot)
    rows = objects(result)
    note = dict(title='Release recovery evidence', claim='Exact source observations survive backup.',
        limits='Synthetic fixture only.', scope=dict(kind='robot', robot_id=robot),
        applicability_basis='Selected fixture robot', status='inferred', confirmation=None,
        evidence=[dict(kind='telemetry', excerpt='Captured typed raw rows.', attribution='Release verifier',
            captured_at='2026-11-15T00:00:00Z', limits='Fixture only', reference=str(output / 'unavailable-report.html'),
            telemetry=dict(sql=queries[0], run_id=result['run_id'], snapshot_id=result['snapshot_id'],
                robot_ids=[robot], session_ids=sorted({row['_hs_session_id'] for row in rows}),
                source_ids=sorted({row['_hs_source_id'] for row in rows}), columns=result['columns'], rows=result['rows'],
                is_excerpt=False, complete=True, outcome='complete', limits='Synthetic fixture'))])
    request = output / 'knowledge-request.json'
    write(request, dict(operation_id=str(uuid.uuid4()), note=note))
    original_note = c.data('knowledge', 'create', '--request', request)
    update = dict(operation_id=str(uuid.uuid4()), id=original_note['id'], expected_revision=original_note['revision'],
                  note={**note, 'limits': 'Revision two, synthetic fixture only.'})
    write(output / 'knowledge-update.json', update)
    committed_note = c.data('knowledge', 'update', '--request', output / 'knowledge-update.json')
    history = c.data('history', 'search', '--limit', 100)
    assert history.get('next') is None, 'Recovery fixture must fit a single bounded history page'
    retained = {p.name: digest(p) for p in (library / 'history-recovery').glob('*.json')}
    assert operation + '.json' in retained
    originals = {p.name: digest(p) for p in (library / 'originals').iterdir() if p.is_file()}
    archive = output / 'archive'
    c.data('backup', '--destination', archive)
    # Original loose inputs were already made unavailable by the comparison owner.
    # No report exists at the note's external reference.
    assert not (output / 'unavailable-report.html').exists()
    restored = output / 'restored-library'
    c.data('restore', '--backup', archive, library=restored)
    assert c.data('history', 'search', '--limit', 100, library=restored) == history
    assert c.data('knowledge', 'get', '--id', committed_note['id'], library=restored) == committed_note
    assert {p.name: digest(p) for p in (restored / 'history-recovery').glob('*.json')} == retained
    assert {p.name: digest(p) for p in (restored / 'originals').iterdir() if p.is_file()} == originals
    for sql, expected in zip(queries, baseline):
        actual = c.data('query', '--sql', sql, library=restored)
        assert actual['complete'] and dict(columns=actual['columns'], rows=actual['rows']) == expected
    before = c.data('history', 'search', '--limit', 100, library=restored)
    assert c.data('history', 'retry', '--operation-id', operation, library=restored) == retried
    assert c.data('history', 'search', '--limit', 100, library=restored) == before
    write(output / 'recovery-oracle.json', dict(queries=queries, typed_results=baseline, history=history,
        knowledge=committed_note, retry_inputs=retained, originals=originals))
    c.passed('combined restore preserves typed data, mappings, placement, history, knowledge revision and retry inputs; no automatic query')
    for kind in ('corrupt', 'unsupported'):
        bad = output / (kind + '-archive'); shutil.copytree(archive, bad)
        manifest_path = bad / 'manifest.json'
        manifest = json.loads(manifest_path.read_text())
        if kind == 'unsupported':
            manifest['format_version'] = 999
            write(manifest_path, manifest)
        else:
            with (bad / manifest['tables'][0]['file']['path']).open('ab') as file:
                file.write(b'corrupt')
        destination = output / (kind + '-destination')
        c.call('restore', '--backup', bad, library=destination, ok=False)
        assert not (destination / 'catalog.sqlite').exists(), 'Invalid restore published a library'
        c.passed(kind + ' archive refused without published catalog')
    write(output / 'verification.json', dict(status='passed', checks=c.checks,
        executed_checks=len(c.checks), executed_commands=len(c.operations),
        fault_injection='None. Lost acknowledgements/retention failure require separate core-test evidence.'))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('binary', 'library', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    verify(args.binary.resolve(), args.library.resolve(), args.output.resolve())
