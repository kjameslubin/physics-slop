"""Robustness check on a new task panel. Learn and evaluate in separate invocations."""
import json,sys
from itertools import product,permutations
from time import perf_counter
from learner import DIR, Library, Cost, levels, best_ids, name, expand, np
from tasks import draw,encode,SEEDS,op
from learn import BASE
from score import writecsv

def fresh(seed):
    rng=np.random.default_rng(73301+seed)
    prior=np.vstack(list(draw(seed).values()))
    ids=prior@np.array([1,256,65536])
    count=6*2*(64+4096)
    pool=rng.choice(2**24,count+len(ids),replace=False)
    chosen=pool[~np.isin(pool,ids)][:count]
    assert not np.intersect1d(ids,chosen).size and np.unique(chosen).size==count
    triples=(chosen[:,None]>>np.array([0,8,16]))&255
    for i,order in enumerate(permutations(range(3))):
        mask=int(rng.integers(1,7))
        e=tuple(2*a+((mask>>j)&1) for j,a in enumerate(order))
        mid=int(rng.choice([a for a in range(6) if a not in (e[-1],e[0]^1)]))
        f=e+(mid,)+tuple(a^1 for a in e)
        yield i,e,f,triples.reshape(6,2,4160,3)[i]

def endpoint(prog,rows):
    x,u,v=rows.T
    for a in prog:
        x=op(a//2,x,(u,v)[a%2])
    return x

def shortlisted(lib,rows,y,mode,depth,c):
    data=encode(lib,rows[:4])
    goal=lib.z[y[:4]]
    if mode in ('raw','promote'):
        previous_calls=0
        seen=0
        for d,ps,bill in levels(lib,data,goal,depth,mode):
            c.calls+=bill.calls-previous_calls
            previous_calls=bill.calls
            c.candidates+=bill.candidates-seen
            seen=bill.candidates
            yield ps,None
        return
    c.candidates+=1
    yield [()],None
    x,u,v=data
    if mode=='table':
        # Use only predicted one-step outcomes on the learned dictionary.
        table=np.empty((6,4,256),np.int16)
        for t in range(6):
            h=lib.step(np.tile(lib.z,(4,1)),[a.repeat(256,axis=0) for a in [u,v]],t,c)
            table[t]=lib.decode(h,c).reshape(4,256)
        errors=((lib.z[None]-goal[:,None])**2).mean(2)
        heads=rows[:4,0][None]
        q=np.arange(4)
        for d in range(1,depth+1):
            heads=np.concatenate([table[t,q,heads] for t in range(6)])
            idx=np.argsort(errors[q,heads].mean(1),kind='stable')[:4]
            ps=[tuple((int(i)//6**j)%6 for j in range(d)) for i in idx]
            c.candidates+=len(heads)
            yield ps,heads[idx]
        return
    assert mode=='repeat'
    # One trie of all repeated candidate programs. A prefix is charged once.
    endings={}
    needed=[set() for _ in range(depth+1)]
    for d in range(2,depth+1):
        endings[d]=[p+gap+tuple(t^bit for t in p)
                    for p in product(range(6),repeat=d//2)
                    for gap in product(range(6),repeat=d%2) for bit in [0,1]]
        for p in endings[d]:
            for j in range(1,d+1):
                needed[j].add(p[:j])
    prev={():x}
    for d in range(1,depth+1):
        cur={}
        for t in range(6):
            ps=sorted(p for p in needed[d] if p[-1]==t)
            if ps:
                h=lib.grid(np.stack([prev[p[:-1]] for p in ps]),(u,v),t,c)
                cur.update(zip(ps,h))
        prev=cur
        if d in endings:
            ps=endings[d]
            c.candidates+=len(ps)
            ids=best_ids(np.stack([cur[p] for p in ps]),goal)
            yield [ps[i] for i in ids],None

def search(lib,rows,y,mode,depth):
    start=perf_counter()
    c=Cost()
    X=encode(lib,rows)
    sample=[a[:4] for a in X]
    stack=[]
    best=None
    def check(p):
        nonlocal best
        h=lib.run(p,X,c)
        hits=int(np.sum(lib.decode(h,c)==y))
        mse=float(np.square(h-lib.z[y]).mean())
        if best is None or (hits,-mse)>best[:2]:
            best=(hits,-mse,p)
        return hits>=.95*len(rows)
    def result():
        c.seconds=perf_counter()-start
        return dict(program=best[2],hits=best[0],mse=-best[1],pass_train=best[0]>=.95*len(rows),
                    cost=c.fields(),fallback=False)
    for short,projected in shortlisted(lib,rows,y,mode,depth,c):
        for j,p in enumerate(short):
            pred=(lib.decode(lib.run(p,sample,c),c) if projected is None else projected[j])
            if np.sum(pred==y[:4])<3:
                stack.append(p)
            elif check(p):
                return result()
    for p in stack:
        check(p)
    return result()

def backup(first,raw):
    if first['pass_train']:
        return first
    best=max((first,raw),key=lambda a:(a['hits'],-a['mse']))
    cost={k:v+raw['cost'][k] for k,v in first['cost'].items()}
    return dict(best,fallback=True,cost=cost,first=first)

def fit(seed):
    w=dict(np.load(BASE/f'weights-{seed}.npz'))
    lib=Library(w)
    results=[]
    for i,e,f,(a,b) in fresh(seed):
        er=search(lib,a[:64],endpoint(e,a[:64]),'raw',3)
        y=endpoint(f,b[:64])
        raw=search(lib,b[:64],y,'raw',7)
        rep=search(lib,b[:64],y,'repeat',7)
        table=search(lib,b[:64],y,'table',7)
        if er['pass_train']:
            nested=backup(search(Library(w,er['program']),b[:64],y,'promote',3),raw)
        else:
            nested=dict(raw,fallback=True)
        results.append(dict(E=er,raw=raw,repeat=backup(rep,raw),table=table,nested=nested))
    (DIR/f'challenge-{seed}.json').write_text(json.dumps(results,indent=1)+'\n')
    print(seed,'complete',flush=True)

def score(seed):
    w=dict(np.load(BASE/f'weights-{seed}.npz'))
    lib=Library(w)
    results=json.loads((DIR/f'challenge-{seed}.json').read_text())
    preds={}
    for i,e,f,(a,b) in fresh(seed):
        res=results[i]
        for arm,r in res.items():
            p=expand(r['program'],res['E']['program'])
            task=e if arm=='E' else f
            rows=(a if arm=='E' else b)
            y=endpoint(task,rows)
            h=lib.run(p,encode(lib,rows),Cost())
            pred=lib.decode(h,Cost())
            preds[f'{i}_{arm}']=pred[64:].astype('uint8')
            assert r['hits']==int((pred[:64]==y[:64]).sum())
            hits=int((pred[64:]==y[64:]).sum())
            c=r['cost']
            prior=res['E']['cost'] if arm=='nested' else {}
            yield dict(seed=seed,case=i,arm=arm,truth=name(task),program=name(r['program']),
                identical=int(p==task),fallback=int(r['fallback']),train=r['hits'],correct=hits,n=4096,
                seconds=c['seconds'],first_seconds=c['seconds']+prior.get('seconds',0),
                macs=c['macs'],decode=c['decode_macs'],first=c['macs']+prior.get('macs',0),
                first_decode=c['decode_macs']+prior.get('decode_macs',0),candidates=c['candidates'])
    np.savez_compressed(DIR/f'challenge-pred-{seed}.npz',**preds)

if __name__=='__main__':
    if sys.argv[1]=='fit':
        for s in SEEDS:
            fit(s)
    elif sys.argv[1]=='score':
        data=[r for s in SEEDS for r in score(s)]
        writecsv('challenge.csv',data)
        for arm in ('E','raw','repeat','table','nested'):
            rows=[r for r in data if r['arm']==arm]
            def mean(k):
                return sum(r[k] for r in rows)/len(rows)
            print(arm,sum(r['correct'] for r in rows),round(mean('correct')/4096,6),
                sum(r['correct']>=.95*4096 for r in rows),sum(r['fallback'] for r in rows),
                sum(r['identical'] for r in rows),*[round(mean(k)*1e-9,7) for k in ('macs','decode','first','first_decode')],
                round(mean('seconds')*1e3,2),round(mean('first_seconds')*1e3,2))
