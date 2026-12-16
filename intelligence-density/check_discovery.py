"""Arithmetic, finite checks and simulation for DISCOVERY.md, standard library only."""
from collections import defaultdict
from fractions import Fraction
from itertools import combinations
from math import comb
from random import Random


def bounds(m):
    n = comb(512, 32)
    u = Fraction(1, 2**m)
    delta = Fraction(3 * comb(32, 11), 16**11)
    a = (n-1)*u
    b = comb(n-1, 2)*u**2
    c_upper = comb(n-1, 3)*u**3 + n*n*delta*u**2/6
    ceiling = 1 - (a-b)/4
    floor = 1 - u/2 - (a-b+2*c_upper)/4
    return ceiling, floor


def check_triples():
    # Count dependent triples directly, then by ordered pairs, on a smaller example.
    subsets = [sum(1 << i for i in x) for x in combinations(range(9), 3)]
    truth = subsets[0]
    false = subsets[1:]
    triples = sum((truth ^ b ^ c ^ d) == 0 for b, c, d in combinations(false, 3))
    pairs = 0
    for b in false:
        for c in false:
            d = truth ^ b ^ c
            if b != c and d.bit_count() == 3:
                assert d in false and d != b and d != c
                assert max((truth & b).bit_count(), (truth & c).bit_count(),
                           (b & c).bit_count()) >= 1
                pairs += 1
    assert pairs == 6 * triples > 0
    print(f'Small case: {triples} dependent triples and {pairs} ordered pairs')


def cycle_trial(rng):
    # Pack 8 random training inputs for each individual field into an integer.
    columns = [rng.getrandbits(8) for _ in range(1024)]
    permutation = list(range(1024))
    rng.shuffle(permutation)
    groups = [permutation[i:i+32] for i in range(0, 1024, 32)]

    def parity(group):
        ans = 0
        for i in group:
            ans ^= columns[i]
        return ans

    outputs = [0]*1024
    for g, group in enumerate(groups):
        check = parity(groups[(g+1) % 32])
        for i in group:
            outputs[i] = columns[i] ^ check

    # The learner sees only input and output columns.
    records = defaultdict(list)
    for i, (x, y) in enumerate(zip(columns, outputs)):
        records[x ^ y].append(i)
    sources = defaultdict(list)
    for fields in records.values():
        if len(fields) == 32:
            sources[parity(fields)].append(set(fields))

    # Score all questions, integrating over the tie break and the fresh input.
    correct = 0
    for g, group in enumerate(groups):
        i = group[0]
        matches = sources[columns[i] ^ outputs[i]]
        if set(groups[(g+1) % 32]) in matches:
            correct += 1 / len(matches)
    return .5 + .5*correct/32


if __name__ == '__main__':
    check_triples()
    target = Fraction(9, 10)
    cap, floor = bounds(169)[0], bounds(170)[1]
    assert cap < target <= floor
    print(f'Two checks: upper at 169 = {float(cap):.9%}, lower at 170 = {float(floor):.9%}')
    guarantee = 1 - Fraction(3*31, 4*256)
    assert guarantee > target
    rng = Random(4827)
    trials = 2000
    mean = sum(cycle_trial(rng) for _ in range(trials)) / trials
    print(f'Cycle, 8 projects: lower = {float(guarantee):.9%}, sample mean = {mean:.6%}')
