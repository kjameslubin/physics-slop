"""Check the effect of scoring only complete, renderable expressions."""
from collections import Counter
from time import perf_counter
import json,random
import numpy as np
from world import ROOT,freeze,apply
from compare import build,SEEDS
from guide import features,prepare,scores

def find(cases,goal,ops,params,cap=10000,width=16,*,cache=True,finish=True):
    t=perf_counter()
    cost=Counter()
    wanted=prepare(goal)
    initial=tuple(x for x,_ in cases)
    args=tuple(a for _,a in cases)
    queue=[(initial,())]
    seen={initial}
    errors=set()
    answer=None
    def extend(xs,path):
        nonlocal answer
        if len(path)>=12:return
        for op in ops:
            if cost['attempts']>=cap or answer:return
            kind=type(xs[0])
            if cache and (kind,op) in errors:
                cost['skipped_type_errors']+=1
                continue
            cost['attempts']+=1
            val=apply(op,xs[0],args[0],cost)
            if val is None:
                errors.add((kind,op))
                continue
            cost['valid']+=1
            state=(val,)+tuple(apply(op,row,a,cost) for row,a in zip(xs[1:],args[1:]))
            if state in seen:continue
            seen.add(state)
            code=path+(op,)
            out=freeze(val)
            if finish and out is None:
                extend(state,code)
            elif out==goal[0] and tuple(map(freeze,state))==goal:
                answer=code
                return
            else:
                pool.append((state,code))
                vs.append(features(state,wanted))
    for _ in range(12):
        pool=[];vs=[]
        for xs,path in queue:
            extend(xs,path)
            if answer or cost['attempts']>=cap:break
        if answer or not pool or cost['attempts']>=cap:break
        vals=scores(vs,params)
        cost['scored']+=len(vals)
        queue=[pool[k] for k in sorted(range(len(pool)),key=vals.__getitem__,reverse=True)[:width]]
    return dict(work=dict(cost),seconds=perf_counter()-t,program=answer)

def main():
    cases,targets=build()
    langs=json.loads((ROOT/'blind.json').read_text())['operators']
    allops=list(dict.fromkeys(sum(langs.values(),[])))
    with np.load(ROOT/'ranker.npz',allow_pickle=False) as f:
        p=[f[f'arr_{i}'] for i in range(4)]
    result={}
    for strategy,params in [('heuristic',None),('neural',p)]:
        result[strategy]={}
        for name,vocab in langs.items():
            trials=[]
            for seed in SEEDS:
                rng=random.Random(seed)
                pri={op:rng.random() for op in allops}
                trials.append({k:find(cases,v,sorted(vocab,key=pri.get),params) for v,k in targets.items()})
                print(strategy,name,seed,[k for k,r in trials[-1].items() if r['program']],flush=True)
            result[strategy][name]=trials
    (ROOT/'complete.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':main()
