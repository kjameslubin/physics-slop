"""Run python3 -B check_hidden_sites.py. No large parameter searches."""
from collections import Counter
from fractions import Fraction as F
from itertools import combinations, product
from math import comb

H, W = 224, 256
N = H*W


def moments(n, t, dependent):
    u = F(1, 2**t)
    a = (n-1)*u
    b = comb(n-1, 2)*u**2
    c = comb(n-1, 3)*u**3 + dependent*(u**2-u**3)
    return a, b, c


def small():
    # Three two-point affine graphs in four dimensions. Each point has a
    # unique switch vector. Test the posterior and the policy on every mask.
    points = [0, 3, 4, 7, 8, 15]
    masks = range(16)
    parity = [[(x & q).bit_count() % 2 for q in masks] for x in masks]
    for t in range(4):
        errors = [F(0)] * len(points)
        events = [Counter() for x in points]
        optimal_errors = 0
        for history in product(masks, repeat=t):
            bins = {}
            for i, x in enumerate(points):
                bins.setdefault(tuple(parity[x][q] for q in history), []).append(i)
            for ids in bins.values():
                k = len(ids)
                for i in ids:
                    events[i][k-1] += 1
                for q in masks:
                    ones = sum(parity[points[i]][q] for i in ids)
                    optimal_errors += min(ones, k-ones)
                    for i in ids:
                        if k > 3 or 2*ones == k:
                            errors[i] += F(1,2)
                        else:
                            errors[i] += int((2*ones > k) != parity[points[i]][q])
        for i, x in enumerate(points):
            others = [u for u in points if u != x]
            dep = sum((a ^ b ^ c) == x for a,b,c in combinations(others, 3))
            a, b, c = moments(len(points), t, dep)
            actual = [F(sum(comb(k, j)*v for k,v in events[i].items()), 16**t)
                      for j in range(1,4)]
            assert actual == [a, b, c]
            assert errors[i]/(16**(t+1)) <= (a-b+2*c)/4
        assert F(optimal_errors, len(points)*16**(t+1)) >= (a-b)/4
    print('Small instance: all 4,369 histories, 6 truths and 16 test masks passed.')


def full():
    duplicate = F(comb(H, 2)*W, 2**56)
    mean_cross = F(comb(N, 3)*H, 4*2**56)
    good = 1 - duplicate - mean_cross/101
    assert good > F(99975, 100000)
    print('Probability of simultaneous guarantee >=', float(good))
    # Square the correlation gap to avoid any rounded square roots.
    assert F(2**10, N) < (2*(F(56682,100000)-duplicate)-1)**2
    a, b, _ = moments(N, 16, 0)
    ceiling = 1 - (a-b)/4 + duplicate
    assert ceiling < F(87696, 100000) < F(99,100)*F(9,10)
    print('17 labels, mean upper bound', float(ceiling))
    internal = (W-1)*(W-2)//6
    assert internal*6 == (W-1)*(W-2)
    a, b, c = moments(N, 17, internal+100)
    score = 1 - (a-b+2*c)/4
    assert score > F(90757, 100000)
    print('18 labels, per-site lower bound on good worlds', float(score))


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    full()
    small()
