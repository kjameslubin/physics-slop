"""Exact finite checks for ERROR.md. Run python3 -B check_error.py."""
from fractions import Fraction as F
from itertools import product
from check_growth import first_digit, partitions


def layout(b, z, delta):
    base = F(5, 4) + (delta + F(1, 2)) / b - F(2, b*b)
    return z*z/(4*b), (1-z)*base+z*(1-F(1, b)), (1-z)/b


def direct_count(b, z, delta):
    # Integrate the joint distribution of x and theta. Each diagonal
    # w-by-w triangle contributes w^2/2. Count all b^2 cell pairs.
    w = z/(2*b)
    area = (F(1, b)-2*w)/b
    reads = calls = error = F(0)
    for i, j in product(range(b), repeat=2):
        side, count = first_digit(b, j, i)
        assert side == (i > j)-(i < j)
        reads += area*count
        calls += area*(side == 0)
        for t in (j, j+1):
            guess = i < t
            reads += w/b*(0 < t < b)
            if i == j:
                assert guess == (t == j+1)
                error += w*w/2
            else:
                assert guess == (i < j)
    return error, reads+calls*delta, calls


def check_layouts():
    count = 0
    for b, z, delta in product(range(2, 19, 2), [F(0), F(1, 50), F(2, 3), F(1)],
                                [F(21, 10), F(4), F(9)]):
        assert direct_count(b, z, delta) == layout(b, z, delta)
        count += 1
    print(count, 'layouts checked by exact integration over every cell pair')
    b = 512
    err, cost, calls = layout(b, F(2*b, 25000), F(4))
    assert err == F(8192, 10**10) and cost < F(5, 4)
    print(f'{b} cells: error {float(err):.10f}, cost {float(cost):.10f}, calls {float(calls):.10f}')
    for b in [2**j for j in range(6, 15)]:
        err, cost, _ = layout(b, F(18, b), F(4))
        assert err*b**3 == 81 and cost <= F(5, 4)
        err, cost, _ = layout(b, F(1), F(4))
        assert err*b == F(1, 4) and cost < 1
    print('Two sequences verified: errors 81/b^3 at cost <= 1.25, 1/(4b) at cost < 1')


def check_lists(n=7):
    # For a prediction fixed on each theta cell, its error as a function
    # of x is linear within each cell. The midpoint integral is exact.
    # Use integer units of 1/(2n) for x and probabilities.
    xs = list(range(1, 2*n, 2))
    def dist(mask, x):
        full = (1 << (x//2))-1
        # Half the split cell disagrees, regardless of its predicted label.
        return 1 + 2*((mask ^ full) & ~(1 << (x//2))).bit_count()
    def all_subsets(costs, k):
        # Each sorted prefix minimizes the sum over subsets of that size.
        total = 0
        for h, value in enumerate(sorted(costs), 1):
            total += value
            assert 2*k*total >= h*h
    all_subsets([min(x, 2*n-x) for x in xs], 1)
    count = 0
    for part in partitions(n):
        # Exact optimal full-state prediction, given an arbitrary partition.
        losses = []
        for x in xs:
            minority = 0
            for mask in part:
                below = 2*(mask & ((1 << (x//2))-1)).bit_count() + ((mask >> (x//2)) & 1)
                minority += min(below, 2*mask.bit_count()-below)
            losses.append(minority)
        all_subsets(losses, len(part)+1)
        count += 1
    print(count, 'partitions checked for the full-state prediction bound')
    ones = (1 << n)-1
    for mask in range(1 << n):
        maps = [0, ones, mask, ones ^ mask]
        all_subsets([min(dist(v, x) for v in maps) for x in xs], len(maps))
        mass = 2*mask.bit_count()
        big = max(mass, 2*n-mass)
        for x in xs:
            u = max(x, 2*n-x)
            gap = min(abs(u-n), abs(u-big))
            for early in (0, mask, ones ^ mask):
                p = 2*early.bit_count()
                low = 2*(early & ((1 << (x//2))-1)).bit_count() + ((early >> (x//2)) & 1)
                for err in (low, p-low):
                    assert u-p >= gap-2*err
    print(1 << n, 'first bits checked with either branch and either early answer')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    check_layouts()
    check_lists()
