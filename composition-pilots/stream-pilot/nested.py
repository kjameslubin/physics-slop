"""Matched bidirectional search over primitive and mined calls."""
from engine import *
from world import stream,examples,answer
from policy import Policy,flatten,orient
from score import write
import sys
SHIFT=900000
ARMS=('plain','recent','mined')

def bidirectional(eng,items,y,bill,actions,maxlen):
    # Yield a checkpoint for each expanded description length.
    x,u,v=items[:,:2]
    f=x[None]
    b=y[:2][None]
    count=len(actions)
    def digits(idx,n):
        return tuple(int(idx//(count**j)%count) for j in range(n))
    def grow(m,back):
        children=[]
        for w in actions:
            h=m
            for t in (reversed(w) if back else w):
                h=eng.step(h,(u,v)[t%2],t,back)
            bill.steps+=m.size*len(w)
            bill.candidates+=len(m)
            children.append(h)
        return np.concatenate(children)
    def key(x):
        return (x[:,0].astype('uint32')<<16)|x[:,1]
    seen=set()
    for i in range(maxlen//2+1):
        if i:
            f=grow(f,False)
        left=key(f)
        order=left.argsort(kind='stable')
        sl=left[order]
        for j in (i,i+1):
            if j>i:
                b=grow(b,True)
            right=key(b)
            at=np.searchsorted(sl,right)
            ok=np.flatnonzero(sl[at.clip(max=len(sl)-1)]==right)
            checked=0
            for idx in ok:
                k=at[idx]
                while k<len(sl) and sl[k]==right[idx]:
                    path=digits(order[k],i)+digits(idx,j)[::-1]
                    p=flatten(path,actions)
                    if p not in seen and len(p)<=13:
                        checked+=1
                        seen.add(p)
                        if eng.verify(p,items,y,bill):
                            yield i+j,p,path
                            return
                    k+=1
                    if checked>=32:
                        break
                if checked>=32:
                    break
            yield i+j,None,None

def solve(eng,items,y,bill,actions):
    attempt=0
    extra=0
    for depth,p,code in bidirectional(eng,items,y,bill,actions[:6],13):
        if p is not None:
            return p,code,attempt,extra
        if depth==7 and len(actions)>6:
            start=bill.steps
            attempt=1
            for size,q,trace in bidirectional(eng,items,y,bill,actions,5):
                extra=bill.steps-start
                if q is not None:
                    return q,trace,2,extra
    return None,None,attempt,extra

def fit(seed,arm):
    eng=Engine(seed)
    policy=Policy(eng,'random',seed)
    cases,_,_=stream(seed+SHIFT)
    records=[]
    recent=[]
    for i,(_,truth) in enumerate(cases):
        x=examples(seed+SHIFT,i)
        y=answer(truth,x)
        bill=Bill()
        start=perf_counter()
        p,trace,stage,extra=solve(eng,x,y,bill,policy.actions)
        done=perf_counter()
        meta={}
        if arm=='mined':
            meta=policy.update(p,x,y,bill)
        elif arm=='recent':
            if p and 2<=len(p)<=7:
                key=orient(p)
                recent=[key]+[k for k in recent if k!=key][:7]
                policy.actions=policy.actions[:6]+[a for w in recent for a in (w,tuple(t^1 for t in w))]
            meta=dict(library=policy.actions[6::2])
        end=perf_counter()
        records.append(dict(index=i,program=p,beam_trace=trace,beam_hit=stage==2,
                attempted=stage!=0,beam_steps=extra,search_steps=bill.steps,steps=bill.steps,
                candidates=bill.candidates,checks=bill.verify,macs=0,beam_s=0.,fallback_s=0.,
                update_s=end-done,seconds=end-start,**meta))
    return records

def run():
    times=[]
    for seed in SEEDS:
        trials={a:[] for a in ARMS}
        for rep in range(3):
            order=ARMS if (SEEDS.index(seed)+rep)%2==0 else ARMS[::-1]
            for arm in order:
                trial=fit(seed,arm)
                elapsed=sum(r['seconds'] for r in trial)
                if trials[arm]:
                    a=trials[arm][0][1]
                    assert [(r['program'],r['steps']) for r in trial]==[(r['program'],r['steps']) for r in a]
                trials[arm].append((elapsed,trial))
                times.append(dict(seed=seed,arm=arm,repeat=rep,seconds=elapsed))
        for arm in ARMS:
            sec,rows=sorted(trials[arm],key=lambda r:r[0])[1]
            (DIR/f'choices-{arm}-{seed}.json').write_text(json.dumps(rows,indent=1)+'\n')
            print(seed,arm,round(sec,3),sum(t['program'] is not None for t in rows),sum(t['beam_hit'] for t in rows),flush=True)
    write('timings.csv',times)
if __name__=='__main__':
    run()
