"""Exact finite checks for BREADTH.md. Run python3 -B check_breadth.py."""
from collections import Counter, defaultdict
from fractions import Fraction as F
from itertools import combinations, product
from math import comb, log2, prod
from check_inheritance import optimum, ranks
from check_meta import memory_bound

CONF = F(99, 100)


def small_universe():
    # Two lines over F_7. Each panel contains two values. Five tests.
    rows = []
    for a, b, c, d in product(range(7), repeat=4):
        p = [(a*i+b) % 7 for i in range(7)]
        q = [(c*i+d) % 7 for i in range(7)]
        rows.append(tuple(p[:2]+[(p[i]+q[i]) % 7 for i in range(2)]
                          + p[2:5]+q[5:]))
    for i, j in combinations(range(9), 2):
        table = Counter((row[i], row[j]) for row in rows)
        assert len(table) == 49 and set(table.values()) == {49}
    assert len({row[4:] for row in rows}) == 7**4
    for columns, known in [((0,1),3), ((2,3),0)]:
        groups = defaultdict(list)
        for row in rows:
            groups[tuple(row[i] for i in columns)].append(row[4:])
        assert len(groups) == 49
        for tests in groups.values():
            assert len(tests) == len(set(tests)) == 49
            for j in range(5):
                counts = Counter(test[j] for test in tests)
                assert sorted(counts.values()) == ([49] if j < known else [7]*7)
    print('All 2,401 small worlds: same residual entropy, 3 vs 0 determined tests')


def multiply(a, b):
    # Polynomial arithmetic modulo x^8+x^4+x^3+x^2+1.
    value = 0
    while b:
        if b & 1:
            value ^= a
        b >>= 1
        a <<= 1
        if a >= 256:
            a ^= 0x11d
    return value


MUL = [bytes(multiply(i, j) for j in range(256)) for i in range(256)]
INV = [0]+[row.index(1) for row in MUL[1:]]


def rank(rows):
    pivots = {}
    for vals in rows:
        row = list(vals)
        for i in range(len(row)):
            z = row[i]
            if not z:
                continue
            if i not in pivots:
                pivots[i] = [MUL[INV[z]][x] for x in row]
                break
            row = [x ^ MUL[z][y] for x,y in zip(row,pivots[i])]
    return len(pivots)


def powers(x):
    row = [1]
    for _ in range(15):
        row.append(MUL[x][row[-1]])
    return row


def check_full_panel():
    assert all(len(set(row)) == 256 for row in MUL[1:])
    zero = [0]*16
    p = [powers(i) + zero for i in range(256)]
    q = [zero + powers(i) for i in range(256)]
    direct = p[:16]
    mixed = [powers(i)*2 for i in range(16)]
    tests = p[16:240] + q[240:]
    assert rank(tests) == 32
    for panel, determined in [(direct,224), (mixed,0)]:
        assert rank(panel) == 16 and rank(tests+panel) == 32
        for j, target in enumerate(tests):
            assert rank(panel+[target]) == 16+(j >= determined)
        assert all(rank(panel[:15]+[row]) == 16 for row in tests)
    # Lagrange interpolation at every site on all 16 basis polynomials.
    # This checks every coefficient vector by linearity.
    for x in range(16,256):
        result = [0]*16
        for j in range(16):
            w = 1
            for k in range(16):
                if k != j:
                    w = MUL[w][MUL[x ^ k][INV[j ^ k]]]
            result = [a ^ MUL[w][b] for a,b in zip(result,direct[j][:16])]
        assert result == powers(x)
    print('256-element field: ranks, both panels, all 240 targets and interpolation verified')


def one_family_inverse(m):
    # Reciprocal upper bound on the fraction reached with a fixed message.
    removed = [F(0)] + [F(1 << j, 256) for j in range(8)]
    rho = prod(1-u for u in removed)
    v = prod((F(4,5)-u)/(1-u) for u in removed)
    inv = rho*v*v*F(2)**(9*(65-m))
    assert ceil_bits(inv) == memory_bound(8,56,m)[0]
    return inv


def ceil_bits(value):
    g = max(0, value.numerator.bit_length()-value.denominator.bit_length())
    if 2**g < value:
        g += 1
    assert F(2)**g >= value and (g == 0 or 2**(g-1) < value)
    return g


def reach_bits(h, m=11):
    inv = one_family_inverse(m)
    if inv <= 1:
        return 0
    t = min(16, h)
    return ceil_bits((CONF-16/inv)*inv**t*comb(h,t)/comb(224,t))


def check_budgets():
    assert optimum(8,10) < F(9,10) <= optimum(8,11)
    assert F(1,2) < optimum(64,11) <= F(1,2)+F(1,2**55)
    assert optimum(64,66) < F(9,10) <= optimum(64,67)
    success = ranks(8,19)[8]**16
    assert success > CONF
    print(f'All 16 maps recovered with 20 random tasks each: {float(success):.9%}')
    inv = one_family_inverse(11)
    assert F(240,1)/inv < F(1,2**469)
    print(f'Fixed-message coverage exponent {log2(inv):.9f}')
    print('families  necessary bits  sufficient bits')
    for h, expected in [(1,470),(4,1882),(8,3771),(16,7555),(32,7584),
                        (64,7604),(128,7621),(224,7635)]:
        assert reach_bits(h) == expected
        print(f'{h:8} {expected:15} {504*min(h,16):16}')
    assert ceil_bits(CONF*inv**224/comb(240,224)) == 106799
    assert F(comb(240,18)*2**8064,1)/inv**18 < F(1,2**430)
    print('labels  necessary bits for 224  sufficient bits')
    for m in range(11,68,8):
        assert optimum(m-3,m) >= F(9,10)
        hi = 144*(67-m)
        lo = reach_bits(224,m)
        assert lo == max(0, hi-429)
        print(f'{m:6} {lo:23} {hi:16}')


def check_thresholds():
    # Nine comparisons with known standards, followed by a new hidden item.
    correct = 0
    for cut, reverse in product(range(256),range(2)):
        def label(x):
            return (x < cut) ^ reverse
        polarity = label(255)
        lo, hi = 0, 255
        for _ in range(8):
            mid = (lo+hi)//2
            if label(mid) ^ polarity:
                lo = mid+1
            else:
                hi = mid
        assert lo == hi == cut and polarity == reverse
        ones = sum(map(label,range(256)))
        correct += max(ones,256-ones)
    assert F(correct, 512*256) == F(3,4)
    print('All 512 cutoff and polarity pairs: 100% known vs 75% unknown')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    small_universe()
    check_full_panel()
    check_budgets()
    check_thresholds()
