"""Exact calculations for COVERAGE.md. Python standard library only."""
from collections import Counter
from fractions import Fraction as Q
from functools import lru_cache
from itertools import product

from check_inheritance import optimum, ranks
from check_meta import conditional, result

P = lru_cache(None)(optimum)
half = Q(1, 2)


def outside(m, r, d=8, D=56):
    """Optimum given that the new input is outside the earlier affine span."""
    assert 0 <= r < d
    mass = Q(2**r, 2**d)
    base = P(d + D, m)
    return base + mass / (1 - mass) * (P(r + D, m) - base)


def brute(d, D, r, m):
    """Count raw label votes, including the task offset. No rank formula."""
    size = 2**(d + D)
    # By symmetry set the old span to the first 2**r input strings.
    tasks = [tuple(((x & q).bit_count() ^ b) & 1 for q in range(size))
             for x in range(size) if x % (1 << d) >= 1 << r
             for b in (0, 1)]
    right = 0
    for train in product(range(size), repeat=m):
        buckets = {}
        for row in tasks:
            key = tuple(row[q] for q in train)
            buckets.setdefault(key, []).append(row)
        for rows in buckets.values():
            for col in zip(*rows):
                ones = sum(col)
                right += max(ones, len(rows) - ones)
    return Q(right, len(tasks) * size**(m+1))


def stopping_law(d, horizon):
    # Independent forward calculation for a learner that stops at full coverage.
    mass = {0: Q(1)}
    for k in range(1, horizon + 1):
        assert mass == ranks(d, k - 1)
        yield k, mass.get(d, 0)
        nxt = Counter()
        for r, weight in mass.items():
            stay = Q(2**r, 2**d)
            nxt[r] += weight * stay
            if r < d:
                nxt[r + 1] += weight * (1 - stay)
        mass = dict(nxt)


def screen(seed_count=1000):
    from random import Random
    rng = Random(9918)
    costs = []
    for _ in range(seed_count):
        rows = [rng.getrandbits(56) for _ in range(9)]
        pivots = {}
        paid = 0
        for _ in range(12):
            x = 256 + rng.getrandbits(8)
            b = rng.randrange(2)
            out = 0
            for j, row in enumerate(rows):
                if (x >> j) & 1:
                    out ^= row
            label = lambda q: b ^ ((q & ((x & 255) | (out << 8))).bit_count() % 2)
            flip = label(0)
            a = 256 + sum((flip ^ label(1 << i)) << i for i in range(8))
            paid += 9
            guess = 0
            while a and (j := a.bit_length() - 1) in pivots:
                v, z = pivots[j]
                a ^= v
                guess ^= z
            if a:
                observed = sum((flip ^ label(1 << (i+8))) << i for i in range(56))
                paid += 56
                pivots[a.bit_length()-1] = (a, observed ^ guess)
                guess = observed
            assert guess == out and flip == b
        assert paid <= 612
        costs.append(paid)
    print('Complete histories reconstructed:', seed_count, 'max labels:', max(costs))


if __name__ == '__main__':
    screen()
    assert __debug__
    count = 0
    for d, D, limit in [(2, 1, 4), (2, 2, 3), (3, 1, 3)]:
        for r in range(d):
            for m in range(limit+1):
                assert brute(d, D, r, m) == outside(m, r, d, D)
                count += 1
    print(f'{count} outside-span enumerations passed')
    prior = ranks(8, 11)
    missed = {r: p * (1 - Q(2**r, 256)) for r, p in prior.items() if r < 8}
    prob = sum(missed.values())
    unseen = Q(255, 256)**12
    assert prob == 2 - 2*P(8, 12)
    print('Repeat, new inside, new outside:', *(f'{float(x):.9%}'
          for x in (1 - unseen, unseen - prob, prob)))
    print(f'Outside among nonrepeats: {float(prob/unseen):.9%}')
    weighted = sum(p*conditional(11, r, 8, 56)[0] for r, p in prior.items())
    assert weighted == result(12, 11)[0]
    assert all(conditional(11, r, 8, 56)[0] < Q(9, 10) for r in range(8))
    for r in (7, 8):
        print('Rank', r, 'probability', float(prior[r]),
              'accuracy', float(conditional(11, r, 8, 56)[0]))
    def score(m):
        return sum(p*outside(m, r) for r, p in missed.items())/prob
    assert half <= score(11) <= half + Q(1, 2**54)
    assert score(65) < Q(9, 10) <= score(66)
    for m in (11, 65, 66):
        print(m, 'accuracy', float(score(m)), 'gain', float(score(m)-half))
    for k, p in stopping_law(8, 17):
        if k in [12, 13, 14, 15, 16, 17]:
            print('By', k, 'full coverage', float(p))
    expected = 1 + sum(Q(256, 256-2**r) for r in range(8))
    print('Expected tasks', float(expected), 'expected labels', float(9*expected+9*56))
