from collections import Counter
from time import perf_counter
from pathlib import Path
import json,random
import numpy as np
from world import ROOT,freeze,apply
from compare import build,SEEDS
from guide import prepare,features,scores,train

def beam(cases,goal,ops,params,width=16,cap=10000):
    t=perf_counter()
    cost=Counter()
    wanted=prepare(goal)
    initial=tuple(x for x,_ in cases)
    args=tuple(a for _,a in cases)
    queue=[(initial,())]
    seen={initial}
    answer=None
    for layer in range(12):
        pool=[];vs=[]
        for xs,path in queue:
            for op in ops:
                if cost['attempts']>=cap:break
                cost['attempts']+=1
                x=apply(op,xs[0],args[0],cost)
                if x is None:continue
                cost['valid']+=1
                value=(x,)+tuple(apply(op,row,a,cost) for row,a in zip(xs[1:],args[1:]))
                if value in seen:continue
                seen.add(value)
                code=path+(op,)
                if freeze(x)==goal[0] and tuple(map(freeze,value))==goal:
                    answer=code
                    break
                pool.append((value,code))
                vs.append(features(value,wanted))
            if answer:break
        if answer or not pool or cost['attempts']>=cap:break
        vals=scores(vs,params)
        cost['scored']+=len(vals)
        queue=[pool[k] for k in sorted(range(len(pool)),key=vals.__getitem__,reverse=True)[:width]]
    return dict(work=dict(cost),seconds=perf_counter()-t,program=answer)

def main():
    start=perf_counter()
    p,n=train()
    np.savez(ROOT/'ranker.npz',*p)
    result=dict(samples=n,parameters=sum(a.size for a in p),training_seconds=perf_counter()-start,runs={})
    print('training',result,flush=True)
    cases,targets=build()
    langs=json.loads((ROOT/'blind.json').read_text())['operators']
    allops=list(dict.fromkeys(sum(langs.values(),[])))
    for strategy,params in [('heuristic',None),('neural',p)]:
        result['runs'][strategy]={}
        for name,vocab in langs.items():
            trials=[]
            for seed in SEEDS:
                rng=random.Random(seed)
                pri={op:rng.random() for op in allops}
                trials.append({k:beam(cases,v,sorted(vocab,key=pri.get),params) for v,k in targets.items()})
                print(strategy,name,seed,[k for k,r in trials[-1].items() if r['program']],flush=True)
            result['runs'][strategy][name]=trials
    (ROOT/'directed.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':main()
