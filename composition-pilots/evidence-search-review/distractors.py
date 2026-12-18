"""Change the seven distractors only. Preserve every reference file and answer."""
from holdout import *
def yoke(row,idx,rng):
    _,paths,ext=row
    for matching in (True,False):
        def extract(p):return sorted(x for x in p.rglob('*') if x.is_file() and x.name.endswith(ext)==matching)
        ns=extract(paths[idx])
        count=len(ns)
        for k,p in enumerate(paths):
            if k==idx:continue
            cur=extract(p)
            names=sorted(set(x.name for x in cur))
            assert names==sorted(set(x.name for x in ns))
            if len(cur)>count:
                keep={rng.choice([x for x in cur if x.name==name]) for name in names}
                for x in rng.sample([x for x in cur if x not in keep],len(cur)-count):
                    # These are generated disposable fixtures, never the target.
                    x.unlink()
            elif len(cur)<count:
                options=[d/name for d in sorted(p.iterdir()) if d.is_dir() for name in names if not (d/name).exists()]
                for x in rng.sample(options,count-len(cur)):vm.emit(x)
            after=extract(p)
            assert len(after)==count and sorted(set(x.name for x in after))==names
def run_case(job):
    seed,flip=job
    models=read('training')['models']
    out=[]
    for task,idx in zip(TASKS,e.targets(seed)):
        with tempfile.TemporaryDirectory() as tmp:
            rows,ds=e.fixtures(Path(tmp),seed,flip,'shared')
            y=[goal(row,idx,task) for row in rows]
            rng=random.Random(seed*100+idx)
            for row in rows[:8]:yoke(row,idx,rng)
            assert y==[goal(row,idx,task) for row in rows]
            assert sum([goal(v,j,task) for v in rows[:6]]==y[:6] for j in range(8))==1
            runs={}
            for tag in ('normal_scalar','balanced_lists'):
                r=e.grade(e.race(ds,y[:6],flip,lambda obs,ys:e.rank(obs,ys,'learn',{'SS':models[tag]})),ds,y)
                del r['ms'],r['score_ms']
                runs[tag]=r
            out.append(dict(seed=seed,flip=flip,name=task,idx=idx,runs=runs))
    return out
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        rows=sum(pool.map(run_case,[(s,bool(j%2)) for j,s in enumerate(HOLDOUT)]),[])
    print(totals(rows))
    save('distractors',dict(rows=rows,summary=totals(rows)))
