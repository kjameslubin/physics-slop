"""Compare informed and already selected inputs at the same stage, excluding selection cost."""
from pathlib import Path
import json,sys,tempfile
OUT=Path(__file__).resolve().parent
sys.path.insert(0,str(OUT.parent/'stream-transfer'))
import questions as q
saved=json.loads((q.PREV/'scores.json').read_text())
pool=[saved['policies'][int(i)] for i in saved['hits']['fixed'] if i.isdigit()]
previous=json.loads((OUT.parent/'stream-transfer/questions.json').read_text())
rows=[]
with tempfile.TemporaryDirectory() as d:
    for text in ['axxa',previous['original'][0]['data'],previous['informed']['data']]:
        r=q.label(q.predictions(pool,text.encode(),'x'),Path(d))
        r['surviving_indices']=[i for i,p in enumerate(pool) if q.execute(p,'x',data=text.encode())[0]==((r['answer']+'\n').encode(),r['status'])]
        assert len(r['surviving_indices'])==2
        rows.append(r)
assert len({tuple(r['surviving_indices']) for r in rows})==1
(OUT/'probes.json').write_text(json.dumps(rows,indent=2)+'\n')
print([(r['cost'],r['surviving_indices']) for r in rows])
