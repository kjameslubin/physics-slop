"""Export a standalone interactive replay of the discovered and rejected programs."""
from fit import ROOT, batch
from reference import Teacher
from machine import Executable
import json,hashlib
rows,qs=batch('fit',721)
ref=Teacher(rows)
log=json.loads((ROOT/'frozen.json').read_text())
report=json.loads((ROOT/'results.json').read_text())
assert report['frozen_sha256']==hashlib.sha256((ROOT/'frozen.json').read_bytes()).hexdigest()
data=dict(rows=rows,answers={i:ref.run(i) for i in qs},rounds=log['rounds'],example=report['example'],
          times=report['medians'],n=report['queries'],exact=report['exact'],size=report['benchmark_queries'])
for r in data['rounds']:
    m=Executable(rows,r['program'])
    r['count']=sum(m.run(q)==data['answers'][q] for q in qs)
assert data['rounds'][3]['count']==len(qs)
html=(ROOT/'template.html').read_text()
(ROOT/'replay.html').write_text(html.replace('/*RECORDS*/',json.dumps(data,separators=(',',':'))))
