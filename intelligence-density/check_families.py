"""Finite checks for FAMILIES.md. Run python3 -B check_families.py."""
from fractions import Fraction as F
from itertools import product
from functools import lru_cache
from collections import Counter, defaultdict
from math import factorial
from check_meta import two, extend, memory_bound


@lru_cache(None)
def scores(c,m,d=8):
    # d unobserved local coordinates, c family coordinates.
    if not m:
        return two(-c), F(1,2), two(-1-c)
    t = m-1
    ident = answer = joint = F(0)
    for h,a in extend(t,d):
        for r,b in extend(t,c,h):
            p = two(r-h-c)
            ident += a*b*p
            answer += a*b*(1+two(r-d-c))/2
            joint += a*b*p*(1+two(h-d))/2
    return ident, answer, joint


def enumerate_scores(c,m,d):
    # Exhaust the raw affine labels including the unknown reversal.
    n = 1 << (c+d)
    labels = {(x,b): tuple(((x & q).bit_count()%2)^b for q in range(n))
              for x in range(n) for b in range(2)}
    total = [0,0,0]
    for train in product(range(n),repeat=m):
        votes = defaultdict(Counter)
        for (x,b),row in labels.items():
            transcript = tuple(row[q] for q in train)
            for mask,y in enumerate(row):
                votes[transcript,mask][x >> d,y] += 1
        for cell in votes.values():
            total[0] += max(cell[i,0]+cell[i,1] for i in range(1<<c))
            total[1] += max(sum(cell[i,b] for i in range(1<<c)) for b in (0,1))
            total[2] += max(cell.values())
    return tuple(F(v,2*n**(m+2)) for v in total)


def thresholds(c):
    limit = F(9,10)
    return tuple(next(m for m in range(30) if scores(c,m)[i] >= limit)
                 for i in range(3))


def size(k):
    return (k-1).bit_length()


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    for d,c in [(1,1),(1,2),(2,1)]:
        for m in range(4):
            assert scores(c,m,d) == enumerate_scores(c,m,d)
    print('12 exhaustive checks of all three marginal and joint optima')
    for c,expected in [(1,(12,12,12)),(2,(13,13,14)),(3,(15,14,15)),
                       (4,(16,15,16)),(8,(20,19,20))]:
        assert thresholds(c)==expected
        cost = size(factorial(2**c))
        print(2**c,expected,'name bits',cost)
        assert 2**(cost-1) < factorial(2**c) <= 2**cost
    id4,ans4,both4 = scores(2,13)
    print('Four families, 13 labels:',*[f'{float(v):.9%}' for v in (id4,ans4,both4)])
    assert min(id4,ans4) >= F(9,10) > both4
    assert scores(8,67,56)[2] < F(9,10) <= scores(8,68,56)[2]
    print('256 families, inherited bits to meet the joint target')
    for m in [20,24,32,48,60,66,67,68]:
        skipped = m-20
        hi = 17*(48-skipped)
        lo = memory_bound(16,48,m)[0]
        if m < 68:
            lo = max(lo,1)
        assert lo <= hi and hi-lo <= 65
        assert scores(8,m,8+skipped)[2] >= F(9,10)
        assert skipped == 48 or scores(8,m,9+skipped)[2] < F(9,10)
        print(m,lo,hi)
