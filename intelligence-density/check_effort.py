"""Certified arithmetic for the training protocols in EFFORT.md."""
from fractions import Fraction as F
from itertools import combinations
from math import comb, factorial


def random_floor(m, trials, slack=6):
    n, g = 512, 32
    p = F(comb(m-slack, g), comb(n, g))
    # (1-p)^trials <= exp(-p*trials). Bound exp from below by
    # truncating its series for the positive argument.
    x = trials*p
    miss = 1/sum(x**i/factorial(i) for i in range(61))
    other = F(1, 2**slack) + F(comb(n, g), 2**m)
    return 1-(miss+other)/2


def odd(n, r, b):
    return F(sum(comb(r, i)*comb(n-r, b-i)
                 for i in range(1, min(b, r)+1, 2)), comb(n, b))


def depth(r):
    for a, h in ((27, 3), (14, 4), (7, 5), (4, 6), (2, 7)):
        if r >= a:
            return h
    raise ValueError('Handle the last field by ordinary binary search')


def adaptive_cdf(budget, scale, upper=False):
    # Bound the CDF in fixed-point arithmetic rounded outwards at each step.
    prev = [scale*int(t >= 9) for t in range(budget+1)]
    for r in range(2, 33):
        h = depth(r)
        p = odd(480+r, r, 2**h)
        a, b = p.numerator, p.denominator
        cur = [0]*(budget+1)
        for t in range(1, budget+1):
            value = (b-a)*cur[t-1]
            if t >= h+1:
                value += a*prev[t-h-1]
            cur[t] = (value + (b-1 if upper else 0))//b
        prev = cur
    return F(prev[-1], scale)


def small_search():
    # Verify the odd-subset counts and each bisection path without a
    # distributional assumption about which marked fields remain.
    n = 10
    count = 0
    for r in range(1, 6):
        marked = set(range(r))
        for h in range(4):
            hits = 0
            for sub in combinations(range(n), 2**h):
                if len(marked.intersection(sub)) % 2 == 0:
                    continue
                hits += 1
                for _ in range(h):
                    half = len(sub)//2
                    left = sub[:half]
                    sub = left if len(marked.intersection(left)) % 2 else sub[half:]
                assert len(sub) == 1 and sub[0] in marked
            assert F(hits, comb(n, 2**h)) == odd(n, r, 2**h)
            count += hits
    print(count, 'odd subsets checked through the final bisection')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    for power, m, low in [(1, 448, 9825), (2, 384, 9921), (3, 320, 9921), (4, 256, 9525)]:
        score = random_floor(m, 512**power)
        assert score >= F(low, 10000)
        print(f'{m} random projects, {512**power:,} systems/check: >= {float(score):.9%} before rounding')
    small_search()
    lo, hi = (adaptive_cdf(243, 10**24, up) for up in (False, True))
    assert lo < hi and hi-lo < F(1, 10**18)
    score = (1+F(31, 32)*lo)/2
    assert lo > F(8298, 10000) and score > F(9019, 10000)
    print(f'243 queries after the split: completion {float(lo):.12%}, score >= {float(score):.12%} before rounding')
    assert 25*2**168 < 16*comb(512, 32) <= 25*2**169
