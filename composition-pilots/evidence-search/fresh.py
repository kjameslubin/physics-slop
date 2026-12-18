"""Confirm query selection on new unpatched data with a matched passive control."""
from ask import *
DRAWS={'heldout':(81713411,49064087),'confirm':(27474991,56827201)}
def freeze():
    f.seal()
    files=['imports.py','ask.py','fresh.py','question-plan.md','../search-allocation/replication-lock.json',
        '../search-allocation/model.json','../search-allocation/confirm.py','../search-allocation/experiment.py',
        '../search-allocation/allocate.py']
    seal={k:digest(k) for k in files}
    if not (OUT/'questions-lock.json').exists():save('questions-lock.json',seal)
    assert read('questions-lock.json')==seal
def collect(spec):
    label,seed,flip=spec
    original=label=='heldout'
    make=f.make if original else f.confirm.varied
    if not original:f.allocate.Lane.collect=f.initial.collect
    else:f.allocate.Lane.collect=baseline
    weights=c.WEIGHTS
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        src=[make(root/str(i),seed,flip,i) for i in range(8)]
        ds=[v[0] for v in src]
        pending=[]
        for idx,(name,scope) in enumerate((n,s) for n in f.TEST for s in ('current','config')):
            ys=[f.reference(v,scope,name) for v in src[:6]]
            r=f.allocate.allocate(ds,ys,'learn',weights)
            log=dict(seed=seed,suite=label,flip=flip,scope=scope,task=name,initial=r)
            if not r['code']:
                pending.append((log,[]));continue
            qseed=random.Random(seed*100+idx).randrange(10**9)
            progs,cases,pred,query=ask_one(qseed,flip,src,ys,r['code'],root/('q'+str(idx)))
            choice=query['choice']
            # Lock the action before any oracle access.
            log['q']=query
            def winner(i):
                if i is None:return 0
                obs=f.reference(cases[i],scope,name)
                return next((j for j,val in enumerate(pred[i]) if val==obs),None)
            log['active']=winner(choice)
            # Offline expectation only. Each passive policy uses one label on
            # exactly the same tasks as the active policy.
            log['passive']=[winner(k) for k in range(len(cases))] if choice!=None else [0]
            pending.append((log,progs))
        tests=[make(root/str(i),seed,flip,i) for i in range(8,56)]
        tests.extend(f.stress.extra(root/('x'+str(i)),i,flip) for i in range(24))
        for v,progs in pending:
            if not progs:
                v.update(correct=False,revised=False,expected=0.);continue
            truth=[f.reference(x,v['scope'],v['task']) for x in tests]
            evaluated={0,v['active'],*v['passive']}
            ok={k:all(vm.visible(vm.execute(x[0],progs[k]),False)==y for x,y in zip(tests,truth))
                 for k in evaluated if k!=None}
            v.update(correct=ok[0],revised=ok.get(v['active'],False),
                     expected=sum(ok.get(j,False) for j in v['passive'])/len(v['passive']))
        return [v for v,_ in pending]
baseline=f.allocate.Lane.collect
if __name__=='__main__':
    freeze()
    jobs=[(k,s,b) for k,seeds in DRAWS.items() for s in seeds for b in (False,True)]
    with ProcessPoolExecutor(max_workers=4) as pool:rows=sum(pool.map(collect,jobs),[])
    freeze()
    save('fresh.json',rows)
    print(len(rows),sum(v['correct'] for v in rows),sum(v['expected'] for v in rows),sum(v['revised'] for v in rows))
