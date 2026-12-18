"""Rank anonymous predicates, then find a consistent three-input truth table."""
from algebra import np
from time import perf_counter

def stats(X,y):
    pos=(X&y).sum(1)
    count=X.sum(1)
    neg=count-pos
    return np.stack((pos,neg,y.sum()-pos,len(y)-y.sum()-neg),axis=1)/len(y)

def mi(s):
    table=s.reshape(len(s),2,2)
    marg=table.sum(1,keepdims=True)*table.sum(2,keepdims=True)
    return (table*np.log((table+1e-16)/(marg+1e-16))).sum((1,2))

def priority(mode,X,y,net):
    if mode=='random':return np.arange(len(X))
    s=stats(X,y)
    if mode=='greedy':
        code=np.zeros(len(y),int)
        used=[]
        for step in range(3):
            score=np.zeros(len(X))
            for j in range(2**step):
                ids=code==j
                if ids.any():
                    score+=mi(stats(X[:,ids],y[ids]))*ids.sum()/len(y)
            score[used]=-np.inf
            used.append(int(score.argmax()))
            code=code*2+X[used[-1]]
        return np.array(used+[int(i) for i in np.argsort(-mi(s)) if i not in used])
    if mode=='neural':
        h=s.astype('f')
        for i in range(0,len(net),2):
            h=h@net[i]+net[i+1]
            if i<len(net)-2:
                h=np.maximum(h,0)
        score=h[:,0]
    elif mode=='mi':
        score=mi(s)
    elif mode=='corr':
        a,b,c,d=s.T
        score=np.abs(a*d-b*c)/np.sqrt(np.maximum((a+b)*(c+d)*(a+c)*(b+d),1e-16))
    else:
        raise ValueError(mode)
    return np.argsort(-score,kind='stable')

def bits(a):
    return int.from_bytes(np.packbits(a,bitorder='little').tobytes(),'little')
def fit(mode,X,y,net):
    start=perf_counter()
    rank=priority(mode,X,y,net)
    positive=bits(y)
    negative=bits(~y)
    masks=[bits(X[j]) for j in rank]
    comp=[~x for x in masks]
    checked=0
    for c in range(2,len(X)):
        u,v=masks[c],comp[c]
        for b in range(1,c):
            k,l=masks[b],comp[b]
            kv,ku,lv,lu=k&v,k&u,l&v,l&u
            for a in range(b):
                checked+=1
                code=0
                for j,group in enumerate((lv,lu,kv,ku)):
                    bucket=group&comp[a]
                    if bucket&positive:
                        if bucket&negative:break
                        code|=1<<j
                    bucket=group&masks[a]
                    if bucket&positive:
                        if bucket&negative:break
                        code|=1<<(j+4)
                else:
                    return dict(chosen=[int(rank[j]) for j in (a,b,c)],code=code,checked=checked,
                                rank=c+1,elapsed=perf_counter()-start)
    return dict(chosen=[],code=0,checked=checked,rank=len(X),elapsed=perf_counter()-start)
