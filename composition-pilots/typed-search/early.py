"""Cost audit. Actually stop at one fit and add the newest-first no-pair control."""
from challenge import *
def early_job(job):
    seed,flip,kind=job
    book=load(f'new-{seed}.json')
    arms={k:book['arms'][k] for k in ('base','pair','chosen','recent')}
    arms['recent_base']=('recent',[])
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)
        demo,wit,_,tests=cases(path,seed,flip,kind,False,24)
        tests+=extra_cases(path,kind,flip,False)
        ds=[v[0] for v in demo]
        for name,which in NEW.items():
            if which!=kind:continue
            original=next(v['runs'] for v in book['rows'] if v['name']==name and v['flip']==flip)
            labels=[reference(v,name) for v in demo]
            runs={}
            tags=list(arms)
            random.Random(seed+len(name)+flip).shuffle(tags)
            for tag in tags:
                mode,calls=arms[tag]
                pp=policy(tuple(calls),mode)
                r=solve(pp,ds,labels,[v[0] for v in wit],192,BUDGET,16,1,pp.net is not None,mode=='both')
                if tag in original:
                    assert r['fits']==[{k:v for k,v in f.items() if k in ('at','code','raw')} for f in original[tag]['fits'][:1]]
                runs[tag]=r
            truth=[reference(v,name) for v in tests]
            for tag,r in runs.items():
                correct=False
                if r['fits']:
                    p=vm.compile_words(build()[0],r['fits'][0]['raw'])
                    correct=all(vm.visible(vm.execute(v[0],p),False)==y for v,y in zip(tests,truth))
                r['first']=correct
                r['charge']=r['attempts'] if correct else BUDGET
            results.append(dict(seed=seed,flip=flip,name=name,kind=kind,runs=runs))
    return results
if __name__=='__main__':
    freeze()
    jobs=[(s,f,k) for s in SEEDS for k in ('tree','notes','local','file') for f in (False,True)]
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=sum(pool.map(early_job,jobs),[])
    for t in rows[0]['runs']:print(t,totals(rows,t))
    save('early.json',rows)
