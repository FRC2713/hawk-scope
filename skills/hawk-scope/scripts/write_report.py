"""Render retained Hawk Scope evidence as bounded, offline HTML. No CLI calls."""
import argparse
import base64
import datetime
from decimal import Decimal, InvalidOperation, localcontext
import html
import json
import math
import os
from pathlib import Path
import re
import tempfile
import uuid

MAX_ROWS = 10000
MAX_BYTES = 16777216
# Retained stdout duplicates the typed response; bound parsing as well as output.
MAX_INPUT_BYTES = MAX_BYTES * 4


class ReportError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise ReportError(message)


def text(value):
    return html.escape(str(value), quote=True)


def exact(value):
    return json.dumps(value, ensure_ascii=True, allow_nan=False, separators=(',', ':'))


def nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def cell_valid(value, kind):
    if value is None:
        return True
    if kind.endswith('[]'):
        return isinstance(value, list) and all(cell_valid(v, kind[:-2]) for v in value)
    if 'BIGINT' in kind or 'HUGEINT' in kind or kind.startswith('DECIMAL'):
        pattern = r'-?\d+(?:\.\d+)?' if kind.startswith('DECIMAL') else r'-?\d+'
        return isinstance(value, str) and re.fullmatch(pattern, value) is not None
    if kind == 'BLOB':
        if not isinstance(value, str):
            return False
        try:
            base64.b64decode(value, validate=True)
            return True
        except ValueError:
            return False
    if kind in ('FLOAT', 'DOUBLE'):
        return (type(value) in (int, float) and math.isfinite(value)) or value in ('NaN', 'Infinity', '-Infinity')
    if kind in ('BOOLEAN',):
        return type(value) is bool
    if kind in ('TINYINT', 'SMALLINT', 'INTEGER', 'UTINYINT', 'USMALLINT', 'UINTEGER'):
        return type(value) is int
    return kind in ('VARCHAR', 'TEXT') and isinstance(value, str)


