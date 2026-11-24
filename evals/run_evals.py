"""Ask headless Claude Code the eval questions in three modes and grade the answers.

Modes: local (skill + CLI), remote (skill helpers against `serve`, no CLI given) and
mcp (only the server's /mcp tools, as claude.ai would see them). Each run gets a fresh
workspace with no gold answers in it. Results land in the output directory.
"""
import argparse
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
QUESTIONS = json.loads((Path(__file__).parent / 'questions.json').read_text(encoding='utf-8'))
INSTRUCTION = ('End your reply with one line: ANSWER: <json>, where <json> is {"value": ...} '
               'holding a number, true or false, a session label, or "not_available" when the '
               'data can\'t answer the question. For a comparison, also include "difference".')
SKILL_TOOLS = ['Bash(python *)', 'Bash(python3 *)', 'Bash(py *)', 'Read', 'Glob', 'Grep', 'Skill']


def free_port():
    with socket.socket() as s:
        s.bind(('127.0.0.1', 0))
        return s.getsockname()[1]


def grade(question, text):
    found = re.findall(r'ANSWER:\s*(\{.*\})', text or '')
    if not found:
        return False, None
    try:
        answer = json.loads(found[-1])
    except json.JSONDecodeError:
        return False, found[-1]
    value, gold = answer.get('value'), question['gold']
    try:
        if question['check'] == 'number':
            return abs(float(value) - gold['value']) <= question['tolerance'], answer
        if question['check'] == 'boolean':
            return value is gold['value'], answer
        if question['check'] == 'not_available':
            return value == 'not_available', answer
        if question['check'] == 'label_and_difference':
            return (str(value).strip().lower() == gold['value'].lower()
                    and abs(float(answer.get('difference')) - gold['difference']) <= question['tolerance']), answer
    except (TypeError, ValueError):
        return False, answer
    raise ValueError(question['check'])


