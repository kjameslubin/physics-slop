"""Finite checks for RULE_READS.md. Run python3 -B check_rule_reads.py."""
from itertools import combinations, product
from math import comb, sqrt


def minimum_set(dimension, targets, limit):
    # Translate the candidate to contain 0. Enumerate every such set in size order.
    targets = set(targets)
    for size in range(1, limit + 1):
        if comb(size, 2) < len(targets - {0}):
            continue
        for rest in combinations(range(1, 1 << dimension), size - 1):
            candidate = (0,) + rest
            sums = {u ^ v for u, v in combinations(candidate, 2)}
            if targets <= sums | {0}:
                return candidate
    raise AssertionError("No candidate at this size")


def check_linear():
    # Characterize the exact optimum with linear memory on very small inputs.
    # Item 0 is the reference, and the top bit is the convention.
    sizes = []
    for n in range(3, 6):
        rel = [0] + [1 << i for i in range(n - 1)]
        targets = {a ^ b ^ (1 << (n - 1)) for a,b in combinations(rel, 2)}
        basis = minimum_set(n, targets, 2*n - 2)
        assert len(basis)-1 <= 2*n-3
        sizes.append(len(basis)-1)
    assert sizes == [3,4,6]
    return sizes


def check_layouts():
    for n in range(3, 8):
        for r in (1, 2, 3):
            tables = set()
            for x, s in product(range(1 << n), range(1 << r)):
                relative = [(x >> i & 1) ^ (x & 1) for i in range(n)]
                rules = [(s >> j) & 1 for j in range(r)]
                raw = relative[1:-1]
                adjusted = [[b ^ value for b in relative[1:]] for value in rules]
                assert len(raw)+sum(map(len,adjusted)) == (n-2)+r*(n-1)
                if n >= 4:
                    raw_tail = relative[4:]
                    triple = relative[1] ^ relative[2] ^ relative[3]
                    assert 1+len(raw_tail)+sum(map(len,adjusted)) == (n-3)+r*(n-1)
                table = []
                for j in range(r):
                    for a,b in combinations(range(n), 2):
                        y = ((x >> a) ^ (x >> b) ^ (s >> j)) & 1
                        two = (raw[a-1] if a else 0) ^ adjusted[j][b-1]
                        three = relative[a] ^ relative[b] ^ rules[j]
                        assert two == three == y
                        if n >= 4:
                            if a == 0:
                                short = adjusted[j][b-1]
                            elif b < 4:
                                third = 6 - a - b
                                short = triple ^ adjusted[j][third-1]
                            else:
                                short = raw_tail[b-4] ^ adjusted[j][a-1]
                            assert short == y
                        table.append(y)
                tables.add(tuple(table))
            assert len(tables) == 1 << (n-1+r)
    for masks, size in [([1,2,4,8], 5), (list(range(1,16)), 6), ([0], 1)]:
        basis = minimum_set(4, masks, size)
        assert len(basis) == size
        for d in masks:
            u,v = next((a,b) for a in basis for b in basis if a^b == d)
            for i,j,s in product(range(2),range(2),range(16)):
                p = i ^ ((u&s).bit_count() & 1)
                q = j ^ ((v&s).bit_count() & 1)
                assert p^q == i^j^((d&s).bit_count() & 1)


def check_fixed_error():
    # Classes are empty, raw only, adjusted only, and double. Count unordered
    # pairs exactly. Independently check all four-type count distributions.
    for n in range(2, 28):
        best = [0]*(2*n+1)
        for empty in range(n+1):
            for raw in range(n-empty+1):
                for adj in range(n-empty-raw+1):
                    both = n-empty-raw-adj
                    cost = raw+adj+2*both
                    covered = raw*adj+both*(raw+adj)+comb(both,2)
                    best[cost] = max(best[cost],covered)
        for cost,count in enumerate(best):
            single = min(cost, 2*n-cost)
            u = single//2
            v = single-u
            assert count == comb(min(cost,n),2)-comb(u,2)-comb(v,2)
    b = 2-sqrt(.4)
    assert abs(.5+.5*(1-(2-b)**2/2)-.90) < 1e-14
    print(f"Parity storage at 90%: {b:.9f} bits per item asymptotically")


def check_adaptive():
    # Truth tables as bit strings. Exhaust all first bits and both branch
    # answers on a domain of eight points. Sign +1 is encoded by 0.
    full = 255
    y = sum((i.bit_count() & 1) << i for i in range(8))
    cases = 0
    for first in range(256):
        f = first if first.bit_count() <= 4 else full ^ first
        for g in range(256):
            # 2 * product mistakes <= 4 * tree mistakes + |signed agreement|
            left = 2*(y ^ f ^ g).bit_count()
            correlation = abs(8-2*(y ^ g).bit_count())
            yes = (full ^ f) & g
            for alternate in range(256):
                tree = yes | (alternate & f)
                assert left <= 4*(tree ^ y).bit_count()+correlation
                cases += 1
    return cases


def check_cycles():
    # Exhaust the three edge labels of a triangle as characters on three bits.
    # If a vector XOR is nonzero, at least half of the eight points have an error.
    good = bad = 0
    for a,b,c in product(range(8), repeat=3):
        if a ^ b ^ c == 0:
            p,q,r = 0,a,a^b
            assert (p^q,q^r,r^p) == (a,b,c)
            good += 1
        else:
            for sign in range(2):
                weight = sum(((a&x).bit_count() ^ (b&x).bit_count()
                              ^ (c&x).bit_count() ^ sign) & 1 for x in range(8))
                assert weight == 4
            bad += 1
    return good,bad


def check_centers():
    # Exhaust neighborhoods in all 5-bit first parts, with two rule bits.
    n,k = 5,4
    words = range(1 << n)
    near = {x:{y for y in words if (x^y).bit_count()==1} for x in words}
    dist2 = {x:{y for y in words if (x^y).bit_count()==2} for x in words}
    for u,v in combinations(words,2):
        centers = near[u] & near[v]
        assert len(centers) <= 2
        if v in dist2[u]:
            assert len(centers)==2
            for w in centers:
                assert {u^w,v^w} == {1<<i for i in range(n) if (u^v)>>i&1}
        common = dist2[u] & dist2[v]
        if (u^v).bit_count() == 2:
            assert common <= set.union(*(near[c] for c in centers))
        elif (u^v).bit_count() == 4:
            assert len(common)*k == 6*k
        else:
            assert not common


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Enable Python assertions")
    check_layouts()
    print("Exact layouts for n=3..7, r=1..3. Difference set sizes 5, 6, 1.")
    print("Small linear optima n=3..5, one rule:", check_linear())
    check_fixed_error()
    print("Adaptive sign table triples:", check_adaptive())
    print("Cycle labelings, consistent and inconsistent:", check_cycles())
    check_centers()
    print("Center intersection and common-neighbor checks passed.")
