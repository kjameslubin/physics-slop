"""Find equivalent register placements and choose a plan by measured runtime."""
from native import *
from statistics import median
import random

def rewrites(w):
    n=len(w.cols)
    yield Walk(w.cols,-1,-1,w.negative,w.k) # delete the pair
    for start,end in itertools.combinations(range(n+1),2):
        if (end-start)%2==0: # scratch and mask refer to the same type
            yield Walk(w.cols,start,end,w.negative,w.k)

def full_map(m,w,x):
    active={x:1};saved={}
    for i in range(len(w.cols)+1):
        if i==w.save:saved=active
        if i==w.mask:active={k:v for k,v in active.items() if k not in saved}
        if i<len(w.cols):active=m.step(active,w.cols[i])
    return active

def probe(width,seed):
    rng=random.Random(seed)
    for i in range(24):
        domain=2+i%7
        rows=[tuple(rng.randint(1,domain) for _ in range(width)) for _ in range(4+i)]
        if i%2:rows.append(rows[0])
        yield rows,list(range(1,domain+2))

def screen(w,width):
    rew=list(rewrites(w));checks=0;rejected=[]
    for rows,qs in probe(width,43):
        m=Machine(rows)
        for q in qs:
            ref=full_map(m,w,q)
            for c in rew.copy():
                checks+=1
                if full_map(m,c,q)!=ref:
                    rejected.append(dict(start=c.save,end=c.mask,witness=dict(table=rows,q=q,ref=ref,got=full_map(m,c,q))))
                    rew.remove(c)
    return rew,dict(probes=checks,rejected=rejected)

def verify(lib,candidates,table,qs,answer):
    good=[]
    for p in candidates:
        h=Handle(lib,p,table)
        try:
            if all(h.run(q)==expected for q,expected in zip(qs,answer,strict=True)):good.append(p)
        finally:h.close()
    return good

def clock():return perf_counter()*1000

def optimize(code,discovery,tuning):
    start=clock()
    fit,q1=discovery;tune,q2=tuning
    w=lower(code,len(fit[0]))
    walks,log=screen(w,len(fit[0]))
    ps=[p for alt in walks for p in plans(alt)]
    t1=clock()
    lib=Library(ps)
    t2=clock()
    valid=ps.copy()
    for table,qs in (discovery,tuning):
        original=Machine(table,indexed=tuple(set(w.cols[::2])))
        ref=[original.run(code,q) for q in qs]
        valid=verify(lib,valid,table,qs,ref)
    t3=clock()
    assert Plan(w) in valid
    refs={p:Handle(lib,p,tune) for p in valid}
    times={p:[] for p in valid}
    for rep in range(9):
        order=valid.copy()
        random.Random(102+rep).shuffle(order)
        for p in order:
            run=refs[p].run
            t=clock()
            for q in q2:run(q)
            times[p].append(clock()-t)
    for h in refs.values():h.close()
    winner=min(valid,key=lambda p:median(times[p]))
    static=min((p for p in valid if p.walk==w),key=lambda p:median(times[p]))
    t4=clock()
    log.update(input=code,walk=asdict(w),survivors=[asdict(x) for x in walks],tested=len(ps),
               plans=[dict(plan=p.name(),times=times[p],median_ms=median(times[p])) for p in valid],
               winner=winner.name(),restricted=static.name(),rule=winner.rule(w),
               phases_ms=dict(search=t1-start,compile=t2-t1,check=t3-t2,timing=t4-t3),cost_ms=t4-start)
    return log,lib,winner,static

def main():
    fit=batch('fit',721);tune=batch('tune',722)
    log,lib,winner,static=optimize(cursor(),fit,tune)
    dump('frozen.json',log)
    (ROOT/'learned.c').write_text('#include "walk.h"\n\n'+emit(winner,0)+'\n')
    print(log['winner'],log['restricted'],log['phases_ms'],log['cost_ms'],log['rule'])
    for plan in log['plans']:print(plan['plan'],round(plan['median_ms'],3))
    print(emit(winner,0))

if __name__=='__main__':main()
