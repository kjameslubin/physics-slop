"""Task generator and oracle. Search only receives training records."""
from engine import np, SEEDS, swap
from machine import op

def flip(p,j=1):
    return tuple(a^j for a in p)

def canon(p):
    return flip(p,p[0]&1)

def stream(seed):
    g=np.random.default_rng(348002+seed)
    def bit():
        return int(g.integers(2))
    def pick(l):
        return l[int(g.integers(len(l)))]
    def add(l,make,n):
        while len(l)<n:
            p=make()
            if p not in l:
                l.append(p)
    def small():
        k=int(g.integers(1,7))
        return canon(tuple(int(t)*2+((k>>i)&1) for i,t in enumerate(g.permutation(3))))
    a=[]
    add(a,small,3)
    def pair():
        i,j=g.choice(3,2,replace=False)
        return a[i]+flip(a[j],bit())
    b=[]
    add(b,pair,4)
    def wrap(p):
        w=flip(p,bit())
        t=(int(g.integers(6)),)
        return w+t if bit() else t+w
    def deep():
        return flip(pick(b),bit())+(int(g.integers(6)),)+flip(pick(b),bit())
    def other():
        while True:
            p=tuple(map(int,g.integers(6,size=13)))
            if all(canon(p[j:j+3]) not in a for j in range(11)):
                return p
    tasks=[]
    for level,pool,n in [('short',a,8),('middle',b,8)]:
        block=[]
        for motif in pool:
            group=[]
            add(group,lambda:wrap(motif),n)
            block.extend(group)
        g.shuffle(block)
        tasks.extend((level,p) for p in block)
    for level,make,n in [('deep',deep,48),('unrelated',other,12)]:
        group=[]
        add(group,make,n)
        tasks.extend((level,p) for p in group)
    assert len(set(p for _,p in tasks))==116
    return tasks,a,b

def examples(seed,index,test=False):
    g=np.random.default_rng([716534,seed,index])
    x=g.integers(0,65536,(3,1088),dtype=np.uint16)
    return x[:,64:] if test else x[:,:64]

def answer(p,items):
    x,u,v=items.astype('int64')
    for a in p:
        c=(u,v)[a%2]
        left=op(a//2,x>>8,c>>8)
        right=op(a//2,x&255,c&255)
        x=swap((left<<8)|right)
    return x.astype('uint16')