def validate(document):
    require(isinstance(document, dict), 'Supply a report JSON object.')
    for key in ('title', 'question'):
        require(nonempty(document.get(key)), f'Supply {key}.')
    require(isinstance(document.get('findings'), list) and all(nonempty(x) for x in document['findings']), 'Supply findings as text strings.')
    datasets = document.get('datasets')
    require(isinstance(datasets, list) and datasets, 'Supply at least one retained dataset.')
    count = 0
    libraries = []
    for index, dataset in enumerate(datasets):
        require(isinstance(dataset, dict), 'Each dataset must be an object.')
        require(nonempty(dataset.get('name')), 'Supply each dataset name.')
        record = dataset.get('evidence', {})
        require(isinstance(record, dict), 'Supply the complete retained helper envelope as evidence.')
        require(record.get('outcome') in ('complete', 'empty', 'limited'), 'Failed, cancelled or timed-out evidence cannot be reported. Retain inputs; do not rerun automatically.')
        require(nonempty(record.get('sql')), 'Retained evidence must include executed SQL.')
        request = record.get('request', {})
        require(isinstance(request, dict), 'Retain the execution request.')
        rerun = request.get('command') == 'history' and request.get('action') == 'rerun'
        require(request.get('command') == 'query' or rerun, 'Retain a query or explicit history rerun request; inspection and save retry are not datasets.')
        if rerun:
            source_id = record.get('source_history_id')
            inspection = record.get('history_inspection', {})
            inspected_response = inspection.get('response', {}) if isinstance(inspection, dict) else {}
            history = inspected_response.get('data', {}) if isinstance(inspected_response, dict) else {}
            require(nonempty(source_id) and request.get('id') == source_id,
                    'Retain the source history identity for rerun evidence.')
            require(isinstance(history, dict) and inspection.get('outcome') == 'complete'
                    and inspection.get('exit_code') == 0 and inspected_response.get('ok') is True
                    and inspected_response.get('api_version') == 1 and history.get('id') == source_id
                    and history.get('sql') == record['sql'], 'Retain the successful original history inspection and exact SQL.')
            require(history.get('limits') == {'rows': request.get('max_rows'), 'bytes': request.get('max_bytes')},
                    'Rerun limits must match the inspected execution.')
        require(all(type(request.get(k)) is int and request[k] > 0 for k in ('max_rows', 'max_bytes')), 'Retain actual request row and byte limits.')
        library = request.get('library')
        require(nonempty(library) and Path(library).is_absolute(), 'Supply the absolute contributing library path from the request.')
        libraries.append(Path(library))
        response = record.get('response', {})
        require(isinstance(response, dict) and response.get('ok') is True and response.get('api_version') == 1 and record.get('exit_code') == 0, 'Retain a successful version 1 query response and exit code.')
        data = response.get('data', {})
        require(isinstance(data, dict) and all(nonempty(data.get(k)) for k in ('run_id', 'snapshot_id')), 'Retain run_id and snapshot_id for every dataset.')
        if rerun:
            require(data['run_id'] != source_id, 'A rerun must have a new execution identity.')
        columns, rows = data.get('columns'), data.get('rows')
        require(isinstance(columns, list) and isinstance(rows, list), 'Retain ordered columns and row arrays.')
        count += len(rows)
        require(count <= MAX_ROWS, f'Report has {count} rows; maximum is {MAX_ROWS}. Narrow the query explicitly.')
        for column in columns:
            require(isinstance(column, dict) and isinstance(column.get('name'), str) and nonempty(column.get('logical_type')), 'Malformed column descriptor.')
            kind = column['logical_type']
            encoding = 'decimal-string' if any(k in kind for k in ('BIGINT', 'HUGEINT', 'DECIMAL')) else 'base64' if 'BLOB' in kind else 'json'
            require(column.get('encoding') == encoding, 'Preserve the CLI column encoding.')
        for row in rows:
            require(isinstance(row, list) and len(row) == len(columns), 'Rows must match ordered column descriptors.')
            require(all(cell_valid(v, c['logical_type']) for v, c in zip(row, columns)), 'Malformed typed value; preserve the CLI lossless encoding.')
        complete = data.get('complete')
        outcome = 'limited' if complete is False else 'complete' if rows else 'empty'
        require(type(complete) is bool and record['outcome'] == outcome, 'Outcome and retained rows/completeness disagree.')
        if not complete:
            reason = data.get('limit_reason', {})
            require(isinstance(reason, dict) and reason.get('kind') in ('rows', 'bytes') and type(reason.get('limit')) is int and reason['limit'] > 0, 'Limited evidence needs its actual limit reason and limit.')
        context = dataset.get('context', {})
        require(isinstance(context, dict), 'Supply explicit source context.')
        for key in ('scope', 'origins', 'continuity', 'alignment', 'uncertainty'):
            require(nonempty(context.get(key)), f'Dataset {index}: supply context.{key}; state unknown explicitly when unknown.')
        sources = context.get('sources')
        require(isinstance(sources, list) and sources, 'Supply all contributing sources, including aggregate inputs.')
        for source in sources:
            require(isinstance(source, dict), 'Each contributing source must be an object.')
            for key in ('robot_id', 'robot_name', 'session_id', 'session_name', 'recording_id', 'recording_name', 'source_id', 'source_name'):
                require(nonempty(source.get(key)), f'Contributing source needs {key}.')
            require(isinstance(source.get('field_ids'), list) and source['field_ids'] and all(nonempty(v) for v in source['field_ids']), 'Supply contributing field_ids.')
            path = source.get('library')
            require(nonempty(path) and Path(path).is_absolute(), 'Each source needs its absolute library path.')
            libraries.append(Path(path))
        charts = dataset.get('charts', [])
        require(isinstance(charts, list), 'Charts must be a list.')
        for chart in charts:
            require(isinstance(chart, dict), 'Each chart must be an object.')
            for key in ('title', 'x_label', 'y_label'):
                require(nonempty(chart.get(key)), f'Supply chart {key}, including clock/sequence and known units.')
            require(type(chart.get('x')) is int and 0 <= chart['x'] < len(columns), 'Select chart x by zero-based column position.')
            require(isinstance(chart.get('series'), list) and chart['series'], 'Select chart series by position.')
            for series in chart['series']:
                require(isinstance(series, dict) and nonempty(series.get('label')) and type(series.get('column')) is int and 0 <= series['column'] < len(columns), 'Each series needs label and zero-based column.')
    return libraries


