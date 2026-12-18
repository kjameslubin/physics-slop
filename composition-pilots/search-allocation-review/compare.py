"""Run a serial control that discards both probes and retains only a single beam."""
from pathlib import Path
import sys,os,json,random,tempfile
from collections import Counter
from time import perf_counter
from concurrent.futures import ProcessPoolExecutor
for k in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS'):os.environ[k]='1'
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/'search-allocation'))
import final as f
from engine import BASE,PAIR,SHORT,vm,CAP,advance,start,match,grade,consume,stream,result,summarize
from allocate import Evidence
WEIGHTS=f.read('model.json')['weights']
FRESH=(87401741,98272609)
def write(name,x):(HERE/(name+'.json')).write_text(json.dumps(x,indent=1)+'\n')
def read(name):return json.loads((HERE/(name+'.json')).read_text())
def pilot(ds,y,small):
    initial=start(ds)
    spent=0
    candidates=[(initial,())]
    for macro in SHORT:
        z=initial
        path=macro[4] if small else (macro,)
        for op in path:
            spent+=1
            z=advance(ds,z,op,len(y))
            if z is None:break
        if z is not None:candidates.append((z,path))
    assert len(candidates)==2
    scores=[]
    for state,prefix in candidates:
        ev=Evidence(y)
        for op in BASE['P']:
            if small and op[2] not in ('entries','f7','f8','f9'):continue
            spent+=1
            z=advance(ds,state,op,len(y))
            if z is None:continue
            assert not match(z,y) # No 1-step solutions in this comparison
            ev.observe(z,prefix+(op,))
        scores.append(max(ev.best[j] for j in (0,3,4,5)))
    return candidates,scores,spent
def serial(ds,y,small=False,half=False):
    clock=perf_counter();stats=Counter()
    candidates,scores,spent=pilot(ds,y,small)
    ahead=int(scores[1]>scores[0]+1e-9)
    clear=max(scores)>=1-1e-9 and min(scores)<1-1e-9
    # Use the existing 512 and 12,000 checkpoints. Throw away each failed search.
    quota=CAP//2 if (half or clear) else 512
    schedule=[(ahead,quota),(1-ahead,CAP//2),(ahead,CAP)]
    check=spent;stages=[]
    for i,limit in schedule:
        if spent>=CAP:break
        z,prefix=candidates[i]
        # No retained search frontier. Each run starts again from its own root.
        n,path,_=consume(stream(ds,y,z,BASE,stats,prefix=prefix,width=192),min(limit,CAP-spent))
        stages.append([i,n]);spent+=n
        if path:break
    r=result(ds,spent,path,stats,clock)
    r.update(scores=scores,lead=ahead,clear=clear,probe_cost=check,stages=stages)
    return r
def method(ds,y,tag):
    if tag=='one384':return f.confirm.single(ds,y,384)
    if tag=='one192':return f.confirm.single(ds,y,192)
    if tag in ('learn192','hand192','even'):
        f.allocate.Lane.__init__=f.layer.init
        f.allocate.Lane.collect=f.layer.observe
        return f.allocate.allocate(ds,y,{'learn192':'learn','hand192':'rule','even':'even'}[tag],WEIGHTS)
    return serial(ds,y,small=tag=='four',half=tag=='half')
def grade_case(r,ds,y,check):
    if r['code']:
        p=vm.compile_words(PAIR,r['code'])
        assert all(vm.visible(vm.execute(d,p),False)==v for d,v in zip(ds[:6],y[:6]))
    grade(r,ds[8:],y[8:])
    r['extra']=0
    if r['code']:
        r['extra']=sum(vm.visible(vm.execute(d,p),False)==v for d,v in check)
    r['ok']=r['ok'] and r['extra']==len(check)
    if not r['ok']:r['charge']=CAP
    r.pop('ms')
def stats(rows):
    results=summarize([{'runs':{k:dict(v,ms=0.) for k,v in x['runs'].items()}} for x in rows])
    for v in results.values():v.pop('ms')
    return results
def sample(job):
    dataset,seed,flip=job
    primary=dataset=='original'
    if primary:
        book={(v['task'],v['scope']):v['runs'] for v in f.read('replication.json')['rows'] if v['seed']==seed and v['flip']==flip}
    arms=('one384','learn192','hand192','serial','four','half')
    out=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        rows=[f.cases(root/str(i),seed,flip,i) for i in range(56)]
        ds=[x[0] for x in rows]
        checks=[f.stress.extra(root/('t'+str(i)),i,flip) for i in range(24)]
        for name in f.TEST:
            truth={s:[f.reference(x,s,name) for x in rows] for s in ('current','config')}
            assert truth['current'][:6]!=truth['config'][:6]
            for scope,y in truth.items():
                check=[(v[0],f.reference(v,scope,name)) for v in checks]
                runs={}
                for tag in arms:
                    if primary and tag in book[name,scope]:
                        r=book[name,scope][tag]
                        r.pop('ms')
                    else:
                        r=method(ds[:8],y[:6],tag)
                        grade_case(r,ds,y,check)
                    runs[tag]=r
                out.append(dict(seed=seed,flip=flip,scope=scope,task=name,runs=runs))
    return out
def summary(dataset,rows):
    total=stats(rows)
    print(dataset,[(k,v['correct'],v['charge'],v['inner']) for k,v in total.items()],flush=True)
    write(dataset,dict(totals=total,rows=rows))
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        for dataset,seeds in [('original',f.DRAW),('fresh',FRESH)]:
            jobs=[(dataset,s,b) for s in seeds for b in [False,True]]
            summary(dataset,sum(pool.map(sample,jobs),[]))
