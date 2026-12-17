from cases import *
from itertools import combinations

OFFSET=500000
def masks():
    for x in range(7):
        pos=[i for i in range(7) if i!=x]
        for rest in combinations(pos[1:],2):
            yield ''.join('X' if j==x else 'A' if j in (pos[0],*rest) else 'B' for j in range(7))

def layout_cases(seed):
    cases=generate(seed+OFFSET)
    g=np.random.default_rng([2495,seed])
    def changes(mask):
        w=mask.replace('X','')
        return sum(a!=b for a,b in zip(w,w[1:]))
    options=[m for m in masks() if changes(m)>=3 and m!='ABABABX']
    g.shuffle(options)
    mask='ABABABX' if seed==17 else options[0]
    left,right=map(int,g.integers(4,size=2))
    bases={}
    for kind,p,j,i,k,rate in cases[:64]:
        if 0<=j<8:
            w=p[:i]+p[i+1:]
            bases[j]=flip(w,w[0]%2)
    seen={r[1] for r in cases if r[0]!='weave'}
    pairs=list(combinations(range(8),2))
    g.shuffle(pairs)
    where=[i for i,row in enumerate(cases) if row[0]=='weave']
    assert len(where)==32 and len(bases)==8
    g.shuffle(where)
    for num,i in enumerate(where):
        rate=cases[i][-1]
        if num>=24:
            while True:
                p=tuple(map(int,g.integers(6,size=7)))
                if p not in seen:
                    break
            cases[i]=('random',p,-1,-1,-1,rate)
        else:
            a,b=pairs[num]
            if g.integers(2):
                a,b=b,a
            for _ in range(100):
                aa=iter(flip(bases[a][left:left+3],int(g.integers(2))))
                bb=iter(flip(bases[b][right:right+3],int(g.integers(2))))
                t=int(g.integers(6))
                p=tuple(next(aa) if m=='A' else next(bb) if m=='B' else t for m in mask)
                if p not in seen:
                    break
            assert p not in seen
            cases[i]=('weave',p,a,b,t,rate)
        seen.add(p)
    assert len(seen)==256
    return cases,mask,left,right

if __name__=='__main__':
    assert len(set(masks()))==70
    with (ROOT/'layout.bin').open('wb') as f:
        for seed in SEEDS:
            cases,_,_,_=layout_cases(seed)
            for i,(_,p,*rest) in enumerate(cases):
                x=inputs(seed+OFFSET,i)
                np.c_[x,answer(p,x)].astype('<i4').tofile(f)