def number(value, column):
    kind = column['logical_type']
    if kind.endswith('[]') or not any(k in kind for k in ('INT', 'DECIMAL', 'FLOAT', 'DOUBLE')) or value is None or isinstance(value, bool):
        return None
    try:
        result = Decimal(str(value))
        return result if result.is_finite() else None
    except InvalidOperation:
        return None


def chart_html(chart, data, dataset_index):
    # Summarize each selected column once, not every repeated series/row pair.
    # Memory scales with captured rows/columns, never their chart expansion.
    xs = [number(row[chart['x']], data['columns'][chart['x']]) for row in data['rows']]
    statistics = {}
    point_count = 0
    x_bounds = y_bounds = None
    # Every emitted point contains at least these literal UTF-8 bytes, even
    # before attributes, labels, coordinates, legends and the results table.
    minimum_point_bytes = len('<circle><title></title></circle>')
    for series in chart['series']:
        column = series['column']
        if column not in statistics:
            count, xb, yb = 0, None, None
            for x, row in zip(xs, data['rows']):
                y = number(row[column], data['columns'][column])
                if x is not None and y is not None:
                    count += 1
                    xb = (min(xb[0], x), max(xb[1], x)) if xb else (x, x)
                    yb = (min(yb[0], y), max(yb[1], y)) if yb else (y, y)
            statistics[column] = count, xb, yb
        count, xb, yb = statistics[column]
        point_count += count
        require(point_count * minimum_point_bytes <= MAX_BYTES,
                f'Chart alone requires at least {point_count * minimum_point_bytes} UTF-8 bytes; '
                f'maximum report size is {MAX_BYTES}. Narrow the query or chart selection explicitly.')
        if count:
            x_bounds = (min(x_bounds[0], xb[0]), max(x_bounds[1], xb[1])) if x_bounds else xb
            y_bounds = (min(y_bounds[0], yb[0]), max(y_bounds[1], yb[1])) if y_bounds else yb
    omitted = len(data['rows']) * len(chart['series']) - point_count

    def points():
        for series_index, series in enumerate(chart['series']):
            column = series['column']
            if not statistics[column][0]:
                continue
            for row_index, (x, row) in enumerate(zip(xs, data['rows'])):
                y = number(row[column], data['columns'][column])
                if x is not None and y is not None:
                    yield x, y, row_index, series_index, series
    yield '<figure><h3>' + text(chart['title']) + '</h3>'
    yield '<p>Coordinates are approximate; labels and Results retain exact values. Separate points do not imply continuity or synchronized clocks.</p>'
    yield f'<p>Omitted observations: {omitted} (null, nonnumeric or nonfinite selected coordinates).</p>'
    yield '<p>' + ' · '.join(f'{i + 1}: {text(s["label"])}' for i, s in enumerate(chart['series'])) + '</p>'
    if not point_count:
        yield '<p>No plottable data.</p></figure>'
        return
    def coordinate(value, bounds, start, length):
        with localcontext() as ctx:
            ctx.prec = 40
            lo, hi = bounds
            return start + (float((value - lo) / (hi - lo)) if lo != hi else .5) * length
    yield '<p>Vertical axis: ' + text(chart['y_label']) + '</p>'
    yield '<svg viewBox="0 0 900 420" role="img" aria-label="' + text(chart['title']) + '"><path d="M140 25 V350 H850" fill="none" stroke="currentColor"/>'
    yield '<text x="495" y="405" text-anchor="middle">' + text(chart['x_label']) + '</text>'
    yield f'<text x="140" y="375">{text(format(x_bounds[0], ".6g"))}</text><text x="850" y="375" text-anchor="end">{text(format(x_bounds[1], ".6g"))}</text><text x="130" y="45" text-anchor="end">{text(format(y_bounds[1], ".6g"))}</text><text x="130" y="350" text-anchor="end">{text(format(y_bounds[0], ".6g"))}</text>'
    for x, y, row_index, series_index, series in points():
        px, py = coordinate(x, x_bounds, 140, 710), coordinate(y, y_bounds, 350, -310)
        label = f'{series["label"]}; row {row_index}; x={exact(data["rows"][row_index][chart["x"]])}; y={exact(data["rows"][row_index][series["column"]])}'
        yield f'<circle cx="{px:.4f}" cy="{py:.4f}" r="5" fill="{["#135ea8", "#a53916", "#267345"][series_index % 3]}" data-dataset="{dataset_index}" data-row="{row_index}" data-x-column="{chart["x"]}" data-y-column="{series["column"]}"><title>{text(label)}</title></circle>'
        yield f'<text x="{px + 6:.4f}" y="{py - 6 - 14 * series_index:.4f}" font-size="12">{series_index + 1}</text>'
    yield '</svg><details><summary>Chart values</summary><ol>'
    for x, y, row_index, series_index, series in points():
        yield f'<li>{text(series["label"])} — row {row_index}: {text(chart["x_label"])} = {text(exact(data["rows"][row_index][chart["x"]]))}; {text(chart["y_label"])} = {text(exact(data["rows"][row_index][series["column"]]))}</li>'
    yield '</ol></details></figure>'


