"""Exact finite checks for META.md. Run python3 -B check_meta.py."""
from collections import Counter, defaultdict
from functools import lru_cache
from fractions import Fraction as Q
from itertools import product
from math import prod, log2
from check_inheritance import optimum, ranks

HALF = Q(1,2)
TARGET = Q(9,10)


def two(e):
    return Q(2)**e


@lru_cache(None)
def extend(rows, columns, start=0):
    """Rank after adding uniform columns to a fixed rank start."""
    counts = {start: 1}
    for _ in range(columns):
        after = Counter()
        for v,count in counts.items():
            after[v] += count << v
            if v < rows:
                after[v+1] += count*((1<<rows)-(1<<v))
        counts = after
    assert sum(counts.values()) == 1 << (rows*columns)
    return [(v,Q(count,1<<(rows*columns))) for v,count in counts.items()]


@lru_cache(None)
def conditional(m,r,d,D):
    """Return the optimal accuracy and the main, symmetric term."""
    if m==0:
        return HALF,HALF
    t=m-1
    weight = two(r-d)
    score = base = Q(0)
    for i,pi in extend(t,r):
        a = two(i-r)
        base += pi*weight*a
        for j,pj in extend(t,D,i):
            b=two(j-r-D)
            for h,ph in extend(t,d-r,j):
                c = two(h-d-D)
                assert 0 <= c <= b <= a <= 1
                value = c + 2*weight*(1-two(i-j))*(b-c) + weight*(a-b)
                assert 0 <= value-weight*a <= 2*two(t-d-D)
                score += pi*pj*ph*value
    return (1+score)/2,(1+base)/2


@lru_cache(None)
def result(k,m,d=8,D=56):
    if k==0:
        return optimum(d+D,m),HALF
    parts = [(p,conditional(m,r,d,D)) for r,p in extend(d,k-1)]
    return tuple(sum(p*z[i] for p,z in parts) for i in (0,1))


def threshold(k,target=TARGET):
    lo,hi = 0,80
    while hi-lo>1:
        mid=(lo+hi)//2
        if result(k,mid)[0]>=target:
            hi=mid
        else:
            lo=mid
    assert result(k,lo)[0]<target<=result(k,hi)[0]
    return hi


def memory_bound(d,D,m):
    # Any G-bit advice: 2^G >= rho * V(.8)^2 * 2^((d+1)*(D+d-m+1)).
    removed=[Q(0)] + [two(i-d) for i in range(d)]
    rho=prod(1-v for v in removed)
    V=prod((Q(4,5)-v)/(1-v) for v in removed)
    needed = rho*V**2 * two((d+1)*(D+d-m+1))
    g=max(0,needed.numerator.bit_length()-needed.denominator.bit_length())
    if two(g)<needed:
        g+=1
    assert two(g)>=needed and (not g or two(g-1)<needed)
    return g,log2(needed)


def small_exact(k,m):
    # Exhaust the actual training transcripts. No change of basis or rank formula.
    # d=D=1. A past input w and its output Aw+c are observed in full.
    # A past offset b is independent and can be dropped.
    full = Counter()
    for a,c in product(range(2),repeat=2):
        for previous in product(range(2),repeat=k):
            history=tuple((w,(a&w)^c) for w in previous)
            for w,b in product(range(2),repeat=2):
                x=w | (((a&w)^c)<<1)
                obs=tuple(((q&x).bit_count()&1)^b for q in range(4))
                full[history,obs]+=1
    hits=0
    for masks in product(range(4),repeat=m):
        pools=defaultdict(lambda:[0,0])
        for (history,obs),cnt in full.items():
            y=tuple(obs[q] for q in masks)
            for q,value in enumerate(obs):
                pools[history,y,q][value]+=cnt
        hits += sum(max(p) for p in pools.values())
    return Q(hits,sum(full.values())*4**(m+1))


def check_omissions(d=3,k=2):
    # Hide k coefficients in one output row. Enumerate all raw assignments.
    n=d+1
    votes = Counter()
    for coef,w in product(range(1<<k),range(1<<d)):
        x=w | (((w & coef).bit_count()&1)<<d)
        votes[x]+=1
    for t in range(4):
        hits=0
        for rows in product(range(1<<n),repeat=t):
            groups=defaultdict(Counter)
            for x,count in votes.items():
                y=tuple((x&q).bit_count()&1 for q in rows)
                groups[y][x]=count
            for cell in groups.values():
                size=sum(cell.values())
                for q in range(1<<n):
                    ones=sum(c for x,c in cell.items() if (x&q).bit_count()&1)
                    hits+=max(ones,size-ones)
        assert Q(hits,sum(votes.values())*(1<<n)**(t+1))==conditional(t+1,d-k,d,1)[0]


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError("Enable Python assertions")
    for k,m in product(range(5),repeat=2):
        assert small_exact(k,m)==result(k,m,1,1)[0]
    check_omissions()
    print('Passed 25 full transcript checks, plus direct omitted-coefficient enumeration.')
    for k in range(1,17):
        for m in range(1,17):
            assert result(k,m)[1]==result(m,k)[1]
            p,base = result(k,m)
            assert 0<=p-base<=two(m-65)
    print('Verified symmetry and remainder for a 16 by 16 grid.')
    print('K   success@11  m85   m90   m95    last miss at 90%  first hit')
    for k in (0,4,6,7,8,9,10,11,12,13,14,16,20):
        m=threshold(k)
        print(f'{k:2} {float(result(k,11)[0]):12.8%} {threshold(k,Q(17,20)):4} {m:5} {threshold(k,Q(19,20)):5} {float(result(k,m-1)[0]):16.8%} {float(result(k,m)[0]):14.8%}')
    assert [threshold(k) for k in [0,10,11,12]]==[67,61,12,11]
    assert result(11,11)[0]<TARGET<=result(12,11)[0]
    for m in (11,12,16,32,48,64,66,67):
        upper=9*max(0,67-m)
        assert optimum(8+min(56,m-11),m) >= TARGET
        g,log=memory_bound(8,56,m)
        assert upper >= g and upper-g <= 26
        print('m',m,'log bound',round(log,6),'integer lower',g,'row upper',upper)
    assert memory_bound(8,56,11)[0]==478
    for m in range(11,68):
        bound=memory_bound(8,56,m)[0]
        assert bound<=9*(67-m)<=bound+26
    compressed = conditional(11,5,8,1)[0]
    assert compressed>TARGET>conditional(11,4,8,1)[0]
    full17=ranks(8,16)[8]
    print('501 bits, known law',float(compressed),'17 prior tasks, lower',float(HALF+full17*(compressed-HALF)))
    assert HALF+full17*(compressed-HALF)>TARGET
    u=Q(255,256)**12
    coverage=2*optimum(8,12)-1
    unseen=HALF+(1-(1-coverage)/u)*(optimum(8,11)-HALF)
    b=2*optimum(8,10)-1
    upper10=HALF+(b+(1-2*b)*(1-u))/(2*u)
    assert upper10<TARGET<unseen
    print('No repeated w, upper at 10, achieved at 11:',float(upper10),float(unseen))
    print('504 bits, 12 prior tasks, completion',float(HALF+(optimum(8,12)*2-1)*(optimum(8,11)-HALF)))
    assert HALF+(optimum(8,12)*2-1)*(optimum(8,11)-HALF)>TARGET
