"""Beam search for consistent hypotheses. Observe fits before merging states."""
from pathlib import Path
import sys,hashlib,json,tempfile,random
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from time import perf_counter
HERE=Path(__file__).resolve().parent
PRIOR=HERE.parent/'evidence-search'
REVIEW=HERE.parent/'evidence-search-review'
sys.path.insert(0,str(REVIEW))
import questions as q
from imports import vm,f,PAIR,BASE,advance,start
import ask,eval8 as e
def read(p):return json.loads((HERE/p).read_text())
def dump(p,x):(HERE/p).write_text(json.dumps(x,indent=1)+'\n')
def sha(p):return hashlib.sha256((HERE/p).read_bytes()).hexdigest()
def predict(disk,p):
    return vm.visible(vm.execute(disk,p),False)
def cost(ds):
    return dict(sum((d.cost for d in ds),Counter()))
def beam(ds,y,lib=PAIR,prefix=(),limit=24000,extra=8192,width=192):
    now=perf_counter()
    init=start(ds)
    for a in prefix:init=advance(ds,init,a,len(y))
    assert init
    queue=[(init,prefix)]
    seen={init};raw=set();progs=[];at=[];steps=0
    def finish():
        return progs,dict(steps=steps,at=at,cost=cost(ds),ms=1000*(perf_counter()-now),
                           programs=[[a[2] for a in p] for p in progs])
    for level in range(len(prefix),16):
        pending=set();pool=[]
        for state,path in queue:
            for a in lib[state[0][0]]:
                if steps>=limit:return finish()
                steps+=1
                z=advance(ds,state,a,len(y))
                if z is None:continue
                child=path+(a,)
                if z[0][0]==y[0][0] and all(v[:2]==g for v,g in zip(z,y)):
                    key=tuple(vm.flattened(child))
                    if key not in raw:
                        raw.add(key);progs.append(child);at.append(steps)
                        if len(at)==1:limit=min(limit,steps+extra)
                # Retain one representation even when already a fit.
                if z in seen or z in pending:continue
                pending.add(z)
                pool.append((z,child))
        if y[0][0]=='I':
            def ready(item):
                z=item[0]
                return z[0][0] in ('SS','PP') and all(len(s[1])==g[1] for s,g in zip(z,y))
            pool.sort(key=ready,reverse=True)
        queue=[];rest=[];counts=Counter()
        for z,path in pool:
            tag=z[0][0]
            if counts[tag]<width//len(vm.TYPES):
                counts[tag]+=1;queue.append((z,path))
            else:rest.append((z,path))
        queue+=rest[:width-len(queue)]
        seen.update(z for z,p in queue)
        if not queue:break
    return finish()
def partial(root):
    old=next(v for v in read(PRIOR/'partial.json')['rows'] if not v['runs']['learn']['ok'])
    rows,ds=e.fixtures(root,old['seed'],old['flip'],'partial')
    truth=[e.reference(row,old['idx'],old['name']) for row in rows]
    model=read(PRIOR/'model.json')['rules']
    obs,bindings,spent=e.observe(ds,old['flip'])
    ranks,_=e.rank(obs,truth[:6],'learn',model)
    order=sorted(range(8),key=lambda k:-ranks[k])
    assert ranks==old['runs']['learn']['scores']
    lane=order[0]
    d,_,prefix=bindings[lane]
    progs,report=beam(d,truth[:6],BASE,prefix)
    assert report['programs'][0]==old['runs']['learn']['code'] and spent+report['at'][0]==old['runs']['learn']['attempts']
    return progs,report,ds[lane],truth,rows
if __name__=='__main__':
    e.lock()
    with tempfile.TemporaryDirectory() as tmp:
        ps,r,ds,y,rows=partial(Path(tmp))
        print('partial',[(at,words,sum(predict(d,p)==g for d,g in zip(ds[8:],y[8:]))) for p,words,at in zip(ps,r['programs'],r['at'])][:25],flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        rows=[q.demo(Path(tmp)/str(i),q.DRAWS[0],i,False) for i in range(8)]
        for scope in ['current','config']:
            y=[q.label(v,scope,'names') for v in rows[:6]]
            ps,r=beam([v[0] for v in rows],y)
            print(scope,len(ps),list(zip(r['at'],r['programs']))[:20])
