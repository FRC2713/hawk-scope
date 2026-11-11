"""Local fixture evidence using the existing WPILib reader; no source writes.
Run: uv run --with msgpack inspect_wpilog.py
"""
import collections
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path('../wpilog-parser/parser').resolve()))
from wpilib.datalog import DataLogReader

base = Path('C:/Users/wtoth/Downloads/2713_logs')
paths = sorted((base / 'Competition/MAREA/Q5').glob('*.wpilog'))
paths += sorted((base / 'Competition/MAREA/Q48').glob('*.wpilog'))
paths += [base / 'Practices/2024-W38/Log_24-09-18_14-06-58.wpilog']
reports = []
for path in paths:
    data = path.read_bytes()
    reader = DataLogReader(data)
    assert reader.isValid(), path
    iterator = iter(reader)
    active, fields = {}, []
    controls = collections.Counter()
    count = backwards = equal_adjacent = 0
    previous = None
    low = high = None
    unknown = 0
    for record in iterator:
        if record.isStart():
            start = record.getStartData()
            field = dict(entry=start.entry, name=start.name, type=start.type,
                         count=0, first=None, last=None)
            fields.append(field)
            active[start.entry] = field
            controls['start'] += 1
        elif record.isControl():
            controls['other'] += 1
            if record.isFinish():
                active.pop(record.getFinishEntry(), None)
        else:
            count += 1
            timestamp = record.timestamp
            low = timestamp if low is None else min(low, timestamp)
            high = timestamp if high is None else max(high, timestamp)
            if previous is not None:
                backwards += timestamp < previous
                equal_adjacent += timestamp == previous
            previous = timestamp
            field = active.get(record.entry)
            if field is None:
                unknown += 1
                continue
            field['count'] += 1
            methods = {'boolean':'getBoolean', 'int64':'getInteger',
                       'float':'getFloat', 'double':'getDouble', 'string':'getString'}
            # Preserve exact payload examples, even when a custom type is opaque.
            sample = dict(data_sequence=count-1, timestamp_us=timestamp,
                          payload_hex=bytes(record.data[:64]).hex(),
                          payload_bytes=len(record.data))
            if field['type'] in methods and len(record.data) < 1024:
                sample['value'] = getattr(record, methods[field['type']])()
            if field['first'] is None:
                field['first'] = sample
            field['last'] = sample
    reports.append(dict(path=str(path), sha256=hashlib.sha256(data).hexdigest(),
        bytes=len(data), version=reader.getVersion(), extra_header=reader.getExtraHeader(),
        data_records=count, control_records=dict(controls), unconsumed_tail_bytes=len(data)-iterator.pos,
        timestamp_min_us=low, timestamp_max_us=high, backwards_adjacent=backwards,
        equal_timestamp_adjacent=equal_adjacent, unknown_entry_records=unknown,
        declared_types=dict(collections.Counter(f['type'] for f in fields)), fields=fields))
    print(path.name, count, 'data records;', len(fields), 'entries;', len(data)-iterator.pos, 'tail bytes')
Path(__file__).with_name('wpilog-observations.json').write_text(json.dumps(reports, indent=2), encoding='utf-8')
