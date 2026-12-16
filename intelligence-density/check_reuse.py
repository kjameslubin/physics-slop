"""Exact checks for REUSE.md. Run with python3 -B check_reuse.py."""
from collections import Counter
from fractions import Fraction
from itertools import combinations
from math import comb


def sources(g, shared):
    # Each input group has g members. The two shared groups serve equal loads.
    if shared:
        return [1 - i % 2 for i in range(g)]
    return [(i + 1) % g for i in range(g)]


def masks(g, shared):
    blocks = [((1 << g) - 1) << (i * g) for i in range(g)]
    routing = sources(g, shared)
    return [(1 << i) ^ blocks[routing[i // g]] for i in range(g * g)]


def transform(x, rows):
    return sum(((x & mask).bit_count() % 2) << i for i, mask in enumerate(rows))


def check_maps(g):
    for shared in (True, False):
        rows = masks(g, shared)
        h = 2 if shared else g
        assert len(set(rows)) == g * g
        assert all(row.bit_count() == g + 1 for row in rows)
        route = sources(g, shared)
        assert len(set(route)) == h
        assert set(Counter(route).values()) == {g // h}
        # Exact check on the basis of the linear map.
        for i in range(g * g):
            assert transform(transform(1 << i, rows), rows) == 1 << i
        # Check every input for the small instance.
        if g == 4:
            seen = {transform(x, rows) for x in range(1 << (g * g))}
            assert len(seen) == 1 << (g * g)
            # Exhaust all choices of one query per source and nonempty subsets.
            from itertools import product
            options = [[rows[i] for i in range(g*g) if route[i//g] == s]
                       for s in sorted(set(route))]
            for selected in product(*options):
                sums = [0]
                for mask in selected:
                    sums += [v ^ mask for v in sums]
                assert min(v.bit_count() for v in sums[1:]) > h
    print(f'g={g}: both transforms are involutions, each row uses {g+1} fields')


def upper_accuracy(h, b):
    # Union bound on the event that any putative b-bit summary makes <= j errors.
    volume = 0
    total = 1 << h
    errors = 0
    for j in range(h):
        volume += comb(h, j)
        errors += max(0, total - (volume << b))
    return 1 - Fraction(errors, h * total)


def remainder(word):
    # Polynomial division over GF(2) by x^12 + x^10 + x^7 + x + 1.
    while word.bit_length() > 12:
        word ^= 0x1483 << (word.bit_length() - 13)
    return word


def representatives():
    # First representative found for a remainder has minimum Hamming weight.
    reps = {}
    for weight in range(5):
        for positions in combinations(range(32), weight):
            e = sum(1 << i for i in positions)
            reps.setdefault(remainder(e), e)
    assert len(reps) == 4096
    return reps


def encode(parities, reps):
    codeword = parities ^ reps[remainder(parities)]
    return codeword >> 12


def decode(message):
    high = message << 12
    return high ^ remainder(high)


def check_code():
    reps = representatives()
    hist = Counter(e.bit_count() for e in reps.values())
    assert hist == {0: 1, 1: 32, 2: 496, 3: 2861, 4: 706}
    # For each syndrome, verify the reconstruction with different high bits.
    # Translating by any codeword preserves the error mask by linearity.
    for high in (0, 0xABCDE, 0xFFFFF):
        for syndrome, error in reps.items():
            x = decode(high) ^ syndrome
            msg = encode(x, reps)
            assert 0 <= msg < 1 << 20 and x ^ decode(msg) == error
    accuracy = 1 - Fraction(sum(w * k for w, k in hist.items()), 32 * len(reps))
    print('Error histogram for the 20-bit construction:', dict(sorted(hist.items())))
    print(f'Expected accuracy: {accuracy} = {float(accuracy):.9%}')
    return accuracy


if __name__ == '__main__':
    for size in (4, 32):
        check_maps(size)
    for h, b in ((2, 1), (32, 2), (32, 19), (32, 20)):
        cap = upper_accuracy(h, b)
        print(f'{h} sources, {b} summary bits: accuracy <= {cap} ({float(cap):.9%})')
    assert upper_accuracy(2, 1) == Fraction(3, 4)
    assert upper_accuracy(32, 19) < Fraction(9, 10) <= check_code() <= upper_accuracy(32, 20)
    print('90% requires exactly 2 vs 20 bits. Perfect answers require 2 vs 32.')