def render(document, created):
    yield '<!doctype html><html lang="en"><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'; base-uri \'none\'; form-action \'none\'"><meta name="viewport" content="width=device-width"><title>' + text(document['title']) + '</title><style>body{font:16px system-ui;margin:2rem auto;padding:0 1rem;max-width:1100px;color:#20252a;background:white}svg{width:100%;max-height:420px}table{border-collapse:collapse}td,th{padding:.4rem;border:1px solid #bcc5ce;text-align:left;white-space:pre-wrap}pre{white-space:pre-wrap;overflow-wrap:anywhere}.scroll{overflow:auto}.warning{border:2px solid #a53916;padding:1rem}details{margin:1rem 0}li{margin:.5rem 0}</style></head><body>'
    yield '<h1>' + text(document['title']) + '</h1><p>' + text(document['question']) + '</p><p>Created ' + text(created) + ' UTC</p><h2>Findings</h2><ul>'
    for finding in document['findings']:
        yield '<li>' + text(finding) + '</li>'
    yield '</ul>'
    for index, dataset in enumerate(document['datasets']):
        evidence, context = dataset['evidence'], dataset['context']
        data = evidence['response']['data']
        yield '<section><h2>' + text(dataset['name']) + '</h2><p>' + text(context['scope']) + '</p>'
        for source in context['sources']:
            yield '<p>' + text(' / '.join(source[k] for k in ('robot_name', 'session_name', 'recording_name', 'source_name'))) + '</p>'
        yield '<p>Outcome: ' + text(evidence['outcome']) + '; returned rows: ' + str(len(data['rows'])) + '</p>'
        if not data['complete']:
            yield '<p class="warning">Partial results. Actual query limit: ' + text(exact(data['limit_reason'])) + '. Findings cover only returned rows.</p>'
        if not data['rows']:
            yield '<p>No data.</p>'
        else:
            for chart in dataset.get('charts', []):
                yield from chart_html(chart, data, index)
        yield '<h3>Results</h3><div class="scroll"><table><thead><tr><th>Row</th>'
        for col_index, column in enumerate(data['columns']):
            yield '<th>' + text(column['name']) + f' [{col_index}]</th>'
        yield '</tr></thead><tbody>'
        for row_index, row in enumerate(data['rows']):
            yield f'<tr data-dataset="{index}" data-row="{row_index}"><th>{row_index}</th>'
            for value in row:
                yield '<td>' + text(exact(value)) + '</td>'
            yield '</tr>'
        yield '</tbody></table></div><details><summary>SQL and sources</summary><pre>' + text(evidence['sql']) + '</pre><pre>' + text(exact({'request': evidence['request'], 'run_id': data['run_id'], 'snapshot_id': data['snapshot_id'], 'context': context})) + '</pre></details></section>'
    yield '<details><summary>Exact evidence</summary><pre id="report-evidence">'
    for chunk in json.JSONEncoder(ensure_ascii=True, allow_nan=False, separators=(',', ':')).iterencode(document):
        yield text(chunk)
    yield '</pre></details></body></html>'


