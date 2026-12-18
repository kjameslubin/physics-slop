"""Exploratory check. Hold the first comparison fixed across later rounds."""
import experiment as e
from engine import *
import allocate
def collect(self,z,path):
    if self.used<32:self.obs.observe(z,path)
def job(work):
    allocate.Lane.collect=collect
    e.METHODS=('learn','rule')
    return e.trial(work)
if __name__=='__main__':
    e.lock()
    jobs=[(s,f,e.TEST[i:i+2]) for s in e.SEEDS for f in (False,True) for i in range(0,len(e.TEST),2)]
    with ProcessPoolExecutor(max_workers=4) as pool:rows=sum(pool.map(job,jobs),[])
    write('initial.json',dict(rows=rows,totals=summarize(rows)))
    print(summarize(rows))
