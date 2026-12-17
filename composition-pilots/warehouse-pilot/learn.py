"""Discover a vocabulary from solved paths, then predict moves and routines from the same state."""
import os
for k in ('VECLIB_MAXIMUM_THREADS','OPENBLAS_NUM_THREADS','OMP_NUM_THREADS','MKL_NUM_THREADS'):
    os.environ[k]='1'
from warehouse import HOME, ACTIONS, STEP, move, unpack
from collections import Counter
import numpy as np
import time,json

SEEDS=(17,29,43)
def vocab(paths):
    lines=[list(s) for s in paths]
    tokens=list(ACTIONS)
    log=[]
    for _ in range(12):
        freq=Counter((a,b) for line in lines for a,b in zip(line,line[1:]) if len(a+b)<=8 and a+b not in tokens)
        a,b=min(freq,key=lambda pair:(-freq[pair],pair))
        assert freq[a,b]>1
        tokens.append(a+b)
        log.append(dict(token=a+b,left=a,right=b,pair_count=freq[a,b]))
        for i,line in enumerate(lines):
            out=[]
            j=0
            while j<len(line):
                if line[j]==a and j+1<len(line) and line[j+1]==b:
                    out.append(a+b); j+=2
                else:
                    out.append(line[j]); j+=1
            lines[i]=out
    return tokens,log

DIST=tuple(tuple(abs(p%8-q%8)+abs(p//8-q//8) for q in range(64)) for p in range(64))
def focus(s,goals):
    p,d,b=s
    if len(b)==1: return DIST[b[0]][goals[0]],DIST[p][b[0]],b[0],goals[0]
    a,c=b; x,y=goals
    r=DIST[a][x]+DIST[c][y]
    k=DIST[a][y]+DIST[c][x]
    if k<r or (k==r and (a==y or c==x)): x,y=y,x
    if a==x or (c!=y and DIST[p][a]>DIST[p][c]): a,x=c,y
    return min(r,k),DIST[p][a],a,x

def rel(p,q,d):
    x=q%8-p%8; y=q//8-p//8
    return ((x,-y),(y,x),(-x,y),(-y,-x))[d]
def features(s,walls,focus_pair):
    p,d,boxes=s
    b,g=focus_pair[2:]
    row=np.zeros(76,dtype='f')
    for i,val in enumerate(rel(p,b,d)+rel(b,g,d)):
        row[i*11+val+5]=1
    right,front=STEP[(d+1)%4],STEP[d]
    for base,center in ((44,p),(60,b)):
        for j,k in enumerate((front,right,-front,-right,front+right,front-right,-front+right,-front-right)):
            t=center+k
            row[base+j]=t in walls
            row[base+8+j]=t in boxes
    return row

def dataset(data,tokens):
    xx=[]; y=[]
    longest=sorted(range(len(tokens)),key=lambda i:-len(tokens[i]))
    for row in data:
        s,g,w=unpack(row)
        path=row['path']
        for offset,c in enumerate(path):
            xx.append(features(s,w,focus(s,g)))
            idx=next(i for i in longest if path.startswith(tokens[i],offset))
            y.append((ACTIONS.index(c),idx))
            s=move(s,c,w)
        assert s[2]==g
    return np.stack(xx),np.array(y,dtype=int)

def init(n,rng):
    return [rng.normal(0,np.sqrt(2/76),(76,64)).astype('f'), np.zeros(64,'f'),
            rng.normal(0,1/8,(64,n+3)).astype('f'),np.zeros(n+3,'f')]

def train(x,y,tokens,seed,stem="model",positions=None):
    rng=np.random.default_rng(seed)
    params=init(len(tokens),rng)
    mm=[np.zeros_like(a) for a in params]; vv=[np.zeros_like(a) for a in params]
    step=0
    for epoch in range(25):
        n=positions or len(x)
        indices=np.concatenate([rng.permutation(len(x)) for _ in range((n+len(x)-1)//len(x))])[:n]
        for ids in np.array_split(indices,(n+255)//256):
            step+=1
            inputs=x[ids]
            a,b,c,d=params
            h=np.maximum(inputs@a+b,0)
            z=h@c+d
            for i,v in enumerate((z[:,:3],z[:,3:])):
                v-=v.max(axis=1,keepdims=True)
                np.exp(v,out=v)
                v/=v.sum(axis=1,keepdims=True)
                v[np.arange(len(ids)),y[ids,i]]-=1
            z/=len(ids)
            dh=(z@c.T)*(h>0)
            grads=(inputs.T@dh,dh.sum(0),h.T@z,z.sum(0))
            rate=np.float32(.004*(.2+.8*(1-epoch/25))*np.sqrt(1-.999**step)/(1-.9**step))
            for w,grad,m,v in zip(params,grads,mm,vv):
                m*=.9; m+=.1*grad
                v*=.999; v+=.001*grad*grad
                w-=rate*m/(np.sqrt(v)+1.e-8)
    assert all(np.isfinite(a).all() for a in params)
    np.savez(HOME/f'{stem}-{seed}.npz',*params)
    z=np.maximum(x@a+b,0)@c+d
    return dict(seed=seed,parameters=sum(p.size for p in params),steps=step,
                practice_action=float((z[:,:3].argmax(1)==y[:,0]).mean()),
                practice_token=float((z[:,3:].argmax(1)==y[:,1]).mean()))

def readmodel(seed,stem='model'):
    with np.load(HOME/f'{stem}-{seed}.npz') as saved:
        return [saved[k] for k in saved.files]

def infer(s,walls,pair,params):
    a,b,c,d=params
    return np.maximum(features(s,walls,pair)@a+b,0)@c+d

if __name__=='__main__':
    data=json.loads((HOME/'practice.json').read_text())
    start=time.perf_counter()
    tokens,rules=vocab([a['path'] for a in data])
    discover=time.perf_counter()-start
    x,y=dataset(data,tokens)
    fit=[]
    for seed in SEEDS:
        t=time.perf_counter()
        out=train(x,y,tokens,seed)
        out['seconds']=round(time.perf_counter()-t,4)
        fit.append(out)
    info=dict(tokens=tokens,merges=rules,discovery_seconds=round(discover,5),samples=len(x),fit=fit)
    print(info)
    (HOME/'training.json').write_text(json.dumps(info,indent=2)+'\n')
