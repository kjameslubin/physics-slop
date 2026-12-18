"""Isolate positional evidence with unchanged learned weights and two suspended beams."""
from compare import *
import shared
EXTRA=(19046337,43084519)
NEW=('first_regular','upper_last_match')
class Positional(Evidence):
    def observe(self,z,path):
        if self.kind!='S' or z[0][0] not in ('PP','SS'):
            return super().observe(z,path)
        # Keep exactly the original two scalar text scores, but require a common slot.
        # Each order is relative to one candidate list, measured from either end.
        exact=Counter();case=Counter()
        for (_,vals,_),y in zip(z,self.ys):
            for j,item in enumerate(vals):
                name=item if isinstance(item,str) else (item[-1] if item else '')
                if name.lower()!=y.lower():continue
                for index in (j,j-len(vals)):
                    case[index]+=1
                    if name==y:exact[index]+=1
        for j,counts in [(3,exact),(4,case)]:
            self.best[j]=max(self.best[j],max(counts.values(),default=0)/self.n)
def policy(ds,y,tag):
    saved=f.allocate.Evidence
    try:
        if tag.startswith('pos_'):f.allocate.Evidence=Positional
        return method(ds,y,tag.removeprefix('pos_'))
    finally:f.allocate.Evidence=saved
def target(row,scope,task):
    if task not in NEW:return f.reference(row,scope,task)
    d,dirs,ext=row
    files=sorted(p.relative_to(dirs[scope]).parts for p in dirs[scope].rglob('*') if p.is_file())
    if task=='first_regular':return 'S',files[0][-1]
    return 'S',next(p[-1] for p in reversed(files) if p[-1].endswith(ext)).upper()
def mirror(row):
    # Share every regular basename, independent of the requested operation.
    d,dirs,x=row
    before={(s,k):target(row,s,k) for k in NEW for s in dirs}
    names=[sorted({p.name for p in root.rglob('*') if p.is_file()}) for root in dirs.values()]
    for root,other in zip(dirs.values(),names[::-1]):
        for n in other:vm.emit(root/'mirror'/n)
    assert all(target(row,s,k)==v for (s,k),v in before.items())
    return row
def run(job):
    label,seed,flip=job
    if label=='duplicate':
        lookup={(r['scope'],r['task']):r for r in read('shared')['rows'] if r['seed']==seed and r['flip']==flip}
    rows=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        fn=shared.insert if label=='duplicate' else mirror
        cases=[fn(f.cases(root/str(i),seed,flip,i)) for i in range(56)]
        check=[f.stress.extra(root/('e'+str(i)),i,flip) for i in range(24)]
        ds=[v[0] for v in cases]
        for task in (shared.TASKS if label=='duplicate' else NEW):
            labels={s:[target(v,s,task) for v in cases] for s in ('current','config')}
            assert labels['current'][:6]!=labels['config'][:6]
            for scope,y in labels.items():
                tests=[(v[0],target(v,scope,task)) for v in check]
                runs={}
                for tag in ('learn192','pos_learn192','pos_hand192'):
                    r=policy(ds[:8],y[:6],tag)
                    grade_case(r,ds,y,tests)
                    runs[tag]=r
                if label=='duplicate':assert runs['learn192']==lookup[scope,task]['runs']['learn192']
                rows.append(dict(task=task,scope=scope,seed=seed,flip=flip,runs=runs))
    return rows
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        for label,seeds in [('duplicate',FRESH),('mirror',EXTRA)]:
            cases=sum(pool.map(run,[(label,s,b) for s in seeds for b in (False,True)]),[])
            summary(label,cases)