def destination(root, libraries):
    resolved_root = Path(root).resolve()
    target = (resolved_root / 'reports').resolve()
    for library in libraries:
        resolved = library.resolve()
        require(resolved_root != resolved and resolved not in resolved_root.parents, 'Output root must be outside every contributing library. Choose another --output-root.')
        require(target != resolved and resolved not in target.parents, 'Reports must be outside every contributing library. Choose another --output-root.')
    return target


def write_report(document, output_root=None):
    libraries = validate(document)
    root = Path.cwd() if output_root is None else Path(output_root)
    target = destination(root, libraries)
    target.mkdir(parents=True, exist_ok=True)
    created = datetime.datetime.now(datetime.timezone.utc)
    timestamp = created.strftime('%Y%m%dT%H%M%S%fZ')
    temporary, final = None, None
    try:
        with tempfile.NamedTemporaryFile(mode='wb', prefix='.report-', suffix='.tmp', dir=target, delete=False) as output:
            temporary = Path(output.name)
            size = 0
            for chunk in render(document, created.isoformat()):
                encoded = chunk.encode('utf-8')
                size += len(encoded)
                require(size <= MAX_BYTES, f'Report exceeds {MAX_BYTES} UTF-8 bytes (at least {size}). Narrow the query explicitly; retained evidence is unchanged.')
                output.write(encoded)
            output.flush()
            os.fsync(output.fileno())
        require(destination(root, libraries) == target and target.resolve() == target, 'Output path changed during rendering. Choose a stable output root and retry retained evidence.')
        for _ in range(10):
            candidate = target / f'report-{timestamp}-{uuid.uuid4().hex}.html'
            try:
                os.link(temporary, candidate)
                final = candidate
                break
            except FileExistsError:
                continue
        require(final is not None, 'Report filename collisions persisted. Retry retained evidence with a new output root.')
    except (OSError, ValueError) as error:
        raise ReportError(f'Report creation failed: {error}. Check output permissions/free space and hard-link support; retry the retained evidence without rerunning SQL.') from error
    finally:
        if temporary is not None:
            try:
                temporary.unlink()
            except OSError as error:
                raise ReportError(f'Temporary cleanup failed: {temporary}. Remove this nonfinal file when possible. Completed report: {final or "none"}. {error}') from error
    return final


def load_document(path):
    with Path(path).open('rb') as source:
        raw = source.read(MAX_INPUT_BYTES + 1)
    require(len(raw) <= MAX_INPUT_BYTES, f'Input exceeds {MAX_INPUT_BYTES} bytes. Narrow the query explicitly.')
    def invalid(value):
        raise ReportError(f'Invalid JSON numeric constant {value}; retain CLI string encodings.')
    return json.loads(raw, parse_constant=invalid)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--output-root', type=Path)
    args = parser.parse_args()
    try:
        path = write_report(load_document(args.input), args.output_root)
        print(json.dumps({'report': str(path)}))
        return 0
    except (OSError, ValueError, RecursionError) as error:
        print(json.dumps({'error': str(error), 'action': 'Keep the captured input; correct or narrow it explicitly and retry without rerunning SQL.'}))
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
