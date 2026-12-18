"""Diagnostic. Keep the first 32 attempts per lane, but compare only depth one."""
from experiment import *
import allocate,confirm,cap_check,stress
def observe(self,z,path):
    if self.used==0 and len(path)==self.origin+1:self.obs.observe(z,path)
def init(self,ds,y,state,path,stats,record):
    self.origin=len(path)
    old(self,ds,y,state,path,stats,record)
old=allocate.Lane.__init__
def run(job):
    allocate.Lane.__init__=init
    allocate.Lane.collect=observe
    weights=read('model.json')['weights']
    fresh,seed,flip,subset=job
    out=[]
    with tempfile.TemporaryDirectory() as tmp:
        rows=[(confirm.varied if fresh else make)(Path(tmp)/str(i),seed,flip,i) for i in range(56)]
        ds=[v[0] for v in rows]
        for name in subset:
            for s in ('current','config'):
                y=[reference(x,s,name) for x in rows]
                runs={}
                for tag in ('learn','rule'):
                    r=allocate.allocate(ds[:8],y[:6],tag,weights)
                    grade(r,ds[8:],y[8:])
                    runs[tag]=r
                out.append(dict(seed=seed,scope=s,flip=flip,task=name,runs=runs))
    return out
if __name__=='__main__':
    lock()
    with ProcessPoolExecutor(max_workers=4) as pool:
        for fresh,seeds in [(False,SEEDS),(True,confirm.FRESH)]:
            jobs=[(fresh,s,f,TEST[i:i+2]) for s in seeds for f in (False,True) for i in range(0,len(TEST),2)]
            rows=sum(pool.map(run,jobs),[])
            stress.replay([rows])
            print(fresh,summarize(rows),flush=True)
            write('layer-'+('confirm' if fresh else 'main')+'.json',dict(rows=rows,totals=summarize(rows)))
