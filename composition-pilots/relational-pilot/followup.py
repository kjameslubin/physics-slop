from score import *
from world import generate,path
from itertools import product
import sys
OFFSET=4100

def practice3():
    start=perf_counter()
    rng=np.random.default_rng(731015)
    inp=[]
    out=[]
    for case in range(48):
        X=table([make(case,i,0) for i in range(8)])
        for j in range(48):
            m=2+j%2
            ids=rng.choice(len(X),m,replace=False)
            if m==3:
                mask=rng.integers(2,size=(3,1)).astype(bool)
                y=(X[ids]^mask).sum(0)>=2
            else:
                A,B=X[ids]
                y=[A&B,A|B,A&~B][j%3]
            if rng.random()<.5:y=~y
            idx=np.r_[ids,rng.choice(np.setdiff1d(np.arange(len(X)),ids),8-m,replace=False)]
            inp.append(stats(X,y)[idx])
            out.extend([1]*m+[0]*(8-m))
    x=np.vstack(inp).astype('f')
    y=np.asarray(out,'f')[:,None]
    elapsed=perf_counter()-start
    p,log=train([4,24,24,1],x,y,7125,32,128,.004)[32]
    np.savez(ROOT/'net3.npz',**{f'w{i}':a for i,a in enumerate(p)})
    return p,dict(practice_setup_seconds=elapsed,**log)

def training():
    net3,info=practice3()
    w=np.load(ROOT/'net.npz')
    net=[w[f'w{i}'] for i in range(6)]
    results=[]
    for task in range(64):
        worlds=[make(task+OFFSET,i,1) for i in range(8)]
        t=perf_counter()
        X=table(worlds)
        elapsed=perf_counter()-t
        y=np.concatenate([truth(w) for w in worlds])
        permutation=np.random.default_rng(56911+task+OFFSET).permutation(len(X))
        for mode in np.roll(['mi','neural','greedy','mixed_neural'],task%4):
            if mode=='mixed_neural':
                r=fit('neural',X[permutation],y,net3)
            else:
                r=fit(str(mode),X[permutation],y,net)
            r['chosen']=[int(permutation[i]) for i in r['chosen']]
            assert np.array_equal(predict(X,r['chosen'],r['code']),y)
            r.update(mode=str(mode),task=task,policy='recall',construction=elapsed)
            results.append(r)
    (ROOT/'followup-choices.json').write_text(json.dumps(dict(metrics=info,items=results),indent=1)+'\n')

def lab(task,split):
    rng=np.random.default_rng([99017,task,split])
    return [generate(rng,48 if split==0 else 96,
                     2 if split==0 else int(rng.integers(6,10)) if split==1 else int(rng.integers(8,13)))
            for _ in range(16 if split==2 else 8)]
def label(w,i,flags):
    return (any(w.marks[0,a] for a in path(w,i,0)[:None if flags[0] else 2]) or
            any(w.marks[1,a] for a in path(w,i,1)[:None if flags[1] else 2])) and not w.leaf[2,i]
def ask(bank,queries,pool,flags,mode,rng):
    live=list(range(len(bank)))
    trace=[]
    if mode=='prefer_deep':
        live.sort(key=lambda j:-sum('recursive' in FIELDS[i] for i in bank[j]))
    if mode in ('active','random'):
        draw=rng.choice(queries.shape[1],2,replace=False)
        for k in range(2):
            if mode=='active':
                votes=queries[live].sum(0)
                gain=np.minimum(votes,len(live)-votes)
                if not gain.any():break
                ix=int(gain.argmax())
            else:
                ix=int(draw[k])
            w,i=divmod(ix,96)
            value=bool(label(pool[w],i,flags))
            live=[j for j in live if queries[j,ix]==value]
            trace.append([w,i,value,len(live)])
    return live[0] if live else None,trace

def acquire():
    rec=[]
    for task in range(32):
        support=lab(task,0)
        pool=lab(task,1)
        X=table(support)
        order=np.random.default_rng(99010+task).permutation(len(X))
        y=np.concatenate([truth(w) for w in support])
        best=fit('greedy',X[order],y,None)
        idx=[int(order[j]) for j in best['chosen']]
        candidates=[[j]+[int(k) for k in order if k!=j and np.all(X[j]==X[k])] for j in idx]
        bank=list(product(*candidates))
        Xq=table(pool)
        queries=np.stack([predict(Xq,choice,best['code']) for choice in bank])
        for flags in product((0,1),repeat=2):
            for mode in ('none','prefer_deep','random','active'):
                k,trace=ask(bank,queries,pool,flags,mode,np.random.default_rng(task+9950))
                rec.append(dict(task=task,flags=flags,mode=mode,initial=len(bank),start=idx,
                    chosen=None if k is None else bank[k],code=best['code'],trace=trace))
    (ROOT/'active-choices.json').write_text(json.dumps(rec,indent=1)+'\n')

def check():
    records=read('active-choices.json')
    for task in range(32):
        worlds=lab(task,2)
        X=table(worlds)
        for flags in product((0,1),repeat=2):
            y=np.array([[label(w,i,flags) for i in range(w.n)] for w in worlds])
            for r in [a for a in records if a['task']==task and a['flags']==list(flags)]:
                out=predict(X,r['chosen'],r['code']).reshape(y.shape) if r['chosen'] else ~y
                r.update(whole=int((out==y).all(1).sum()),hits=int((out==y).sum()),questions=len(r['trace']))
    write('active.csv',records)
    for mode in ['none','prefer_deep','random','active']:
        rows=[r for r in records if r['mode']==mode]
        print(mode,len(rows),sum(r['whole']==16 for r in rows),sum(r['whole'] for r in rows),
              sum(r['questions'] for r in rows),max(r['initial'] for r in rows),flush=True)

if __name__=='__main__':
    if sys.argv[1]=='fit':
        training()
        acquire()
    else:
        evaluate(read('followup-choices.json')['items'],OFFSET,'followup-')
        check()
