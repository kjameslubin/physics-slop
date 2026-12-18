"""Change only the order of path operations in unweighted search."""
from pathlib import Path
import sys, os
for k in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS'):os.environ[k]='1'
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'functional-os'))
import grow as g
import json, tempfile
def dump(name,obj):
    (here/(name+'.json')).write_text(json.dumps(obj,indent=1)+'\n')
def policies():
    base=g.read('lessons.json')['definitions']
    plus=g.extended()
    assert plus[len(base):]==[['f14',['f10','f12']],['f15',['f11','f13']]]
    out={}
    for tag,defs in [('base',base),('plus',plus)]:
        p=g.Policy(g.library(defs),None)
        p.lib['P']=sorted(p.lib['P'],key=lambda a: -int(a[2][1:]) if a[3]=='call' else 1)
        out[tag+'_recent']=p
    return out
def evaluate(pp,ds,ys,queries,tests,truth,fn=g.solve,opts=None):
    r=fn(pp,ds['ordinary'],ys,ds['witness'],192,24000,16,12,False,**(opts or {}))
    plans=g.planned(pp,r,ds['query'])
    g.grade(r,plans,queries,[x[0] for x in tests],truth)
    return dict(attempts=r['attempts'],costs=r['costs'],nfits=len(plans),valid=r['valid'],first=r['first'],
                active=r['active'],winner=r['winner'],success=r['success'],random=r['random'],
                fits=[{k:f[k] for k in ('code','at','matches')} for f in r['fits']])
def run(pols,tag,train=32113,test=117239,flips=(False,True),tasks=g.TASKS):
    rows=[]
    for flip in flips:
        for txt in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                root=Path(tmp)
                data=g.fixture(root,train,flip,txt)
                ds={k:[row[0] for row in v] for k,v in data.items()}
                tests=[g.extra(root/str(i),test,flip,'test',i,txt) for i in range(24)]
                for task in tasks:
                    if (task=='lines')!=txt:continue
                    ys=[g.goal(v,task) for v in data['ordinary']]
                    queries=[g.goal(v,task)[1] for v in data['query']]
                    truth=[g.goal(v,task)[1] for v in tests]
                    runs={}
                    for name,entry in pols.items():
                        pp,fn,opts=entry if isinstance(entry,tuple) else (entry,g.solve,{})
                        runs[name]=evaluate(pp,ds,ys,queries,tests,truth,fn,opts)
                    rows.append(dict(flip=flip,task=task,runs=runs))
                    print(flip,task,[(k,r['nfits'],r['success'],r['fits'][r['winner']]['code'] if r['winner']!=None else '-') for k,r in runs.items()],flush=True)
    dump(tag,dict(demonstrations=train,verification=test,rows=rows))
if __name__=='__main__':run(policies(),'recent')
