import random,json,hashlib
from tasks import PIPELINES,oracle,demos,raw_witness
from world import BASE,LEARNED,FUSED,ROOT,OLD,run
from search import search

CAP=140000
SEEDS=[14,52,90]
def build():
    cases=demos()
    outs={}
    for label,steps in PIPELINES.items():
        val=tuple(oracle(c,steps) for c in cases)
        assert val not in outs
        outs[val]=label
        assert tuple(run(raw_witness(steps),c)[0] for c in cases)==val,label
    return cases,outs

def fit():
    cases,outs=build()
    tests={'plain':BASE,'learned':BASE+LEARNED,'fused':BASE+FUSED}
    result={}
    for name,ops in tests.items():
        trials=[]
        for s in SEEDS:
            rng=random.Random(s)
            # Preserve the order of shared operators as the vocabulary changes.
            priority={k:rng.random() for k in BASE+LEARNED+FUSED}
            r=search(cases,outs,sorted(ops,key=priority.get),CAP)
            trials.append(r)
            print(name,s,r['depth'],r['work']['attempts'],r['unique'],round(r['seconds'],2),sorted(r['matched']),flush=True)
        result[name]=trials
    path=OLD/'results'/'library.json'
    out=dict(library_hash=hashlib.sha256(path.read_bytes()).hexdigest(),attempt_limit=CAP,
             seeds=SEEDS,operators=tests,search=result)
    (ROOT/'blind.json').write_text(json.dumps(out,indent=2)+'\n')
if __name__=='__main__':fit()
