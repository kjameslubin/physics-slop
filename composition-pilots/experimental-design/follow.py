"""Diagnostic. Give every beam fit one more compatible terminal expansion."""
from protocol_api import *
import edits
def expand(seed_progs,ds,y):
    seen={tuple(vm.flattened(p)) for p in seed_progs}
    out=list(seed_progs);trials=0
    for p in seed_progs:
        for a in PAIR[p[-1][1]]:
            if a[1]!=a[0]:continue
            child=p+[a]
            raw=tuple(vm.flattened(child))
            if raw in seen:continue
            seen.add(raw);trials+=1
            if all(predict(d,child)==g for d,g in zip(ds,y)):out.append(child)
    return out,trials
def run(v):
    edits.DEPTH=8
    seed,flip,s=v['seed'],v['flip'],v['scope']
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        demos=[fixture(root/str(i),seed,i,flip,'scalar') for i in range(6)]
        ds=[x[0] for x in demos]
        ps=[vm.compile_words(PAIR,x) for x in v['search']['programs']]
        y=[target(x,s,'last') for x in demos]
        ps,n=expand(ps,ds,y)
        work=cost(ds)
        plans=prediction_bank(root/'q',ds[0],ps,seed*100+int(s=='config'),flip,read('deep-memory.json')['script'])
        checks=[protocol.test(root/('test'+str(i)),seed+54000,i,flip) for i in range(24)]
        valid,arms=evaluation(plans,ps,checks,s,target,TASKS['scalar'])
        return dict(seed=seed,scope=s,flip=flip,trials=n,cost=work,programs=[[a[2] for a in p] for p in ps],valid=valid,arms=arms)
if __name__=='__main__':
    seal()
    with ProcessPoolExecutor(max_workers=4) as pool:
        data=list(pool.map(run,read('scalar.json')['rows']))
    report('scalar-follow.json',data)
