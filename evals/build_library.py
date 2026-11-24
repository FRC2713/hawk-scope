"""Build the eval library: two robots, synthetic WPILogs with known answers.

Every field is generated from the piecewise definitions below, so the gold answers in
questions.json follow from them by hand. After importing, this script checks each gold
answer with the CLI so a decoder or schema change can't silently move the target.
"""
import argparse
import json
import struct
import subprocess
from pathlib import Path

STEP_US = 20_000
LENGTH_US = 60_000_000


def segments(t, table, default):
    """Value at time t (us) from [(start_s, end_s, value)], else default."""
    for start, end, value in table:
        if round(start * 1e6) <= t < round(end * 1e6):
            return value
    return default


# Per session: shooter flywheel (RPS, every 20 ms), battery (V, every 20 ms) and
# enabled (logged only when it changes, as robots usually do).
SESSIONS = {
    ('Hawk 2026', 'Qual 12'): dict(
        flywheel=lambda t: 91.5 if t == 32_000_000 else segments(t, [(10, 15, 60.0), (30, 35, 85.25)], 0.0),
        battery=lambda t: segments(t, [(31, 32.5, 10.6)], 12.4),
        enabled=[(0, False), (5, True), (20, False), (23, True), (50, False)]),
    ('Hawk 2026', 'Qual 27'): dict(
        flywheel=lambda t: segments(t, [(20, 40, 70.0)], 0.0),
        battery=lambda t: segments(t, [(20, 23.2, 10.9), (40, 41, 10.5)], 12.2),
        enabled=[(0, False), (2, True)]),
    ('Hawk 2026', 'Practice 1'): dict(
        flywheel=lambda t: segments(t, [(5, 50, 95.0)], 0.0),
        battery=lambda t: segments(t, [(5, 50, 10.2)], 12.6),
        enabled=[(0, True)]),
    # Same match label on another robot, with different answers.
    ('Hawk 2025', 'Qual 12'): dict(
        flywheel=lambda t: segments(t, [(10, 40, 99.0)], 0.0),
        battery=lambda t: segments(t, [(10, 20, 10.4)], 12.0),
        enabled=[(0, False), (3, True), (40, False)]),
}


def wpilog(path, session):
    def record(entry, timestamp, payload):
        return struct.pack('<BIIQ', 0x7f, entry, len(payload), timestamp) + payload

    def start(entry, name, kind):
        payload = struct.pack('<BI', 0, entry)
        for text in (name, kind, ''):
            payload += struct.pack('<I', len(text.encode())) + text.encode()
        return record(0, 0, payload)

    data = bytearray(b'WPILOG' + struct.pack('<HI', 0x100, 0))
    data += start(1, '/Shooter/FlywheelVelocityRPS', 'double')
    data += start(2, '/SystemStats/BatteryVoltage', 'double')
    data += start(3, '/DriverStation/Enabled', 'boolean')
    changes = {int(s * 1e6): v for s, v in session['enabled']}
    for t in range(0, LENGTH_US, STEP_US):
        data += record(1, t, struct.pack('<d', session['flywheel'](t)))
        data += record(2, t, struct.pack('<d', session['battery'](t)))
        if t in changes:
            data += record(3, t, struct.pack('<?', changes[t]))
    path.write_bytes(bytes(data))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path, help='New directory for logs and library')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    library = args.output / 'library'

    def cli(*arguments):
        result = subprocess.run([str(args.cli), '--library', str(library), *arguments],
                                capture_output=True, text=True, timeout=120)
        response = json.loads(result.stdout)
        assert result.returncode == 0 and response['ok'], (arguments, result.stdout, result.stderr)
        return response['data']

    robots = {}
    for (robot, label), session in SESSIONS.items():
        if robot not in robots:
            robots[robot] = cli('robot', 'create', '--name', robot, '--season', robot[-4:])['robot_id']
        path = args.output / f"{robot.replace(' ', '-')}-{label.replace(' ', '-')}.wpilog"
        wpilog(path, session)
        cli('import', '--robot', robots[robot], '--new-session', label, str(path))
    (args.output / 'robots.json').write_text(json.dumps(robots, indent=2), encoding='utf-8')
    check(cli, robots['Hawk 2026'])
    print(library)


def check(cli, robot):
    """Confirm the gold answers in questions.json against the imported library."""
    names = cli('names', 'discover', '--robot', robot)
    session = {s['label']: s['key'] for s in names['sessions']}
    relation = next(a['relation'] for a in names['analytical'])
    columns = {a['column'] for a in names['analytical']}
    flywheel = next(c for c in columns if 'Flywheel' in c and not c.endswith('_origin_time_us'))
    battery = next(c for c in columns if 'Battery' in c and not c.endswith('_origin_time_us'))
    enabled = next(c for c in columns if 'Enabled' in c and not c.endswith('_origin_time_us'))

    def one(sql):
        return cli('query', '--sql', sql)['rows']

    def where(label):
        return f"session_key = '{session[label]}'"

    gold = {q['id']: q['gold'] for q in json.loads((Path(__file__).parent / 'questions.json').read_text())}
    signals = relation.replace('observations.', 'signals.').replace('epochs.', 'signals.')
    observations = signals.replace('signals.', 'observations.')
    assert float(one(f'SELECT max("{flywheel}") FROM {signals} WHERE {where("Qual 12")}')[0][0]) == gold['max_shooter']['value']
    below = one(f'''WITH s AS (SELECT "{battery}" AS v, lead(source_time_us) OVER (ORDER BY source_time_us) - source_time_us AS d
                   FROM {signals} WHERE {where("Qual 27")}) SELECT sum(d) FILTER (WHERE v < 11) / 1e6 FROM s''')
    assert abs(float(below[0][0]) - gold['low_battery_time']['value']) < 1e-9
    means = dict(one(f'''SELECT session_key, avg("{battery}") FROM {signals}
                        WHERE session_key IN ('{session["Qual 12"]}', '{session["Qual 27"]}') GROUP BY 1'''))
    difference = float(means[session['Qual 12']]) - float(means[session['Qual 27']])
    assert abs(difference - gold['compare_battery']['difference']) < 1e-6
    rising = one(f'''SELECT count(*) FROM (SELECT "{enabled}" AS v, lag("{enabled}") OVER (ORDER BY source_time_us) AS p
                    FROM {observations} WHERE {where("Qual 12")} AND "{enabled}" IS NOT NULL) WHERE v AND NOT p''')
    assert int(rising[0][0]) == gold['enable_count']['value']
    at = one(f'''SELECT "{enabled}" FROM {signals} WHERE {where("Qual 12")} AND source_time_us <= 45000000
                ORDER BY source_time_us DESC LIMIT 1''')
    assert at[0][0] is gold['enabled_at']['value']


if __name__ == '__main__':
    main()
