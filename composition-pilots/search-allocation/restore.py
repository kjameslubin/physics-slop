from engine import *
def job(args):
    suite,seed,flip,kind=args
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        if suite=='original':
            demo,wit,_,tests=t.cases(root,seed,flip,kind,False,24)
            for sub,fn in [('a',t.extra_cases),('b',t.more)]:
                (root/sub).mkdir()
                tests+=fn(root/sub,kind,flip,False)
            cases=demo+wit+tests
            goals=[(name,None,[t.reference(v,name) for v in cases]) for name,k in t.NEW.items() if k==kind]
        else:
            cases=[paired.make_case(root/str(i),seed+i,flip,i>=8) for i in range(56)]
            goals=[(name,s,[paired.answer(v,name,s) for v in cases]) for name in paired.KINDS for s in ('config','current')]
        ds=[v[0] for v in cases]
        for task,scope,y in goals:
            runs={}
            for mode in ('last','restore','first_restore'):
                r=basic(ds[:8],y[:6],mode)
                grade(r,ds[8:],y[8:])
                runs[mode]=r
            results.append(dict(suite=suite,seed=seed,flip=flip,task=task,scope=scope,runs=runs))
    return results
def key(v):return v['seed'],v['flip'],v['task'],v['scope']
if __name__=='__main__':
    t.freeze()
    prior={key(v):v['runs']['last'] for v in read(REVIEW/'priority.json')['rows']}
    jobs=[('original',s,f,k) for s in t.SEEDS for f in (False,True) for k in ('tree','notes','local','file')]
    jobs.extend(('matched',s,f,None) for s in (2252381,7821601) for f in (False,True))
    with ProcessPoolExecutor(max_workers=4) as pool:rows=sum(pool.map(job,jobs),[])
    for v in rows:
        a=prior[key(v)];b=v['runs']['last']
        assert all(a[k]==b[k] for k in ('code','charge','attempts','costs')),(key(v),a,b)
    totals={s:summarize([v for v in rows if v['suite']==s]) for s in ('original','matched')}
    write('restore.json',dict(totals=totals,rows=rows))
    print(totals)
