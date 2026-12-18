"""Add copies of two basenames to the opposite root. Preserve targets and vary membership evidence."""
import compare as c
from compare import *
from collections import defaultdict
TASKS=('first_name','lower_last')
def insert(row):
    d,dirs,ext=row
    before={(s,name):f.reference(row,s,name) for s in dirs for name in TASKS}
    names=[]
    for folder in dirs.values():
        seq=sorted(v.relative_to(folder).parts for v in folder.rglob('*') if v.is_file() and v.name.endswith(ext))
        names.append((seq[0][-1],seq[-1][-1]))
    for p,other in zip(dirs.values(),names[::-1]):
        for name in other:vm.emit(p/'mirror'/name)
    assert all(f.reference(row,s,t)==v for (s,t),v in before.items())
    return row
class Ranked(Evidence):
    """On a scalar text goal, compare the same list position across all examples."""
    def __init__(self,y):
        super().__init__(y)
        self.position=0.
    def observe(self,z,path):
        if self.kind!='S':return super().observe(z,path)
        if z[0][0] not in ('SS','PP'):return
        counts=Counter()
        for (_,vals,_),target in zip(z,self.ys):
            for j,item in enumerate(vals):
                name=item if isinstance(item,str) else (item[-1] if item else '')
                if name.lower()==target.lower():
                    counts[('front',j)]+=1
                    counts[('back',len(vals)-j)]+=1
        self.best[3]=max(self.best[3],max(counts.values(),default=0)/self.n)
def ranked(ds,y):
    default=c.Evidence
    try:
        c.Evidence=Ranked
        return serial(ds,y,small=True)
    finally:c.Evidence=default
def work(job):
    seed,flip=job
    saved={(r['task'],r['scope']):r['runs'] for r in read('fresh')['rows'] if r['seed']==seed and r['flip']==flip}
    out=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        cases=[insert(f.cases(root/str(i),seed,flip,i)) for i in range(56)]
        ds=[x[0] for x in cases]
        stress=[f.stress.extra(root/('x'+str(i)),i,flip) for i in range(24)]
        for task in TASKS:
            for scope in ('current','config'):
                y=[f.reference(v,scope,task) for v in cases]
                checks=[(v[0],f.reference(v,scope,task)) for v in stress]
                runs={}
                for tag in ('one384','learn192','hand192','four','ranked'):
                    r=ranked(ds[:8],y[:6]) if tag=='ranked' else method(ds[:8],y[:6],tag)
                    grade_case(r,ds,y,checks)
                    runs[tag]=r
                out.append(dict(seed=seed,flip=flip,task=task,scope=scope,runs=runs,original=saved[task,scope]))
    return out
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        rows=sum(pool.map(work,[(s,b) for s in FRESH for b in (False,True)]),[])
    print('unmodified',[(k,v['correct'],v['charge']) for k,v in stats([dict(runs=r['original']) for r in rows]).items()])
    summary('shared',rows)
