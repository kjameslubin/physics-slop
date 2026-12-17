"""CPU execution using the byte predictions of frozen neural specialists."""
from pathlib import Path
import sys
from time import perf_counter
from collections import Counter
DIR=Path(__file__).resolve().parent
BASE=DIR.parent/'fork-pilot'
sys.path.insert(0,str(BASE))
from fit import train,model
from machine import SEEDS
import numpy as np
import json

def swap(x):
    return (x&0xf0f0)|((x&15)<<8)|((x>>8)&15)

def compile_tables(seed):
    start=perf_counter()
    w=dict(np.load(BASE/f'weights-{seed}.npz'))
    z=w['code_shared']
    norm=(z*z).sum(1)*.5
    maps=[]
    x=np.arange(65536)
    inputs=np.hstack((z[x&255],z[x>>8]))
    for j in range(3):
        p=[w[f'shared{j}_{i}'] for i in range(6)]
        table=[]
        for first in range(0,65536,2048):
            r=model(p,inputs[first:first+2048])
            table.append(np.argmax(r@z.T-norm,axis=1))
        maps.append(np.concatenate(table).reshape(256,256))
    table=np.asarray(maps,dtype=np.uint8)
    inv=np.zeros_like(table)
    for i in range(3):
        for row in range(256):
            vals,idx=np.unique(table[i,row],return_index=True)
            inv[i,row,vals]=idx
    inv_errors=int(np.sum(np.take_along_axis(inv,table,axis=2)!=np.arange(256)))
    np.savez(DIR/f'table-{seed}.npz',z=z,table=table,inverse=inv)
    return dict(seed=seed,seconds=perf_counter()-start,network_macs=3*65536*13824,
                decode_macs=3*65536*4096,inverse_errors=inv_errors,table_bytes=table.nbytes+inv.nbytes)

class Bill:
    def __init__(self):
        self.steps=0
        self.candidates=0
        self.verify=0
        self.macs=0
        self.hit=Counter()

class Engine:
    def __init__(self,seed):
        w=np.load(DIR/f'table-{seed}.npz')
        self.z=w['z']
        self.t=w['table']
        self.inv=w['inverse']
    def step(self,x,c,a,back=False):
        if back:
            x=swap(x)
        table=(self.inv if back else self.t)[a//2]
        out=(table[c>>8,x>>8].astype('uint16')<<8)|table[c&255,x&255]
        return out if back else swap(out)
    def run(self,p,items,bill=None):
        x,u,v=items
        for a in p:
            x=self.step(x,(u,v)[a%2],a)
        if bill is not None:
            bill.steps+=len(p)*x.size
        return x
    def verify(self,p,items,y,bill):
        bill.verify+=1
        return int(np.sum(self.run(p,items,bill)==y))>=.95*len(y)
    def code(self,x):
        return np.concatenate((self.z[x>>8],self.z[x&255]),axis=-1)

def digits(index,n):
    return tuple(int(index//(6**j)%6) for j in range(n))

def meet(eng,items,y,bill):
    """Bidirectional search. Join two 16-bit screen records as a uint32 key."""
    x,u,v=items[:,:2]
    f=x[None]
    b=y[:2][None]
    tested=set()
    def grow(m,back):
        bill.steps+=6*m.size
        bill.candidates+=6*len(m)
        return np.concatenate([eng.step(m,(u,v)[a%2],a,back) for a in range(6)])
    def key(x):
        return (x[:,0].astype('uint32')<<16)|x[:,1]
    # Keep the smaller (forward) side sorted. Undo the most recent reverse step first.
    for i in range(7):
        if i:
            f=grow(f,False)
        left=key(f)
        order=left.argsort(kind='stable')
        sl=left[order]
        for j in [i,i+1]:
            if j>i:
                b=grow(b,True)
            right=key(b)
            at=np.searchsorted(sl,right)
            ok=np.flatnonzero(sl[at.clip(max=len(sl)-1)]==right)
            attempts=0
            for idx in ok:
                k=at[idx]
                while k<len(sl) and sl[k]==right[idx]:
                    p=digits(order[k],i)+digits(idx,j)[::-1]
                    if p not in tested:
                        tested.add(p)
                        attempts+=1
                        if eng.verify(p,items,y,bill):
                            return p
                    k+=1
                    if attempts>=32:
                        break
                if attempts>=32:
                    break
    return None

if __name__=='__main__':
    costs=[compile_tables(s) for s in SEEDS]
    print(costs)
    (DIR/'table-cost.json').write_text(json.dumps(costs,indent=2)+'\n')
