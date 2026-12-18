"""Exploratory comparison of a library of prior edits with unselected edit paths."""
from protocol_api import *
def newbank(seed,lengths):
    rng=random.Random(seed+440011)
    return [[(rng.choice(OPS),rng.choice([0,1,-1,-2]),rng.randrange(2),rng.randrange(2))
            for _ in range(n)] for n in lengths]
def run(row):
    family,seed,flip,scope=(row[k] for k in ('family','seed','flip','scope'))
    ps=[vm.compile_words(PAIR,words) for words in row['search']['programs']]
    library=read('deep-memory.json')['candidates']
    result={}
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        d=fixture(root/'src',seed,0,flip,family)[0]
        where=focus(d,ps)
        for k,seqs in [('archived',library),('blind',newbank(seed,list(map(len,library))))]:
            t=perf_counter()
            nds=[mutate(root/(k+str(i)),d,where,s) for i,s in enumerate(seqs)]
            preds=[tuple(predict(nd,p) for p in ps) for nd in nds]
            splits,n=score(preds,True)
            j=max(range(len(splits)),key=splits.__getitem__)
            elapsed=(perf_counter()-t)*1000
            # Counterfactual answers for comparing every possible choice offline.
            ok=[]
            for nd,pred in zip(nds,preds):
                w=project_row(nd)
                ok.append([task for task,valid in row['valid'].items() if select(pred,target(w,scope,task)) in valid])
            result[k]=dict(choice=j,passed=ok[j],alternatives=ok,scores=splits,ms=elapsed,inner=cost(nds)['inner'])
        return dict(seed=seed,flip=flip,scope=scope,arms=result)
if __name__=='__main__':
    seal()
    with ProcessPoolExecutor(max_workers=4) as pool:
        for family in TASKS:
            rows=list(pool.map(run,read(family+'.json')['rows']))
            dump(family+'-bank.json',rows)
            for tag in ['archived','blind']:
                rr=[v['arms'][tag] for v in rows]
                print(family,tag,'active',sum(len(x['passed']) for x in rr),'individual',list(map(lambda v:sum(map(len,v)),zip(*(x['alternatives'] for x in rr)))),flush=True)
