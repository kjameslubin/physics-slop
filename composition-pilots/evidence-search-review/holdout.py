"""New project draws after choosing the comparisons. Test both ordinary and equalized inputs."""
from balanced import *
HOLDOUT=(9217843,4735207,6704259,2583279)
def trial(job):
    seed,flip,balanced=job
    models=read('training')['models']
    rng=random.Random(seed+19281)
    with tempfile.TemporaryDirectory() as tmp:
        rows,ds=e.fixtures(Path(tmp),seed,flip,'shared')
        if balanced:
            for row in rows[:8]:balance(row,rng)
        records=[]
        for name,idx in zip(TASKS,e.targets(seed)):
            y=[goal(row,idx,name) for row in rows]
            assert sum([goal(v,j,name) for v in rows[:6]]==y[:6] for j in range(8))==1
            runs={}
            for mode in (*models,'bag'):
                if mode=='bag':fn=e.bag
                else:fn=lambda obs,ys:e.rank(obs,ys,'learn',{'SS':models[mode]})
                r=e.grade(e.race(ds,y[:6],flip,fn),ds,y)
                if r['ok']:assert r['winner']==idx
                del r['ms'],r['score_ms']
                runs[mode]=r
            records.append(dict(seed=seed,flip=flip,name=name,idx=idx,balanced=balanced,runs=runs))
    return records
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        for balanced in [True,False]:
            tag='heldout_balanced' if balanced else 'heldout_standard'
            data=sum(pool.map(trial,[(s,bool(j%2),balanced) for j,s in enumerate(HOLDOUT)]),[])
            summary={name:totals([r for r in data if r['name'] in tasks]) for name,tasks in [('old',OLD),('new',NEW),('all',TASKS)]}
            print(tag,summary['all'],flush=True)
            save(tag,dict(summary=summary,rows=data))
