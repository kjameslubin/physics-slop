"""Equalize file counts independently of which root is requested. Reuse the frozen queue policy."""
from pathlib import Path
import sys,os,json,random,tempfile,hashlib
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
for k in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS'):os.environ[k]='1'
HERE=Path(__file__).resolve().parent
SRC=HERE.parent/'evidence-search'
sys.path.insert(0,str(SRC))
import eval8 as e
from imports import vm,f
def save(tag,doc):(HERE/(tag+'.json')).write_text(json.dumps(doc,indent=1)+'\n')
def read(tag):return json.loads((HERE/(tag+'.json')).read_text())
OLD=('fold_hits','reverse_all','sort_all','unique_hits')
NEW=('upper_all','reverse_sorted_hits','reverse_unique_all','lower_sorted_hits')
TASKS=OLD+NEW
MODES=('learn','hand','drop_constant','vary','bag')
DRAWS=(2718701,8327901,5102227,3231759)
def goal(row,k,task):
    if task in OLD:return e.reference(row,k,task)
    p,files,hits=e.contents(row,k)
    if task=='upper_all':return 'SS',tuple(a.upper() for a in files)
    if task=='reverse_sorted_hits':return 'SS',tuple(sorted(hits,reverse=True))
    if task=='reverse_unique_all':return 'SS',tuple(reversed(dict.fromkeys(files)))
    if task=='lower_sorted_hits':return 'SS',tuple(a.lower() for a in sorted(hits))
    raise ValueError(task)
def balance(row,rng):
    _,paths,ext=row
    for matching in (True,False):
        names=[[v.name for v in path.rglob('*') if v.is_file() and v.name.endswith(ext)==matching] for path in paths]
        assert len({frozenset(v) for v in names})==1
        target=max(map(len,names))
        for p,ns in zip(paths,names):
            options=[d/name for d in sorted(p.iterdir()) if d.is_dir() for name in sorted(set(ns)) if not (d/name).exists()]
            for path in rng.sample(options,target-len(ns)):vm.emit(path)
    current=[e.contents(row,i) for i in range(8)]
    assert len({(len(a),len(b),frozenset(a)) for _,a,b in current})==1
def rank(obs,y,mode,model):
    if mode=='bag':return e.bag(obs,y)
    if mode=='drop_constant':
        tab,cost=e.bank(obs,y,model[y[0][0]])
        return e.combine(tab,list(tab),'vary'),cost
    return e.rank(obs,y,mode,model)
def run(job):
    seed,flip,balanced=job
    model=e.read('model.json')['rules']
    rng=random.Random(seed+19281)
    with tempfile.TemporaryDirectory() as tmp:
        rows,ds=e.fixtures(Path(tmp),seed,flip,'shared')
        # Alter the eight search examples only. Keep all 24 grading fixtures untouched.
        if balanced:
            for row in rows[:8]:balance(row,rng)
        records=[]
        for name,idx in zip(TASKS,e.targets(seed)):
            y=[goal(row,idx,name) for row in rows]
            answers=[tuple(goal(v,j,name) for v in rows[:6]) for j in range(8)]
            assert answers.count(tuple(y[:6]))==1
            runs={}
            for mode in MODES:
                r=e.race(ds,y[:6],flip,lambda obs,ys:rank(obs,ys,mode,model))
                e.grade(r,ds,y)
                if r['ok']:assert r['winner']==idx
                del r['ms'],r['score_ms']
                runs[mode]=r
            records.append(dict(seed=seed,flip=flip,name=name,idx=idx,balanced=balanced,runs=runs))
    return records
def totals(records):
    result={}
    for k in records[0]['runs']:
        rr=[r['runs'][k] for r in records]
        result[k]=dict(n=len(rr),correct=sum(x['ok'] for x in rr),charge=sum(x['charge'] for x in rr),
         first=sum(x['order'][0]==v['idx'] for v,x in zip(records,rr)),
         clear=sum(x['scores'].count(max(x['scores']))==1 for x in rr),
         tied8=sum(len(set(x['scores']))==1 for x in rr),inner=sum(x['costs']['inner'] for x in rr),
         features=sum(x['features'] for x in rr))
    return result
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        for balanced in [True,False]:
            tag='balanced' if balanced else 'standard'
            data=sum(pool.map(run,[(s,bool(j%2),balanced) for j,s in enumerate(DRAWS)]),[])
            summary={name:totals([r for r in data if r['name'] in tasks]) for name,tasks in [('old',OLD),('new',NEW),('all',TASKS)]}
            print(tag,summary['all'],flush=True)
            save(tag,dict(summary=summary,rows=data))
