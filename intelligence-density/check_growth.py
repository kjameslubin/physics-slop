"""Finite checks for GROWTH.md. Run python3 -B check_growth.py."""
from fractions import Fraction as F
from functools import lru_cache
from itertools import product
from math import sqrt


def batch_capacity(t, rounds):
    q, r = divmod(t, rounds)
    return (1+q)**(rounds-r)*(2+q)**r


@lru_cache(None)
def best(t, rounds):
    if rounds == 0:
        return 1
    return max((k+1)*best(t-k,rounds-1) for k in range(t+1))


def check_search():
    for t in range(31):
        for rounds in range(1,33):
            assert best(t,rounds) == batch_capacity(t,rounds)
    print("990 search budgets and round limits verified")
    for rounds in (1,2,3,12):
        k = batch_capacity(12,rounds)
        print(f"12 queries, rounds={rounds}: {k} histories. Fallback at p=1: {1/k:.8%}, p=.999: {max(0,1/k-2*sqrt(.001/k)):.8%}")


def partitions(n, masks=(), pos=0):
    if pos == n:
        yield masks
        return
    for i in range(len(masks)+1):
        work = list(masks)
        if i == len(work):
            work.append(1<<pos)
        else:
            work[i] |= 1<<pos
        yield from partitions(n,tuple(work),pos+1)


def check_cells(n=8):
    # Exact integration of the conditional Bayes risk with a fixed price
    # lambda for calling the oracle, over unions of continuous grid cells.
    # A state of size s has posterior CDF advancing by 1/s in member cells
    # and constant elsewhere. lambda in [0,1/2].
    count = 0
    for part in partitions(n):
        count += 1
        k = len(part)
        for price in [F(1,10),F(1,4),F(1,2)]:
            expected = F(0)
            for mask in part:
                s = mask.bit_count()
                # In the member cells the rank is uniform in [0,1].
                inner = F(s,n)*(price-price**2)
                below = 0
                for i in range(n):
                    if mask>>i & 1:
                        below += 1
                    else:
                        inner += min(F(below,s),F(s-below,s),price)/n
                expected += F(s,n)*inner
            benchmark = (price-price**2)/k
            assert expected >= benchmark
            if n%k == 0:
                # Equality for the equally sized contiguous partition.
                length = n//k
                if part == tuple(((1<<length)-1)<<(j*length) for j in range(k)):
                    assert expected == benchmark
    assert count == 4140
    print(f"{count} encodings of eight continuous intervals at three fallback prices verified")


def check_first_read(n=8):
    # For each bit function on n equal intervals, count the mass which
    # can halt correctly after one read for a query in each interval.
    for mask in range(1<<n):
        large = max(mask.bit_count(),n-mask.bit_count())
        for q in range(n):
            early = 0
            for group in (mask,mask^((1<<n)-1)):
                if group >> q == 0 or group & ((1<<(q+1))-1) == 0:
                    early += group.bit_count()
            assert early <= max(q,n-1-q)
            if early > n//2:
                assert early == large
    print("All first-read bit functions on the eight-cell grid verified")


def first_digit(base, j, cell):
    # Intervals numbered 0..base-1. Flag t says cell < t.
    # Query cell j. Signs -1,+1 mean the hidden cell is below, above.
    if j == 0:
        return (0 if cell < 1 else 1), 1
    if j == base-1:
        return (-1 if cell < j else 0), 1
    if j >= base-1-j:
        if cell < j:
            return -1,1
        return (0 if cell < j+1 else 1), 2
    if not cell < j+1:
        return 1,1
    return (-1 if cell < j else 0), 2


def check_development():
    for bits in range(1,10):
        k = 1<<bits
        for h in range(1,bits+1):
            b = 1<<h
            width = k//b
            reads = fallback = 0
            for i,j in product(range(k),repeat=2):
                sign,cost = first_digit(b,j//width,i//width)
                if not sign:
                    for shift in reversed(range(bits-h)):
                        cost += 1
                        if ((i^j)>>shift)&1:
                            sign = 1 if (i>>shift)&1 else -1
                            break
                assert sign == (i>j)-(i<j)
                reads += cost
                fallback += sign == 0
            assert F(fallback,k*k) == F(1,k)
            assert F(reads,k*k) == F(5,4)+F(5,2*b)-F(2,b*b)-F(2,k)
    print("Every cell pair checked for 45 grown layouts up to 512 cells")
    results = []
    for h in (1,4,6,12):
        b,k=1<<h,4096
        reads = F(5,4)+F(5,2*b)-F(2,b*b)-F(2,k)
        # Independently count first-digit reads over all coarse cell pairs.
        # Pair each equal coarse index with the binary-suffix comparison tree.
        width = k//b
        coarse = sum(first_digit(b,j,i)[1] for j in range(b) for i in range(b))
        nodes = width*width
        tail = 0
        while nodes > width:
            tail += nodes
            nodes //= 2
        assert reads == F(coarse*width*width + b*tail,k*k)
        assert reads + F(4,k) >= F(5,4)+F(1,4*(b+12-h))+F(2,k)
        results.append(reads)
        print(f"12 learned bits, {b-1+12-h} adult bits, {float(reads):.9f} expected reads, fallback 1/{k}")

    print("Break-even writes, 69 to 4095:",float(F(4095-69)/(results[2]-results[3])))


def check_inversion():
    # Dimensionless loss constraint y^(-a) + z y^b = 1.
    a,b=.34,.28
    for z in (1e-2,1e-3,1e-4,1e-5):
        lo,hi=1.,1.1
        for _ in range(70):
            mid = (lo+hi)/2
            if mid**(-a)+z*mid**b > 1:
                lo = mid
            else:
                hi = mid
        assert abs((hi-1)*a/z-1) < 4*z
    print("First-order expansion checked at four small dimensionless data terms")


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    check_search()
    check_cells()
    check_first_read()
    check_development()
    check_inversion()
