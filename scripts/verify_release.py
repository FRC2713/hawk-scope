"""Compose bounded installed checks. Successful automation never completes human acceptance."""
import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import traceback

from package_agent_skills import digest
from verify_agent_skills import check_package

SCRIPTS = Path(__file__).resolve().parent


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')


def external_output(output, roots):
    output = output.resolve()
    for root in roots:
        root = root.resolve()
        if output == root or root in output.parents or output in root.parents:
            raise ValueError('Evidence must be separate from checkout and package directories')
    if output.exists():
        raise FileExistsError('Evidence directory must be new; retain earlier attempts')
    return output


def pending_acceptance(application, skills):
    identity = dict(application_manifest_sha256=digest(application / 'package-manifest.json'),
                    skill_manifest_sha256=digest(skills / 'package-manifest.json'))
    common = dict(status='pending', tester=None, date=None, os=None, display_scaling=None,
                  evidence=[], **identity)
    return dict(status='blocked: person-performed Windows acceptance is pending',
        agents={agent: dict(**common, version=None, loading_evidence=None,
            phases=[dict(phase=p, status='pending', conversation=None, commands=None, answer=None,
                         independent_reviewer=None, independent_sql_and_answer_review=None)
                    for p in (0, 1, 2, 3, 4, 6, 5)]) for agent in ('codex', 'claude')},
        offline_browser=dict(**common, browser_version=None, network_block_evidence=None,
            moved_report=None, cli_and_library_unavailable=None, console_and_network_log=None),
        windows_native=dict(**common, prior_3_7='pending', steps={step:'pending' for step in
            ('comparison exact values and raw preservation', 'reviewed alignment and uncertainty',
             'changed inputs and Previous result identity', 'cancellation', 'SQL edit protection',
             'history inspect then explicit linked rerun', 'knowledge read-only scopes and retry filters',
             'concurrent CLI changes and recoverable write failure', 'close/reopen')}),
        independent_final_review=dict(**common, package_mapping=None, outstanding_claims=None),
        platforms={name:dict(status='not run', tester=None, date=None, build=None, runtime=None,
            packaging=None, native=None, evidence=[]) for name in
            ('Windows clean host', 'Linux x64', 'macOS Apple Silicon')})


def run(args):
    app, skills = args.application.resolve(), args.skills.resolve()
    out = external_output(args.output, [app, skills, SCRIPTS.parent])
    out.mkdir(parents=True)
    report = dict(status='running', started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
        environment=dict(python=sys.version, interpreter=sys.executable, os=platform.platform(),
                         runtime_override='removed', bytecode='disabled'), phases=[],
        human_acceptance='pending; automation does not satisfy it', release_accepted=False)
    write(out / 'verification.json', report)
    env = os.environ.copy(); env.pop('HAWK_SCOPE_RUNTIME', None)
    env['PYTHONDONTWRITEBYTECODE'] = '1'
    try:
        report['packages'] = {name:dict(directory=str(path), manifest_sha256=digest(path / 'package-manifest.json'),
                                      manifest=check_package(path)) for name, path in [('application',app),('skills',skills)]}
        if report['packages']['application']['manifest'].get('build_evidence') is None:
            raise ValueError('Application lacks separate executable build provenance; repackage with --build-evidence')
        write(out / 'acceptance.json', pending_acceptance(app, skills))
        write(out / 'verification.json', report)

        def phase(name, command, timeout=1800):
            record = dict(name=name, status='running', command=list(map(str,command)),
                          executed_phase_commands=0, log=name + '.log')
            report['phases'].append(record); write(out / 'verification.json', report)
            try:
                with (out / record['log']).open('x', encoding='utf-8') as log:
                    result = subprocess.run(record['command'], cwd=out, env=env,
                                            stdout=log, stderr=subprocess.STDOUT, timeout=timeout)
                record.update(exit_code=result.returncode, executed_phase_commands=1)
                if result.returncode:
                    raise RuntimeError(f'{name} failed; see {out / record["log"]}')
                record['status'] = 'passed'
            except BaseException as error:
                record.update(status='failed', error=str(error)); raise
            finally:
                write(out / 'verification.json', report)

        if os.name != 'nt':
            raise RuntimeError('This Windows handoff requires PowerShell comparison fixtures; other platforms remain separate obligations')
        powershell = shutil.which('pwsh') or shutil.which('powershell')
        if not powershell:
            raise RuntimeError('PowerShell is required for bundled installed/comparison checks')
        for name in ('installed', 'comparisons'):
            phase(name, [powershell, '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File',
                app / 'verification' / ('verify-' + name + '.ps1'), '-PackageDirectory', app,
                '-EvidenceDirectory', out / name])
        for name, script in [('skills','verify_agent_skills.py'), ('reports','verify_reports.py'),
                             ('knowledge','verify_knowledge.py'), ('journeys','verify_agent_journeys.py')]:
            phase(name, [sys.executable, '-B', SCRIPTS / script, '--application', app,
                         '--skills', skills, '--output', out / name])
        cli = app / 'hawk-scope.exe'
        phase('native-fixture', [sys.executable, '-B', SCRIPTS / 'verify_knowledge_viewer.py',
                                '--binary', cli, '--output', out / 'native-fixture'])
        phase('recovery', [sys.executable, '-B', SCRIPTS / 'verify_release_recovery.py',
             '--binary', cli, '--library', out / 'comparisons/library', '--output', out / 'recovery'])
        # Do not let imports or verification silently change either delivered package.
        check_package(app); check_package(skills)
        report['fixture_sha256'] = {p.relative_to(out).as_posix():digest(p) for p in out.rglob('*')
            if p.is_file() and (p.suffix in ('.wpilog','.hoot') or p.name in ('oracle.json','recovery-oracle.json'))
            and 'originals' not in p.parts and 'archive' not in p.parts}
        report.update(status='deterministic checks passed; human acceptance pending',
                      executed_phase_commands=sum(p['executed_phase_commands'] for p in report['phases']))
    except BaseException as error:
        report.update(status='failed', error=str(error), traceback=traceback.format_exc())
        raise
    finally:
        write(out / 'verification.json', report)
    print(out)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('application', 'skills', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    run(parser.parse_args())
