from qsets import task,patterns,review_case,SEEDS,ORDER,oracle,unix
from qplan import plan,banks
from seal import confirmed
from core import *

def run_one(t,seed,j,bank,fixed,w,lib):
    choices=engine.pack(lib,ORDER+997*j)
    path,queries=plan(t.demos,t.goals,choices,w,seed*1000+j,bank,fixed)
    modes=list(queries)
    random.Random(seed+j).shuffle(modes)
    base=path['six']
    path['outcomes']={}
    for mode in modes:
        q=queries[mode]
        assert q not in t.demos and q not in t.guards
        start=time_ms()
        y=oracle(*q,t.code)
        oracle_ms=time_ms()-start
        result=fit(t.demos+(q,),t.goals+(y,),choices,w)
        counter=bool(base['program'] and predict(q,base['program'])!=y)
        ms=path['overhead_ms'][mode]+oracle_ms+result['ms']
        work=result['raw_steps']
        if mode in path['selectors']:
            ms+=base['ms']+path['edits']['ms']
            work+=base['raw_steps']+path['edits']['primitive_steps']+path['selectors'][mode]['primitive_steps']
        result.update(query=record(q),answer=y.decode(),rejected=counter,oracle_ms=oracle_ms,
                      total_steps=work,total_ms=ms)
        path['outcomes'][mode]=result
    base.update(total_steps=base['raw_steps'],total_ms=base['ms'])
    # No verification until all answers have been committed.
    for r in [base,*path['outcomes'].values()]:
        start=time_ms()
        p=r['program']
        if p:
            assert engine.run(t.demos,p)==t.goals
            if 'query' in r:assert predict(decode(r['query']),p)==r['answer'].encode()
            pred=engine.run(t.guards,p)
            r['errors']=[k for k,(a,b) in enumerate(zip(pred,t.truth,strict=True)) if a!=b]
        r['verified']=bool(p and not r['errors'])
        r['verify_ms']=time_ms()-start
    return path

def validate(t,arms):
    expected=dict(zip(t.demos+t.guards,t.goals+t.truth,strict=True))
    for arm in arms.values():
        for r in arm['outcomes'].values():
            x=decode(r['query'])
            assert expected.setdefault(x,r['answer'].encode())==r['answer'].encode()
    start=time_ms()
    for case,label in expected.items():assert unix(case,t.code)==label,(t.tid,case)
    return dict(count=len(expected),ms=time_ms()-start,sha=hashed(tuple(expected.items())))

def main():
    print('frozen',confirmed(),flush=True)
    bank=banks();fixed=review_case();w=policy();libs=vocabularies()
    shapes=list(patterns())
    assert len(shapes)==len(set(p for _,_,p in shapes))==60
    # One development warmup, discarded.
    warm=next(suite('history'))
    plan(warm.demos,warm.goals,engine.pack(libs['screened'],1),w,11,bank,fixed)
    for seed in SEEDS:
        rows=[]
        for j in range(len(shapes)):
            t=task(seed,j)
            order=list(libs)
            random.Random(seed*11+j).shuffle(order)
            arms={a:run_one(t,seed,j,bank,fixed,w,libs[a]) for a in order}
            checks=validate(t,arms)
            rows.append(dict(tid=t.tid,family=t.family,shape=t.shape,code=t.code,arms=arms,unix=checks))
            if len(rows)%15==0:print(seed,len(rows),'of',len(shapes),'checked',flush=True)
        write(f'draw-{seed}.json',rows)
    print('complete',confirmed(),flush=True)

if __name__=='__main__':main()
