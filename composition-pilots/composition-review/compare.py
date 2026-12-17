"""Count repeated words in successful programs. Use only the learned byte tables in search."""
import sys,os,hashlib,csv,json
from pathlib import Path
from collections import Counter,defaultdict
from time import perf_counter
D=Path(__file__).resolve().parent
ROOT=D.parent/'stream-pilot'
sys.path.insert(0,str(ROOT))
from engine import Engine,Bill,SEEDS,np,meet
import world

def norm(p):
    return tuple(v^(p[0]&1) for v in p)

class Reuse:
    def __init__(self,engine,rotate=False):
        self.engine=engine
        self.rotate=rotate
        self.fragments=Counter()
        self.seen=set()
    def learn(self,p):
        if p is None or p in self.seen:
            return
        self.seen.add(p)
        self.fragments.update({norm(p[i:j]) for i in range(len(p)) for j in range(i+2,len(p)+1)})
    def library(self):
        gain=lambda p,n:(len(p)-1)*n-len(p)
        order=sorted((-gain(p,n),-n,p) for p,n in self.fragments.items() if n>=3 and gain(p,n)>0)
        top=[p for _,__,p in order[:8]]
        if self.rotate:
            top=[tuple((a+2)%6 for a in p) for p in top]
        return [(a,) for a in range(6)]+[tuple(a^b for a in p) for p in top for b in (0,1)]
    def probe(self,items,y,bill):
        lib=self.library()
        if len(lib)==6:
            return None
        # For each possible last call, invert the two screening endpoints.
        # For each first call, compute its two forward states. Join both sides
        # directly, then again with any one call between them.
        x,u,v=items[:,:2]
        eng=self.engine
        def apply(s,p,back=False):
            for a in (p[::-1] if back else p):
                s=eng.step(s,(u,v)[a%2],a,back)
                bill.steps+=s.size
            return s
        def key(z):
            return (int(z[0])<<16)|int(z[1])
        suffix=defaultdict(list)
        for p in lib:
            suffix[key(apply(y[:2],p,True))].append(p)
        left=np.stack([apply(x,p) for p in lib])
        def check(p):
            return len(p)<=13 and eng.verify(p,items,y,bill)
        for i,s in enumerate(left):
            if key(s)==key(y) and check(lib[i]):
                return lib[i]
        def join(matrix,middle):
            for i,s in enumerate(matrix):
                for last in suffix.get(key(s),()):
                    p=lib[i]+middle+last
                    if check(p):
                        return p
        p=join(left,())
        if p is not None:
            return p
        for m in lib:
            p=join(apply(left,m),m)
            if p is not None:
                return p
        return None

def fit(model,seed,mode):
    eng=Engine(model)
    reuse=Reuse(eng,mode=='rotate')
    cases=world.stream(seed)[0]
    ix=list(range(len(cases)))
    if mode=='shuffle':
        np.random.default_rng(seed+600000).shuffle(ix)
    for n,i in enumerate(ix):
        items=world.examples(seed,i)
        y=world.answer(cases[i][1],items)
        bill=Bill()
        start=perf_counter()
        p=None if mode=='base' else reuse.probe(items,y,bill)
        hit=p is not None
        probe=bill.steps
        if not hit:
            p=meet(eng,items,y,bill)
        if mode!='base':
            reuse.learn(p)
        elapsed=perf_counter()-start
        yield dict(model=int(model),seed=int(seed),mode=mode,pos=n,task=i,program=p,hit=int(hit),
                   probe=probe,steps=bill.steps,checks=bill.verify,seconds=elapsed)

def run(offset):
    results=[]
    for model in SEEDS:
        seed=model+offset
        for mode in ['base','reuse','rotate','shuffle']:
            results.extend(fit(model,seed,mode))
        print(model,'finished',flush=True)
    return results
def score(data):
    out=[]
    for model in SEEDS:
        eng=Engine(model)
        for r in (a for a in data if a['model']==model):
            seed,i,p=r['seed'],r['task'],r['program']
            level,t=world.stream(seed)[0][i]
            X=world.examples(seed,i,True)
            y=world.answer(t,X)
            assert set(map(tuple,world.examples(seed,i).T)).isdisjoint(map(tuple,X.T))
            hits=0
            if p is not None:
                train=world.examples(seed,i)
                assert np.mean(eng.run(p,train)==world.answer(t,train))>=.95
                hits=int(np.sum(eng.run(p,X)==y))
            out.append(dict(**r,level=level,correct=hits,total=len(y),passed=int(hits>=.95*len(y))))
    return out
def summarize(rows):
    for level in ['all','short','middle','deep','unrelated']:
        for mode in ['base','reuse','rotate','shuffle']:
            rs=[r for r in rows if r['mode']==mode and (level=='all' or r['level']==level)]
            total=lambda k:sum(r[k] for r in rs)
            yield dict(level=level,mode=mode,n=len(rs),solved=total('passed'),early=total('hit'),
                       correct=total('correct'),records=total('total'),accuracy=total('correct')/total('total'),
                       steps=total('steps'),avg_steps=total('steps')/len(rs),seconds=total('seconds'))
def write(name,rows):
    with name.open('w') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
if __name__=='__main__':
    op,name=sys.argv[1:]
    assert name in ('fresh','source')
    path=D/(name+'-fit.json')
    if op=='fit':
        path.write_text(json.dumps(run(90000 if name=='fresh' else 0),separators=(',',':'))+'\n')
        files=[D/'design.md',D/'compare.py',ROOT/'world.py',ROOT/'engine.py',path]
        (D/(name+'.sha256')).write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+os.path.relpath(f,D)+'\n' for f in files))
    elif op=='score':
        rows=score(json.loads(path.read_text()))
        write(D/(name+'-scores.csv'),rows)
        write(D/(name+'-summary.csv'),list(summarize(rows)))
    else:
        raise ValueError(op)
