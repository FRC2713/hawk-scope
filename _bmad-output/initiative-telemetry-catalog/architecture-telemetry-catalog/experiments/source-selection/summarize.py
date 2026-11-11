"""Extract DuckDB 2 profiling metrics from retained profiles without rerunning queries."""
import json, statistics
from pathlib import Path
p=Path(__file__).resolve().parent
d=json.loads((p/'results.json').read_text())
assert d.get('all_backend_equivalence_checks_passed'), 'Wait for completed run'
for key,case in d['cases'].items():
    scope,variant=key.split('/')
    for s in case['samples']:
        prof=json.loads((p/f'profile-{scope}-{variant}-{s["rep"]}.json').read_text())
        s['engine_peak_buffer_bytes']=prof['system']['peak_buffer_memory']
        s['engine_peak_spill_bytes']=prof['system']['peak_temp_dir_size']
        s['total_bytes_read']=prof['io']['total_bytes_read']
        s['engine_reported_rows_scanned']=prof['query']['total_rows_scanned']
        s['rows_scanned']=None if variant.startswith('lake_') else prof['query']['total_rows_scanned']
        scans=[]
        def walk(n):
            e=n.get('extra_info',{})
            if 'SCAN' in n.get('type',''):
                scans.append({'type':n['type'],'rows':n.get('intermediate_rows'),'details':e})
            for child in n.get('children',[]):walk(child)
        for node in prof['operator']:walk(node)
        s['scans']=scans
        data_scans=[x for x in scans if 'Total Files Read' in x['details']]
        s['data_scan_emitted_rows']=sum(x['rows'] for x in data_scans)
        s['data_files_read']=sum(int(x['details']['Total Files Read']) for x in data_scans)
        assert s['data_scan_emitted_rows']=={'wpilog':22443,'hoot':2041661,'combined':2064104}[scope]
        assert s['data_files_read']=={'wpilog':1,'hoot':5,'combined':6}[scope]
    case['max_engine_buffer_mib']=max(s['engine_peak_buffer_bytes'] for s in case['samples'])/1024**2
    case['median_bytes_read']=statistics.median(s['total_bytes_read'] for s in case['samples'])
    case['rows_scanned']=list(set(s['rows_scanned'] for s in case['samples']))
d['profiling_note']='DuckDB 2 nested metrics extracted from retained JSON; buffer memory is engine memory, not process RSS. DuckLake reports zero total_rows_scanned despite emitting real rows; normalized to null, raw counter retained. Data-scan emitted rows and files are separately verified. Original run retained null legacy-format metric fields until this postprocessing.'
(p/'results.json').write_text(json.dumps(d,indent=2),encoding='utf-8')
for key,c in sorted(d['cases'].items()):
    print(key,'setup',round(c['median_setup_ms'],1),'query',round(c['median_query_ms'],1),'total',round(c['median_total_ms'],1),'buffer MiB',round(c['max_engine_buffer_mib'],1),'rows',c['rows_scanned'])
