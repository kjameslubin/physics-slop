"""Exact checks for SHIFT.md. Run python3 -B check_shift.py."""
from collections import Counter, defaultdict
from fractions import Fraction as F
from itertools import product
from functools import lru_cache
from check_meta import extend, conditional, two
from check_inheritance import optimum

HALF = F(1,2)
N = 1 << 64
A = two(-56)
RATE = F(1,100)


def hit_curve(m, d=8, n=64):
    """Distribution of the probability that an outside rule looks familiar."""
    rate = Counter()
    t = max(0,m-1)
    a = two(d-n)
    for h,p in extend(t,d):
        for j,q in extend(t,n-d,h):
            rate[(two(h-j)-a)/(1-a)] += p*q
    assert sum(rate.values()) == 1 and min(rate) >= 0 and max(rate) <= 1
    return rate


def miss(m, d=8, n=64):
    return sum(f*p for f,p in hit_curve(m,d,n).items())


def detection_risk(m,pi,d=8,n=64):
    return sum(p*min(1-pi,pi*f) for f,p in hit_curve(m,d,n).items())


def mixed_score(m, pi, familiar=None, d=8, n=64):
    p0 = optimum(n,m)
    if familiar is None:
        familiar = optimum(d,m)
    return p0 + abs(1-pi/(1-two(d-n)))*(familiar-p0)


def clipped_miss(m,k,d=8,n=64):
    # Omit k slope bits from a single row. S is the familiar graph after
    # subtracting known terms, W is the part of S where all k inputs vanish.
    t = max(0,m-1)
    cover = F(0)
    for v,p in extend(t,d-k):
        for h,q in extend(t,k,v):
            for j,r in extend(t,1,h):
                hz = (1 << h)
                if j > h:
                    hz += (1 << h) - ((1 << v) if h-v == k else 0)
                for s,z in extend(t,n-d-1,j):
                    cover += p*q*r*z*hz*two(-s)
    a = two(d-n)
    return (cover-a)/(1-a)


def row_miss(m,rows,d=8,n=64):
    # Send 'rows' whole affine outputs. The true outside law still excludes
    # the entire original graph, not just the rows sent.
    a = two(d-n)
    return (sum(p*two(h-j)*q for h,p in extend(m-1,n-rows)
                for j,q in extend(m-1,rows,h))-a)/(1-a)


@lru_cache(None)
def mean_image_size(m):
    return sum(p*two(h) for h,p in extend(m-1,64))


def ceil_bits(x):
    g = max(0, x.numerator.bit_length()-x.denominator.bit_length())
    if 2**g < x:
        g += 1
    assert 2**g >= x and (g == 0 or 2**(g-1) < x)
    return g


def lower(m, rate=RATE):
    b = A+(1-A)*rate
    g = ceil_bits((1+(N-1)*(1/b-1)/(mean_image_size(m)-1))**9)
    while ranked_lower(m,g) > b:
        g += 1
    return g


