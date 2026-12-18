from allocate import *
PRACTICE=(8100523,8101523,8102523,8103523,8104523,8105523)
def collect(job):
    seed,flip=job
    logs=[]
    with tempfile.TemporaryDirectory() as tmp:
        rows=[paired.make_case(Path(tmp)/str(i),seed+i,flip,i>=8) for i in range(24)]
        ds=[v[0] for v in rows]
        for name in paired.KINDS:
            for scope in ('current','config'):
                truth=[paired.answer(x,name,scope) for x in rows]
                r=allocate(ds[:8],truth[:6],'train')
                grade(r,ds[8:],truth[8:])
                logs.append(dict(seed=seed,flip=flip,task=name,scope=scope,run=r))
    return logs

def fit(rows):
    # A no-intercept paired logistic model is antisymmetric under exchanging lanes.
    examples=[]
    for r in rows:
        trial=r['run']
        if not trial['ok']:continue
        for event in trial['events']:
            a,b=event['x']
            examples.append((np.subtract(b,a),trial['winner']))
    x=np.array([item[0] for item in examples]);y=np.array([item[1] for item in examples])
    weights=np.zeros(x.shape[1])
    for _ in range(25):
        p=1/(1+np.exp(-x@weights))
        g=x.T@(p-y)+.25*weights
        h=(x.T*(p*(1-p)))@x+.25*np.eye(x.shape[1])
        weights-=np.linalg.solve(h,g)
    return dict(features=FEATURES,weights=weights.tolist(),events=len(y),
                in_sample_correct=int(np.sum((x@weights>0)==y)))
if __name__=='__main__':
    t.freeze()
    clock=perf_counter()
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=sum(pool.map(collect,[(s,bool(i%2)) for i,s in enumerate(PRACTICE)]),[])
    elapsed=perf_counter()-clock
    clock=perf_counter();model=fit(rows)
    model['fit_ms']=1000*(perf_counter()-clock)
    model['collect_seconds']=elapsed
    model['success']=sum(v['run']['ok'] for v in rows)
    model['attempts']=sum(v['run']['attempts'] for v in rows)
    model['inner']=sum(v['run']['costs']['inner'] for v in rows)
    print(model)
    write('model.json',model)
    write('training.json',rows)
