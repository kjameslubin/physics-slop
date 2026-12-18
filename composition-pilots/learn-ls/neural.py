"""Small direct neural baseline for plain output. No options are learned by this model."""
import os
for key in ('OPENBLAS_NUM_THREADS','VECLIB_MAXIMUM_THREADS','MKL_NUM_THREADS','OMP_NUM_THREADS'):
    os.environ[key]='1'
import numpy as np
from functools import cmp_to_key
from contextlib import nullcontext
from worlds import training,generated,installed,observe,stream,make
from train import load,save,ROOT
from language import select

def visible_features(rows):
    x=np.zeros((len(rows),5*257))
    for i,row in enumerate(rows):
        for j,k in enumerate((0,1,2,3,-1)):
            x[i,j*257+(row[0][k] if k<len(row[0]) else 256)]=1
    return x

def order_features(rows):
    x=np.full((len(rows),35),-1,dtype=np.int64)
    for i,(s,size,kind,length,_) in enumerate(rows):
        x[i,:min(32,len(s))]=list(s[:32])
        x[i,32:]=(size,kind,length)
    return x

def examples():
    a=[];b=[];c=[];d=[]
    for fixture in training():
        with make(fixture) as p:
            rows=list(stream(p));out=observe(p,'')
            assert all(b'\n' not in r[0] for r in rows)
            ordered=out[:-1].split(b'\n') if out else []
            pos={name:i for i,name in enumerate(ordered)}
            a.extend(visible_features(rows));b.extend(r[0] in pos for r in rows)
            known=[r for r in rows if r[0] in pos]
            features=order_features(known)
            for i,left in enumerate(known):
                for j,right in enumerate(known):
                    if i==j:continue
                    c.append(np.sign(features[i]-features[j]))
                    d.append(pos[left[0]]<pos[right[0]])
    return tuple(np.array(x,dtype=float) for x in (a,b,c,d))

def fit(x,y,width,rng):
    # One hidden tanh layer, logistic loss, Adam.
    params=[rng.normal(0,.12,(x.shape[1],width)),np.zeros(width),
            rng.normal(0,.12,width),np.zeros(1)]
    m=[np.zeros_like(p) for p in params];v=[np.zeros_like(p) for p in params]
    for t in range(1,251):
        w,b,z,h=params
        a=np.tanh(x@w+b)
        dy=(1/(1+np.exp(-(a@z+h)))-y)/len(y)
        da=dy[:,None]*z*(1-a*a)
        grads=[x.T@da,da.sum(0),a.T@dy,dy.sum(keepdims=True)]
        for i,g in enumerate(grads):
            m[i]=.9*m[i]+.1*g
            v[i]=.999*v[i]+.001*g*g
            params[i]-=.02*(m[i]/(1-.9**t))/(np.sqrt(v[i]/(1-.999**t))+1e-8)
    return params

def score(x,net):
    w,b,z,h=net
    return np.tanh(x@w+b)@z+h[0]

def render(names):return b''.join(n+b'\n' for n in names)

def infer(rows,weights,ref_keep):
    v,o=weights
    keep=score(visible_features(rows),v)>0
    x=order_features(rows)
    def compare(i,j):
        d=np.sign(x[i]-x[j])
        return float(score(-d,o)-score(d,o))
    def ranked(mask):
        idx=sorted((i for i,r in enumerate(rows) if mask[i]),key=cmp_to_key(compare))
        return render(rows[i][0] for i in idx)
    return ranked(keep),render(sorted(row[0] for row,t in zip(rows,keep) if t)),ranked(ref_keep)

def main():
    x,y,u,v=examples()
    nets=[]
    for seed in range(5):
        rng=np.random.default_rng(seed)
        nets.append((fit(x,y,8,rng),fit(u,v,12,rng)))
    data=dict(visibility_examples=len(x),ordered_pairs=len(u),
              parameters=sum(a.size for m in nets[0] for a in m),seeds=list(range(5)))
    data['train']=[dict(visibility=int(np.sum((score(x,m[0])>0)==y)),order=int(np.sum((score(u,m[1])>0)==v))) for m in nets]
    np.savez_compressed(ROOT/'network.npz',**{f'w{j}_{i}':w for j,m in enumerate(nets[0]) for i,w in enumerate(m)})
    # Correct visibility is used only to isolate ranking errors in the third score.
    _,*cond=load('model.json')['base'][1]
    totals={}
    for category,sources in [('fixture',[make(f) for _,f in generated()]),('installed',[nullcontext(f) for f in installed()])]:
        matrix=np.zeros((5,3),dtype=int)
        for src in sources:
            with src as p:
                rows=list(stream(p));target=observe(p,'')
                ref_keep=[not select(r,cond) for r in rows]
                assert render(sorted(r[0] for r,keep in zip(rows,ref_keep) if keep))==target
                for i,m in enumerate(nets):
                    matrix[i]+=[int(out==target) for out in infer(rows,m,ref_keep)]
        totals[category]=dict(directories=len(sources),counts=matrix.tolist())
    data.update(columns=['both_learned','true_sort','true_filter'],tests=totals)
    data['combined']=(np.array(totals['fixture']['counts'])+np.array(totals['installed']['counts'])).tolist()
    save('neural-results.json',data);print(data)
if __name__=='__main__':main()