def ranked_lower(m,g):
    # Round 2^(g/9) up on a binary grid. A larger denominator gives a
    # certified lower bound, even at nonintegral row counts.
    target = 1 << (g+540)
    lo, hi = 0, 1 << (60+(g+8)//9)
    while hi-lo > 1:
        mid = (hi+lo)//2
        if mid**9 < target:
            lo = mid
        else:
            hi = mid
    assert lo**9 < target <= hi**9
    z = F(hi, 1 << 60)
    return sum(p/(1+(two(h)-1)*(z-1)/(N-1)) for h,p in extend(m-1,64))


def upper(m, rate=RATE):
    b = A+(1-A)*rate
    x = (1+(N-1)*two(1-m))/b
    return 9*ceil_bits(x)


def robust_miss(m,g,alarm):
    collision = (1+two(g-504))/512
    second = 1+(two(m-1)-1)*collision
    return ((1-alarm)**2/second-A)/(1-A)


def small_bayes():
    # d=2, n=4. Enumerate all difference matrices, transcripts, and fresh
    # questions. A family consists of four points. At k>0 the message
    # leaves k input coefficients of one output unknown.
    n,d = 4,2
    for k in (0,1,2):
        copies = 1 << k
        counts = Counter(w | (((w & coeff).bit_count() % 2) << d)
                         for w in range(4) for coeff in range(copies))
        for m in range(1,5):
            inside, outside = 4*copies,12*copies
            splits = Counter()
            votes = Counter()
            for rows in product(range(16), repeat=m-1):
                cells = defaultdict(list)
                for x in range(16):
                    cells[tuple((x & row).bit_count()%2 for row in rows)].append(x)
                for xs in cells.values():
                    ni = sum(counts[x] for x in xs)
                    no = copies*len(xs)-ni
                    splits[ni,no] += 1
                    for test in range(16):
                        i = o = 0
                        for x in xs:
                            sign = (-1)**((x & test).bit_count())
                            i += sign*counts[x]
                            o += sign*(copies-counts[x])
                        votes[i,o] += 1
            total = 16**(m-1)
            actual = F(sum(v*no for (ni,no),v in splits.items() if ni), outside*total)
            assert actual == clipped_miss(m,k,d,n)
            if k == 0:
                assert actual == miss(m,d,n)
            fam = conditional(m,d-k,d,1)[0]
            for pi in [F(0), F(1,10), HALF, F(3,4), F(9,10), F(1)]:
                score = HALF+sum(v*abs((1-pi)*i/inside+pi*o/outside)
                                 for (i,o),v in votes.items())/(2*16*total)
                assert score == mixed_score(m,pi,fam,d,n)
                if k == 0:
                    risk = sum(v*min((1-pi)*i/inside,pi*o/outside)
                               for (i,o),v in splits.items())/total
                    assert risk == detection_risk(m,pi,d,n)
    print('72 Bayes prediction checks, 24 detector checks and 12 support checks passed')


def small_codes():
    # Assign the four scalar affine maps of one bit to two messages in
    # every possible way. Count optimal zero-alarm and arbitrary decisions.
    n,d = 2,1
    for code in product(range(2),repeat=4):
        messages = set(code)
        support, collision = F(0), F(0)
        for msg in messages:
            maps = [j for j in range(4) if code[j] == msg]
            counts = Counter(w + 2*((j >> 1) ^ (j & w)) for j in maps for w in (0,1))
            weight = F(len(maps),4)
            support += weight/len(counts)
            collision += weight*sum(F(i,2*len(maps))**2 for i in counts.values())
        assert (4*support)**2 <= len(messages)
        assert collision <= F(1,4)*(1+F(len(messages),4))
        for t in range(1,4):
            cover = F(0)
            for rows in product(range(4),repeat=t):
                images = [tuple((x & v).bit_count()%2 for v in rows) for x in range(4)]
                for msg in messages:
                    maps = [j for j in range(4) if code[j] == msg]
                    good = {images[w+2*((j>>1) ^ (j & w))] for j in maps for w in (0,1)}
                    cover += F(len(maps)*sum(y in good for y in images),16*4**t)
            assert cover >= sum(p/(1+(two(h)-1)*(4*support-1)/3)
                                for h,p in extend(t,n))
    print('All 16 one-bit encoders checked through three difference labels')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    small_bayes()
    small_codes()
    print('m    familiar        outside         recall 504       recall 501')
    for m in [10,11,12,13,14,15,16,17,18,19,32,64,65,66,67]:
        p0, fam = optimum(64,m), optimum(8,m)
        out = p0-A*(fam-p0)/(1-A)
        assert mixed_score(m,F(1,10)) == (9*fam+out)/10
        print(m, *[f'{float(x):16.10%}' for x in (fam,out,1-miss(m),1-clipped_miss(m,3))])
    for m in range(1,20):
        # When the alternative differs by one output bit, its image
        # overlaps with probability 2^(r-t). In this case the two votes
        # disagree on half the queries determined within the first graph.
        penalty = sum(p*two(2*r-8-(m-1)-1) for r,p in extend(m-1,8))
        alt = optimum(8,m)-penalty
        assert alt == 2*optimum(9,m)-optimum(8,m)
        if m in (11,12):
            print('One conflicting bit', m, float(alt), 'penalty', float(penalty))
    assert mixed_score(66,1) < F(9,10) <= optimum(64,67)
    assert miss(15) > RATE > miss(16)
    assert clipped_miss(16,3) > RATE > clipped_miss(17,3)
    assert robust_miss(16,503,RATE) > RATE
    assert robust_miss(15,504,RATE) > RATE
    assert conditional(11,5,8,1)[0] > F(9,10)
    print('503 bits at m=16, 1% false alarms, minimum miss >=',
          f'{float(robust_miss(16,503,RATE)):.10%}')
    print('m     support lower    row upper')
    for m in range(15,75):
        lo, hi = lower(m), upper(m)
        if m in (15,16,17,18,20,24,32,48,56,60,61,62,63,64,65,66,67,68,70,74):
            print(m,lo,hi)
        assert lo <= hi and hi-lo <= 9
        if hi <= 504:
            assert row_miss(m,hi//9) <= RATE
        if 16 <= m <= 59:
            assert hi-lo == 3
    assert lower(63) == upper(63) == 81
    assert lower(67) == upper(67) == 63
    assert ranked_lower(67,62) > F(10507,1000000)
    print('67 labels: miss with 7 rows',float(row_miss(67,7)))
    assert ceil_bits((1/(A+(1-A)*RATE))**9) == 60
