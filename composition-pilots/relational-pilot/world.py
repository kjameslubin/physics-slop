"""Generate event histories. The simulator follows single parent chains directly."""
from collections import namedtuple
from pathlib import Path
import os
for name in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','MKL_NUM_THREADS','OMP_NUM_THREADS'):
    os.environ[name]='1'
import numpy as np
ROOT=Path(__file__).resolve().parent
World=namedtuple('World','n width depth first last marks leaf')
def generate(seed,n,depth):
    g=np.random.default_rng(seed)
    m=n//3
    starts=np.arange(depth)*m+n
    number=n+(depth-1)*m
    lo=np.repeat(starts,[n]+[m]*(depth-1))
    last=lo+g.integers(m,size=(3,number))
    first=np.where(g.random(last.shape)<.38,lo+g.integers(m,size=last.shape),last)
    marks=g.random((4,number+m)) < (1-.56**(1/depth))
    marks[:,:n]=False
    leaf=g.random((4,n))<np.array([.28,.45,.26,.35])[:,None]
    return World(n,m,depth,first,last,marks,leaf)

def make(task,world,phase):
    g=np.random.default_rng([31992,phase,task,world])
    d=int(g.integers(8,13)) if phase==2 else int(g.integers(2,5))
    return generate(g,96 if phase==2 else 48,d)
def path(w,x,k):
    ans=[]
    while x<w.last.shape[1]:
        x=int(w.last[k,x])
        ans.append(x)
    return ans

def truth(w,parity=False):
    y=[]
    for p in range(w.n):
        blocked=any(w.marks[0,a] for a in path(w,p,0))
        suspect=any(w.marks[1,a] for a in path(w,p,1))
        clear=bool(w.leaf[2,p])
        y.append(blocked^suspect^clear if parity else (blocked or suspect) and not clear)
    return np.array(y,dtype=bool)
