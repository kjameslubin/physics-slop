"""Exact arithmetic for SPACE_TIME.md. Run python3 -B check_space_time.py."""
from fractions import Fraction as F
from math import comb, ceil, prod
from itertools import combinations, product
from collections import Counter


def law(n,m):
    # Rank counts over every ordered m-tuple of input rows.
    N = 1<<n
    counts = [1]+[0]*n
    for _ in range(m):
        counts = [(1<<r)*counts[r]+((N-(1<<(r-1)))*counts[r-1] if r else 0)
                  for r in range(n+1)]
    assert sum(counts)==N**m
    # Chances that j specified independent vectors belong to the span.
    return [sum(F(count,N**m)*prod(F((1<<r)-(1<<i),N-(1<<i)) for i in range(j))
                for r,count in enumerate(counts)) for j in (1,2,3)]


def one_read(n,m):
    N = 1<<n
    a,b,c = law(n,m) if m is not None else [F(1)]*3
    full = 1+(N-1)*a
    slack = full-F(4,5)*N
    if slack<0:
        return (1+full/N)/2,None,None
    d = 2*b-F(4,3)*c
    # Verify all competing lower bounds per bit removed without rounding.
    assert 0 < d <= min(a,b,3*b/4,(4*a-F(3,2))/3,(5*a-2)/4)
    assert 6*a-5*d>=0 and (6*a-5*d)**2 >= 6*a
    assert a > F(4,5)
    groups = slack//(3*d)
    assert 0<=groups<=N//4-1
    lo = ceil(N-1-slack/d)
    hi = N-1-3*groups
    assert 0<=hi-lo<=2 and (full-3*d*groups)/N >= F(4,5)
    return (1+full/N)/2,lo,hi


def sizes(n,t):
    N = 1<<n
    k,r = divmod(n,t)
    hi = (t+r)*(1<<k)-t
    def covers(b):
        return 25*sum(comb(b,i) for i in range(t+1))>=16*N
    a,z = 0,hi
    assert covers(z)
    while z>a+1:
        mid = (a+z)//2
        if covers(mid):
            z=mid
        else:
            a=mid
    return z,hi


def pm(x,q):
    return (-1)**((x&q).bit_count() & 1)


def exhaust():
    # All 4-row training inputs in dimension 3. Aggregate by span.
    n,m = 3,4
    points = range(1<<n)
    spans = Counter()
    for rows in product(points,repeat=m):
        sp = {0}
        for row in rows:
            sp |= {v^row for v in sp}
        spans[frozenset(sp)] += 1
    a,b,c = law(n,m)
    for j,p in enumerate((a,b,c),1):
        assert F(sum(v for sp,v in spans.items() if all(1<<i in sp for i in range(j))),8**m)==p
    # All nonempty groups of masks and all choices of answer polarity.
    # Independently optimize the stored bit within every posterior cell.
    best = {}
    for h in range(1,8):
        top = F(0)
        for masks in combinations(range(1,8),h):
            for signs in product((-1,1), repeat=h):
                scores = [sum(s*pm(x,q) for q,s in zip(masks,signs)) for x in points]
                total = 0
                for sp,num in spans.items():
                    cells = Counter()
                    for x,score in enumerate(scores):
                        cells[tuple(pm(x,q) for q in sp)] += score
                    total += num*sum(map(abs,cells.values()))
                top=max(top,F(total,8**(m+1)))
        best[h]=top
    assert best[1]==a and best[4]==4*a-6*b+4*c
    print("n=3: 4,096 training designs and 2,186 signed groups verified.")
    # Directly exercise a packed subset table at every read depth for n=6.
    for t in range(1,7):
        widths = [6//t+(i<6%t) for i in range(t)]
        for x in range(64):
            table = []
            off=0
            for w in widths:
                table.append([pm(x,u<<off) for u in range(1,1<<w)])
                off+=w
            assert sum(map(len,table)) == sizes(6,t)[1]
            for q in range(64):
                off=0
                y=1
                for row,w in zip(table,widths):
                    part=(q>>off)&((1<<w)-1)
                    if part:
                        y*=row[part-1]
                    off+=w
                assert y==pm(x,q)
    print("n=6: all 24,576 block-table queries verified.")


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    exhaust()
    print("Examples | unconstrained accuracy | one-read lower and upper bounds in bits | table fraction")
    for m in (64,65,66,67,68,69,70,72,None):
        p,x,y=one_read(64,m)
        print(m, f"{float(p):.8%}",x,y, f"{y/2**64:.8%}" if y else 'infeasible')
    print("Reads | lower and upper deployed bits, 66+ examples")
    for t in (1,2,4,8,16,32,64):
        print(t,*sizes(64,t))
