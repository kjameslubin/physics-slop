"""Exact rank calculations and a small independent enumeration for INHERITANCE.md."""
from collections import Counter, defaultdict
from fractions import Fraction as F
from itertools import product


def ranks(d, rows):
    counts = Counter({0: 1})
    for _ in range(rows):
        after = Counter()
        for r, count in counts.items():
            after[r] += count * (1 << r)
            if r < d:
                after[r+1] += count * ((1 << d)-(1 << r))
        counts = after
    total = 1 << (d * rows)
    assert sum(counts.values()) == total
    return {r: F(count, total) for r, count in counts.items()}


def optimum(d, m):
    if not m:
        return F(1, 2)
    return (1 + sum(p * F(1 << r, 1 << d)
                    for r, p in ranks(d, m-1).items()))/2


def small_worlds():
    # One free coordinate, one generated coordinate, and an independent offset.
    for a, c, w, b in product(range(2), repeat=4):
        rule = w | (((a & w) ^ c) << 1)
        yield (a, c), tuple(((rule & q).bit_count() % 2) ^ b for q in range(4))


def exhaustive(m, inherit):
    # Count Bayes-optimal answers directly, including repeated queries.
    worlds = list(small_worlds())
    hits = 0
    for train in product(range(4), repeat=m):
        votes = defaultdict(lambda: [0, 0])
        for family, answers in worlds:
            obs = tuple(answers[q] for q in train)
            for q, answer in enumerate(answers):
                votes[family if inherit else None, obs, q][answer] += 1
        hits += sum(max(pair) for pair in votes.values())
    return F(hits, len(worlds) * 4**(m+1))


if __name__ == '__main__':
    for m in range(6):
        for inherit in (False, True):
            assert exhaustive(m, inherit) == optimum(1 if inherit else 2, m)
    print('Exhaustive 2-input check passed at 0 through 5 labels.')
    for d, threshold in [(64, 67), (8, 11)]:
        assert optimum(d, threshold - 1) < F(9, 10) <= optimum(d, threshold)
        for m in (0, 1, 11, threshold - 1, threshold):
            print(f'{d:2d} effective dimensions, {m:2d} labels: {float(optimum(d,m)):.10%}')
    full = ranks(8, 15)[8]
    lower = full*optimum(8, 11) + (1-full)/2
    assert lower > F(9, 10)
    print(f'16 prior tasks, full rank: {float(full):.8%}, accuracy: {float(lower):.8%}')
    assert 56*9+9*9 == 65*9
