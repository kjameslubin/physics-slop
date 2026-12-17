"""State generator and independent training/test splits. No model code."""
import os
for k in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','MKL_NUM_THREADS','OMP_NUM_THREADS'):
    os.environ[k]='1'
from pathlib import Path
import numpy as np
import json,time
ROOT=Path(__file__).resolve().parent
SEEDS=(17,29,43,61,83)
LEVELS=(1,3,6,12)
N=2400
VAL=np.arange(256)
BITS=(((VAL[:,None]>>np.arange(8))&1)*2-1).astype('f')
def op(which,x,u):
    if which==0:
        return np.where((u&1)==1, ((x<<1)&255)|(x>>7), (x>>1)|((x&1)<<7))
    if which==1:return x^u
    assert which==2
    t=(x^(x>>1))&u&85
    return x^t^(t<<1)
def make():
    r=np.random.default_rng(12617)
    # Orthogonal discrete cosine transform, no matrix decomposition required.
    c=np.arange(16)
    mix=np.cos(np.pi*(c[:,None]+.5)*c[None,:]/16)*np.sqrt(2/16)
    mix[:,0]/=np.sqrt(2)
    assert np.allclose(mix@mix.T,np.eye(16))
    sensor=(np.hstack([BITS,BITS*np.roll(BITS,-1,axis=1)])@mix).astype('f')
    choices=r.random((3,256,256)).argsort(-1)
    triples=[]
    for k in range(3):
        x=VAL.repeat(16);u=choices[k,:,:16].reshape(-1)
        triples.append(np.stack((x,u,op(k,x,u)),axis=1))
    # Equal first operator counts. Later blocks of three are independently randomized.
    perms=np.array([[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]])
    orders=np.concatenate([perms[r.permutation(np.arange(N)%6)] for _ in range(4)],axis=1)
    starts=r.integers(256,size=N)
    states=[starts];controls=[]
    for a in orders.T:
        u=choices[a,states[-1],r.integers(16,256,N)]
        z=np.empty(N,int)
        for k in range(3):
            use=a==k
            z[use]=op(k,states[-1][use],u[use])
        controls.append(u);states.append(z)
    arrays=dict(sensor=sensor,triples=np.stack(triples),anchors=r.permutation(256),
                orders=orders,states=np.stack(states,1),controls=np.stack(controls,1))
    np.savez(ROOT/'machine.npz',**arrays)
    return arrays
def load(file='machine.npz'):
    with np.load(ROOT/file) as f:return {k:f[k] for k in f.files}
def save(file,obj):
    (ROOT/file).write_text(json.dumps(obj,indent=2)+'\n')
if __name__=='__main__':make()
