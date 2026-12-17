from pathlib import Path
import numpy as np
ROOT=Path(__file__).resolve().parent
SEEDS=(17,29,43,61,83,101,127,149)
N=256
TEST=1024

def flip(p,j):
    return tuple(t^j for t in p)

def generate(seed):
    g=np.random.default_rng([760104,seed])
    def sample(n):
        return int(g.integers(n))
    def word(k):
        return tuple(map(int,g.integers(6,size=k)))
    bases=[]
    while len(bases)<16:
        p=tuple(2*int(a)+sample(2) for a in g.permutation([0,0,1,1,2,2]))
        p=flip(p,p[0]%2)
        if p not in bases:
            bases.append(p)
    seen=set()
    support=[]
    probes={k:[] for k in ('intact','insert','hole','weave','random')}
    def put(out,kind,p,base=-1,slot=-1,arg=-1):
        if p in seen:
            return False
        seen.add(p)
        out.append((kind,p,base,slot,arg))
        return True
    def make(b,pos,k,s):
        return flip(b[:pos]+(k,)+b[pos:],s)
    for j,p in enumerate(bases[:8]):
        # Two tasks at each outside position. Never show an internal insertion.
        for slot in [0,6]:
            opts=[(int(a),sample(2)) for a in g.permutation(6)]
            num=0
            for a,f in opts:
                num+=put(support if num<2 else probes['intact'],'support' if num<2 else 'intact',
                         make(p,slot,a,f),j,slot,a)
                if num==4:
                    break
            assert num==4
        count=0
        for slot in map(int,g.permutation([1,2,3,4,5])):
            for _ in range(100):
                a=sample(6)
                if put(probes['insert'],'insert',make(p,slot,a,sample(2)),j,slot,a):
                    count+=1
                    break
            if count==4:
                break
        assert count==4
    for j,p in enumerate(bases[8:],8):
        slot=1+sample(5)
        train=list(map(int,g.permutation(6)))
        for a in train[:3]:
            f=sample(2)
            assert any(put(support,'support',make(p,slot,a,b),j,slot,a) for b in [f,1-f])
        opts=[(a,f) for a in train[3:] for f in (0,1)]
        g.shuffle(opts)
        count=0
        for a,f in opts:
            count+=put(probes['hole'],'hole',make(p,slot,a,f),j,slot,a)
            if count==4:
                break
        assert count==4
    while len(support)<64:
        put(support,'support',word(7))
    while len(probes['weave'])<32:
        i,j=g.choice(8,2,replace=False)
        a=flip(bases[int(i)][:3],sample(2))
        b=flip(bases[int(j)][:3],sample(2))
        put(probes['weave'],'weave',tuple(t for pair in zip(a,b) for t in pair)+(sample(6),))
    while len(probes['random'])<64:
        put(probes['random'],'random',word(7))
    g.shuffle(support)
    reuse=probes['intact']+probes['insert']+probes['hole']
    outside=probes['weave']+probes['random']
    g.shuffle(reuse)
    g.shuffle(outside)
    ordered=[(*r,-1) for r in support]
    for rate in map(int,g.permutation([0,25,75,100])):
        m=48*rate//100
        period=[reuse.pop() for _ in range(m)]+[outside.pop() for _ in range(48-m)]
        g.shuffle(period)
        ordered.extend((*r,rate) for r in period)
    assert len(seen)==len(ordered)==N
    return ordered

def inputs(seed,i,test=False):
    return np.random.default_rng([191715,seed,i,int(test)]).integers(-1000000,1000001,
                                 (TEST if test else 64,5),dtype='int32')

def answer(seq,x):
    a,b,d,u,v=x.astype(np.int64).T
    for t in seq:
        c=(u,v)[t%2]
        if t<2:
            h=np.sign(a)*(np.abs(a)//2)+b+c
        elif t<4:
            h=np.maximum(a,0)-d+c
        else:
            h=a.clip(-500000,500000)+np.where(b>0,d,-d)-c
        a,b,d=b,d,h
    return np.stack((a,b,d),axis=1).astype('int32')

if __name__=='__main__':
    with (ROOT/'training.bin').open('wb') as f:
        for seed in SEEDS:
            for i,(_,p,*rest) in enumerate(generate(seed)):
                x=inputs(seed,i)
                np.c_[x,answer(p,x)].astype('<i4').tofile(f)
    print(len(SEEDS)*N,'training tasks')
