"""Independent-recording and explicit-union checks identified by harness review."""
import json
from pathlib import Path
import duckdb
c=duckdb.connect(config={'threads':1,'memory_limit':'128MB'})
c.execute('CREATE TABLE s(origin VARCHAR,recording VARCHAR,segment INTEGER,t BIGINT,v DOUBLE)')
c.execute("INSERT INTO s VALUES ('wpilog','w1',0,0,10),('wpilog','w1',0,10,20),('hoot','h1',0,2,NULL),('hoot','h1',0,4,NULL),('hoot','h1',0,6,NULL)")
local=c.execute("SELECT count(*),avg(v) FROM s WHERE origin='wpilog'").fetchone()
union=c.execute("SELECT count(*),avg(v) FROM (SELECT last_value(v IGNORE NULLS) OVER(ORDER BY t ROWS UNBOUNDED PRECEDING) v FROM s)").fetchone()
assert local==(2,15.0) and union==(5,12.0),(local,union)
c.execute("INSERT INTO s VALUES ('wpilog','w2',0,5,NULL),('wpilog','w1',1,0,NULL)")
independent=c.execute("SELECT recording,segment,t,last_value(v IGNORE NULLS) OVER(PARTITION BY recording,segment ORDER BY t ROWS UNBOUNDED PRECEDING) v FROM s WHERE origin='wpilog' ORDER BY recording,segment,t").fetchall()
assert independent==[('w1',0,0,10.0),('w1',0,10,20.0),('w1',1,0,None),('w2',0,5,None)],independent
out={'passed':True,'wpilog_only':local,'explicit_union':union,'independent_recordings':independent,'assertions':['union cardinality differs from selected source','union changes sample-weighted mean','independent same-format recording does not inherit state','clock reset does not inherit state'],'limit':'Proposed query semantics fixture, not production view validation'}
(Path(__file__).parent/'extra-correctness.json').write_text(json.dumps(out,indent=2),encoding='utf-8')
print(json.dumps(out))
