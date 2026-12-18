"""Protocol check. Split blocks that cross 512, holding all else fixed.
Also test halving the per-lane beam to match the total pool of 192.
"""
import experiment as e
import allocate
from engine import *
move0=allocate.Lane.move
stream0=allocate.stream
def capped(self,end,remaining):
    if self.used<512<end:
        n=512-self.used
        hit=move0(self,512,remaining)
        if hit or self.done or remaining<=n:return hit
        remaining-=n
    return move0(self,end,remaining)
def half(*args,**kwargs):return stream0(*args,width=96,**kwargs)
def run(job):
    allocate.Lane.move=capped
    settings,work=job
    allocate.stream=half if settings=='half' else stream0
    e.METHODS=('even','rule','learn','favor_call','favor_current') if settings=='half' else ('rule','learn')
    return settings,e.trial(work)
if __name__=='__main__':
    e.lock()
    jobs=[(mode,(s,f,e.TEST[i:i+2])) for mode in ('cap','half') for s in e.SEEDS for f in (False,True) for i in range(0,len(e.TEST),2)]
    result={'cap':[],'half':[]}
    with ProcessPoolExecutor(max_workers=3) as pool:
        for k,rows in pool.map(run,jobs):
            result[k]+=rows
            if len(result[k])==96:
                write(k+'.json',dict(rows=result[k],totals=summarize(result[k])))
                print(k,summarize(result[k]),flush=True)