def run_one(mode, question, args, server, token, python_dir):
    workspace = args.output / mode / question['id']
    workspace.mkdir(parents=True)
    command = [args.claude, '-p', '--output-format', 'stream-json', '--verbose', '--model', args.model,
               '--setting-sources', 'project', '--no-session-persistence', '--strict-mcp-config']
    env = {**os.environ, 'PATH': python_dir + os.pathsep + os.environ['PATH']}
    env.pop('HAWK_SCOPE_TOKEN', None)
    if mode == 'mcp':
        config = {'mcpServers': {'hawk-scope': {'type': 'http', 'url': server + '/mcp',
                                                'headers': {'Authorization': 'Bearer ' + token}}}}
        (workspace / 'mcp.json').write_text(json.dumps(config), encoding='utf-8')
        command += ['--mcp-config', str(workspace / 'mcp.json'), '--tools', '',
                    '--allowedTools', 'mcp__hawk-scope']
        connection = 'Use the Hawk Scope connector for the team\'s robot telemetry.'
    else:
        shutil.copytree(ROOT / 'skills/hawk-scope', workspace / '.claude/skills/hawk-scope',
                        ignore=shutil.ignore_patterns('__pycache__'))
        command += ['--tools', 'Bash,Read,Write,Edit,Glob,Grep,Skill', '--permission-mode', 'acceptEdits',
                    '--allowedTools', *SKILL_TOOLS]
        if mode == 'local':
            connection = f'Hawk Scope CLI: {args.cli.resolve()}\nLibrary: {args.library.resolve()}'
        else:
            connection = f'Hawk Scope shared server: {server} (token in HAWK_SCOPE_TOKEN)'
            env['HAWK_SCOPE_TOKEN'] = token
    prompt = f"{connection}\n\n{question['question']}\n\n{INSTRUCTION}"
    started = time.monotonic()
    try:
        result = subprocess.run(command, input=prompt, cwd=workspace, env=env, capture_output=True,
                                text=True, encoding='utf-8', timeout=args.timeout)
        stdout, status = result.stdout, result.returncode
        (workspace / 'stderr.txt').write_text(result.stderr, encoding='utf-8')
    except subprocess.TimeoutExpired as error:
        stdout, status = error.stdout or '', 'timeout'
        if isinstance(stdout, bytes):
            stdout = stdout.decode('utf-8', 'replace')
    seconds = round(time.monotonic() - started, 1)
    (workspace / 'transcript.jsonl').write_text(stdout, encoding='utf-8')
    tools, denied, final, cost, turns = [], 0, None, None, None
    for line in stdout.splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get('subtype') == 'permission_denied':
            denied += 1
        elif event.get('type') == 'assistant':
            tools += [b['name'] for b in event['message'].get('content', []) if b.get('type') == 'tool_use']
        elif event.get('type') == 'result':
            final, cost, turns = event.get('result'), event.get('total_cost_usd'), event.get('num_turns')
    correct, answer = grade(question, final)
    record = dict(mode=mode, id=question['id'], correct=correct, answer=answer, gold=question['gold'],
                  tool_calls=len(tools), budget=question['budget'], within_budget=len(tools) <= question['budget'], denied=denied,
                  tools=tools, seconds=seconds, cost_usd=cost, turns=turns, exit=status)
    (workspace / 'result.json').write_text(json.dumps(record, indent=2), encoding='utf-8')
    print(f"{mode:6} {question['id']:18} {'PASS' if correct else 'FAIL'} calls={len(tools):3} "
          f"budget={question['budget']} denied={denied} {seconds}s ${cost}", flush=True)
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', required=True, type=Path)
    parser.add_argument('--library', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path, help='New directory for results')
    parser.add_argument('--modes', default='local,remote,mcp')
    parser.add_argument('--questions', help='Comma-separated question ids; all by default')
    parser.add_argument('--model', default='sonnet')
    parser.add_argument('--claude', default=shutil.which('claude') or 'claude')
    parser.add_argument('--parallel', type=int, default=3)
    parser.add_argument('--timeout', type=int, default=900)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    wanted = set(args.questions.split(',')) if args.questions else None
    questions = [q for q in QUESTIONS if not wanted or q['id'] in wanted]
    modes = args.modes.split(',')
    token = None
    server = None
    process = None
    if {'remote', 'mcp'} & set(modes):
        created = subprocess.run([str(args.cli), '--library', str(args.library), 'token', 'create',
                                  '--name', 'evals'], capture_output=True, text=True, check=True)
        token = json.loads(created.stdout)['data']['secret']
        server = f'http://127.0.0.1:{free_port()}'
        process = subprocess.Popen([str(args.cli), '--library', str(args.library), 'serve', '--listen',
                                    server.removeprefix('http://')],
                                   stdout=subprocess.DEVNULL, stderr=open(args.output / 'server.log', 'w'))
        for _ in range(150):
            try:
                urllib.request.urlopen(server + '/.well-known/oauth-protected-resource', timeout=1).read()
                break
            except OSError:
                time.sleep(0.2)
    python_dir = str(Path(sys.executable).parent)
    try:
        with ThreadPoolExecutor(args.parallel) as pool:
            jobs = [pool.submit(run_one, m, q, args, server, token, python_dir) for q in questions for m in modes]
            records = [j.result() for j in jobs]
    finally:
        if process:
            process.terminate()
            process.wait(timeout=30)
    summary = {}
    for mode in modes:
        mine = [r for r in records if r['mode'] == mode]
        summary[mode] = dict(passed=sum(r['correct'] for r in mine), total=len(mine),
                             within_budget=sum(r['within_budget'] for r in mine),
                             denied=sum(r['denied'] for r in mine),
                             median_calls=sorted(r['tool_calls'] for r in mine)[len(mine) // 2],
                             cost_usd=round(sum(r['cost_usd'] or 0 for r in mine), 2))
    (args.output / 'results.json').write_text(json.dumps(dict(model=args.model, summary=summary,
                                                              runs=records), indent=2), encoding='utf-8')
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
