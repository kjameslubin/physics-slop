from nested import *
from score import fmt

def run_cold(seed):
    e=Engine(seed)
    cases,_,_=stream(seed+SHIFT)
    policy=Policy(e,'random',seed)
    rows=[]
    for i in range(56,104):
        truth=cases[i][1]
        x=examples(seed+SHIFT,i)
        y=answer(truth,x)
        c=Bill()
        start=perf_counter()
        p,trace,stage,extra=solve(e,x,y,c,policy.actions)
        meta=policy.update(p,x,y,c)
        sec=perf_counter()-start
        rows.append(dict(index=i,program=p,trace=trace,steps=c.steps,seconds=sec,stage=stage,**meta))
    (DIR/f'cold-{seed}.json').write_text(json.dumps(rows,indent=1)+'\n')
    print(seed,sum(r['stage']==2 for r in rows),sum(r['steps'] for r in rows),flush=True)

def score_cold(seed):
    e=Engine(seed)
    cases,_,_=stream(seed+SHIFT)
    records=json.loads((DIR/f'cold-{seed}.json').read_text())
    pred=[]
    for r in records:
        i,p=r['index'],r['program']
        x=examples(seed+SHIFT,i,True)
        target=answer(cases[i][1],x)
        y=e.run(p,x).astype('int32') if p is not None else np.full(1024,-1,dtype='int32')
        pred.append(y)
        matches=int((y==target).sum())
        yield dict(seed=seed,i=i+1,program=fmt(p),success=int(matches>=.95*1024),
                   correct=matches,steps=r['steps'],seconds=r['seconds'],hit=int(r['stage']==2),
                   skills=len(r['library']),proposals=r['mining_proposals'])
    np.savez_compressed(DIR/f'pred-cold-{seed}.npz',y=np.stack(pred))
if __name__=='__main__':
    if sys.argv[1]=='fit':
        for seed in SEEDS:
            run_cold(seed)
    else:
        rows=[r for s in SEEDS for r in score_cold(s)]
        write('cold.csv',rows)
