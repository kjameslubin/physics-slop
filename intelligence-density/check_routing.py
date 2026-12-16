"""Rational calculations and independent small-instance checks for ROUTING.md."""
from collections import Counter, defaultdict
from fractions import Fraction as F
from itertools import combinations, product
from math import comb, factorial, log2
from check_inheritance import optimum, ranks
from check_breadth import CONF, ceil_bits, one_family_inverse

COUNT = 224
BAD = F(comb(COUNT,2)*511, 2**56)


def pair_optimum(d, t):
    # t difference labels, after the first label removes the random offset.
    law = ranks(d,t)
    total = F(0)
    for h, ph in law.items():
        for j, pj in law.items():
            overlap = F(2)**(h+j-t)
            n, k = 1 << (d-h), 1 << (d-j)
            total += ph*pj*(2**h + 2**j - overlap/max(n,k))
    return (1+total/2**(d+1))/2


def transcript_optimum(d,t):
    # Two disjoint d-flats with 2d+1 independent directions including shift.
    size = 1 << (2*d+1)
    points = list(range(1 << d))+[(x << d)+(1 << (2*d)) for x in range(1 << d)]
    signs = [[(-1)**((x & q).bit_count()) for q in range(size)] for x in points]
    corr = 0
    for train in product(range(size),repeat=t):
        cells = defaultdict(list)
        for row in signs:
            cells[tuple(row[h] for h in train)].append(row)
        for cell in cells.values():
            corr += sum(abs(sum(values)) for values in zip(*cell))
    return (1+F(corr, len(points)*size**(t+1)))/2


def sample_bounds(n, t):
    k = n-1
    u = F(1,1 << t)
    a = k*u
    b = comb(k,2)*u**2
    c = comb(k,3)*u**3+b/3
    return 1-a/4+b/6-c/8, 1-(a-b)/4


def check_counts():
    # Any four, five, six or seven distinct nonzero difference vectors in
    # dimension three. Exhaust all matrices with up to three rows.
    cases = 0
    for t in range(1,4):
        kernels = Counter()
        for rows in product(range(8),repeat=t):
            mask = sum(1 << x for x in range(1,8)
                       if not any((x & q).bit_count() % 2 for q in rows))
            kernels[mask] += 1
        for k in range(4,8):
            for subset in combinations(range(1,8), k):
                mask = sum(1 << x for x in subset)
                counts = Counter()
                for ker, wt in kernels.items():
                    counts[(mask & ker).bit_count()] += wt
                score = sum(F(wt*(f+2),2*(f+1)) for f,wt in counts.items())/(8**t)
                ceiling = 1-F(8**t-counts[0],4*8**t)
                lo, hi = sample_bounds(k+1,t)
                assert lo <= score <= ceiling <= hi
                cases += 1
    print(cases,'small candidate-set and label-count combinations exhausted')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    assert BAD < F(1,2**32)
    for d,tmax in [(1,4),(2,2)]:
        for t in range(tmax+1):
            assert pair_optimum(d,t) == transcript_optimum(d,t)
    print('Eight pair optima checked by enumerating all cells and test masks')
    pair = pair_optimum(8,10)
    assert pair < F(9,10) < optimum(8,11)
    print(f'One law {float(optimum(8,11)):.10%}, two possible laws {float(pair):.10%}')
    check_counts()
    n = COUNT*256
    assert F(1,4)*F(1024,n) < (F(56682,100000)-F(1,2)-BAD)**2
    hi = sample_bounds(n,16)[1] + BAD
    lo = sample_bounds(n,17)[0] - BAD
    assert hi < CONF*F(9,10) < F(9,10) < lo
    print(f'Unknown assignment: upper at 17 {float(hi):.10%}, lower at 18 {float(lo):.10%}')
    size = factorial(COUNT)
    assert ceil_bits((CONF-BAD)*size) == ceil_bits(F(size)) == 1431
    joint = (CONF-BAD)*factorial(COUNT-16)*one_family_inverse(11)**16
    assert ceil_bits(joint) == 8942
    print(f'Index {log2(size):.9f} bits before rounding, joint lower {log2(joint.numerator)-log2(joint.denominator):.9f} bits')
    print('Index alone 1431 bits. Joint code 8942 to',1431+16*504,'bits.')
