"""Keep all old action ties and insert the two path bindings last instead of first."""
from dual import *
from copy import copy
def go(a):
    group,seed,flip,kind=a
    original_policy=beam.policy
    original=original_policy(t.GROUPS[0],'recent')
    alt=copy(original)
    alt.lib=original.lib.copy()
    ops=original.lib['P']
    assert [x[2] for x in ops[:2]]==['f15','f14']
    alt.lib['P']=ops[2:]+ops[:2]
    assert alt.lib['P'][:-2]==original_policy((),'recent').lib['P']
    def modified(groups,mode):
        if groups==t.GROUPS[0] and mode=='recent':return alt
        return original_policy(groups,mode)
    beam.policy=modified
    rows=[]
    try:
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            if group=='original':
                demo,wit,_,tests=t.cases(root,seed,flip,kind,False,24)
                for k,fn in [('a',t.extra_cases),('b',t.more)]:
                    (root/k).mkdir()
                    tests+=fn(root/k,kind,flip,False)
                cases=demo+wit+tests
                pairs=[(task,None) for task,role in t.NEW.items() if role==kind]
            else:
                cases=[paired.make_case(root/str(i),seed+i,flip,i>=8) for i in range(56)]
                pairs=[(task,scope) for task in paired.KINDS for scope in ('config','current')]
            ds=[x[0] for x in cases]
            for name,scope in pairs:
                y=[t.reference(v,name) if scope is None else paired.answer(v,name,scope) for v in cases]
                r=evaluate('pair',ds[:6],y[:6],ds[6:8],ds[8:],y[8:])
                rows.append(dict(task=name,seed=seed,flip=flip,scope=scope,suite=group,runs={'last':r}))
    finally:beam.policy=original_policy
    return rows
if __name__=='__main__':
    jobs=[('original',s,f,k) for s in t.SEEDS for f in (False,True) for k in ('tree','notes','local','file')]
    jobs.extend((which,s,f,None) for which,seeds in [('matched',(2252381,7821601)),('fresh',(9391471,3127683))] for s in seeds for f in (False,True))
    with ProcessPoolExecutor(max_workers=3) as pool:rows=sum(pool.map(go,jobs),[])
    res={k:summ([x for x in rows if x['suite']==k]) for k in ('original','matched','fresh')}
    print(res)
    save('priority',dict(totals=res,rows=rows))
