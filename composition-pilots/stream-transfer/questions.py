"""Reuse the old seven consistent programs. No retuning, just a different probe policy."""
import sys
from pathlib import Path
import json
import random
from collections import Counter
from statistics import median
from tempfile import TemporaryDirectory
ROOT=Path(__file__).resolve().parent
PREV=ROOT.parent/'grep-count'
sys.path.insert(0,str(PREV))
from engine import execute
from cases import put,utility

def predictions(policies,data,pat):
    results=[execute(p,pat,data=data) for p in policies]
    outs=[r[0] for r in results]
    n=Counter(outs)
    return dict(key=(max(n.values()),sum(x*x for x in n.values()),len(data)),cost=sum(r[1] for r in results),
                votes=sorted((k[0].decode().rstrip(),k[1],v) for k,v in n.items()),
                data=data.decode(),pattern=pat)

def label(rec,root):
    answer,status=utility(put(root,rec['data'].encode()),rec['pattern'],'fixed')
    return dict(rec,answer=answer.decode().rstrip(),status=status,
                survivors=sum(v for k,s,v in rec['votes'] if (k,s)==(answer.decode().rstrip(),status)))

def analyze():
    original=json.loads((PREV/'probes.json').read_text())['fixed']
    saved=json.loads((PREV/'scores.json').read_text())
    pool=[saved['policies'][int(i)] for i in saved['hits']['fixed'] if i.isdigit()]
    assert len(pool)==original['starting_version_space']==7
    result={'original':original['questions'],'original_selection_steps':sum(s['steps'] for s in original['selection'])}
    with TemporaryDirectory() as d:
        root=Path(d)
        # A single proposal by the assistant after seeing the prior task.
        result['informed']=label(predictions(pool,b'xxa\naxxx\naxxxxb','x'),root)
        rng=random.Random(38263)
        for budget in (1,8,32):
            rows=[]
            for seed in range(100):
                # Same alphabet, string-length interval and pattern set as the old generator.
                probes=[predictions(pool,''.join(rng.choices('\n.^axz',k=rng.randint(1,5))).encode(),
                                    rng.choice(['.','x','z','^a'])) for _ in range(budget)]
                winner=min(probes,key=lambda v:v['key'])
                r=label(winner,root)
                rows.append(dict(r,selection_steps=sum(v['cost'] for v in probes)))
            result[str(budget)]=dict(trials=rows,median_steps=median(r['selection_steps'] for r in rows),
                          same_survivors=sum(r['survivors']==2 for r in rows),
                          median_survivors=median(r['survivors'] for r in rows))
        print('proposal',result['informed'])
        print([(b,result[b]['median_steps'],result[b]['same_survivors'],result[b]['median_survivors']) for b in ('1','8','32')])
    (ROOT/'questions.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':analyze()
