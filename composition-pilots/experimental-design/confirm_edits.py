"""Fit from unlabeled predictions only, then seal before generating fresh fixtures."""
from protocol_api import *
from follow import expand
SEEDS=(9532742,48176234,53490076,31654008)
def credit(job):
    family,seed,flip,codes,scripts=job
    ps=[vm.compile_words(PAIR,x) for x in codes]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        d=fixture(root/'source',seed,0,flip,family)[0]
        where=focus(d,ps)
        cases=[mutate(root/str(j),d,where,script) for j,script in enumerate(scripts)]
        outputs=[tuple(predict(nd,p) for p in ps) for nd in cases]
        points,n=score(outputs,True)
        return dict(points=points,distinct=n,cost=cost(cases))
def train(pool):
    model={}
    for family,tag in [('lists','SS'),('counts','I'),('scalar','S')]:
        src='scalar-follow' if family=='scalar' else family
        records=read(src+'.json')['rows']
        scripts=[v['arms']['active']['info']['actions'] for v in records]
        jobs=[(family,r['seed'],r['flip'],r['programs'] if tag=='S' else r['search']['programs'],scripts) for r in records]
        details=list(pool.map(credit,jobs))
        points=list(map(sum,zip(*(x['points'] for x in details))))
        top=max(range(len(points)),key=lambda j:(points[j],-len(scripts[j])))
        model[tag]=dict(index=top,actions=scripts[top],credit=points,details=details)
    dump('typed.json',model)
def block(job):
    family,seed,flip=job
    model=read('typed.json')
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        ds=[fixture(root/str(i),seed,i,flip,family) for i in range(6)]
        wit=[f.paired.make_case(root/('w'+str(i)),seed+7100+i,flip,False) for i in range(2)]
        pending=[]
        for j,s in enumerate(('current','config')):
            target_names=TASKS[family]
            y=[target(v,s,target_names[0]) for v in ds]
            assert all([target(v,s,k) for v in ds]==y for k in target_names)
            ps,r=beam([v[0] for v in ds+wit],y)
            tag=y[0][0]
            if tag=='S':
                ps,n=expand([list(p) for p in ps],[v[0] for v in ds],y)
                r['follow']=n
                r['programs']=[[a[2] for a in p] for p in ps]
            assert ps
            folder=root/s
            plans={'fixed':fixed(folder/'fixed',ps,flip),'old':old_bank(folder/'old',ps,seed*100+j,flip)}
            for name,key in [('typed',tag),('list_script','SS')]:
                nd,pred,info=plan(folder/name,ds[0][0],ps,seed,'memory',model[key]['actions'])
                plans[name]=project_row(nd),pred,info
            pending.append((s,plans,r,ps))
        checks=[protocol.test(root/('test'+str(i)),seed+54000,i,flip) for i in range(24)]
        out=[]
        for s,plans,r,ps in pending:
            valid,arms=evaluation(plans,ps,checks,s,target,target_names)
            out.append(dict(family=family,scope=s,seed=seed,flip=flip,search=r,valid=valid,arms=arms))
    return out
def lock():
    seal()
    files=['confirm_edits.py','final-plan.md','typed.json','protocol_api.py','follow.py','lock.json',
           'lists.json','counts.json','scalar-follow.json']
    hashes={k:sha(k) for k in files}
    if not (HERE/'final-lock.json').exists():dump('final-lock.json',hashes)
    assert read('final-lock.json')==hashes
if __name__=='__main__':
    seal()
    with ProcessPoolExecutor(max_workers=4) as pool:
        if not (HERE/'final-lock.json').exists():train(pool)
        lock()
        for family in TASKS:
            rows=sum(pool.map(block,[(family,s,b) for s in SEEDS for b in (False,True)]),[])
            report('fresh-'+family+'.json',rows)
        lock()
