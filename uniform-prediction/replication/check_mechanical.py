"""Finite consistency checks for Sections 8 to 10. Standard library only."""
from functools import lru_cache
from fractions import Fraction as F
from itertools import product, permutations
from math import pi, cos, sin

ID = tuple(range(5))
G = (1, 2, 3, 4, 0)
A = (2, 4, 1, 0, 3)
B = (1, 4, 3, 0, 2)


@lru_cache(None)
def mul(a, b):
    return tuple(a[j] for j in b)


@lru_cache(None)
def inv(a):
    return tuple(a.index(i) for i in ID)


def conjugate(s, g):
    return mul(s, mul(g, inv(s)))


def comm(a, b):
    return mul(mul(a, b), mul(inv(a), inv(b)))


@lru_cache(None)
def cycle(g):
    a = [0]
    for _ in range(4):
        a.append(g[a[-1]])
    assert sorted(a) == list(ID) and g[a[-1]] == 0
    return tuple(a)


@lru_cache(None)
def children(c):
    s = cycle(c)
    a, b = conjugate(s, A), conjugate(s, B)
    assert comm(a, b) == c
    return a, b


@lru_cache(None)
def swaps(g):
    if g == ID:
        return (ID,)*4
    s = cycle(g)
    cells = []
    for j in s[1:]:
        u = list(ID)
        u[0], u[j] = u[j], u[0]
        cells.append(tuple(u))
    out = ID
    for h in cells:
        out = mul(h, out)
    assert out == g
    return cells


def length(d):
    return (8*4**d-5)//3


def address(prefix, leaf, j, c=G, path=0, reverse=False):
    """Return matrix-order factor j, descending one branch only."""
    n = len(prefix)
    if reverse:
        return inv(address(prefix, leaf, length(n)-1-j, c, path))
    if not n:
        return c if leaf(path) else ID
    h = length(n-1)
    a, b = children(c)
    exists = prefix[0] == 'E'
    if exists:
        if j == 0:
            return c
        # (A B A^-1 B^-1)^-1 = B A B^-1 A^-1.
        part, j = divmod(j-1, h+1)
        side = 1 - part % 2
    else:
        if j >= 4*h:
            return ID
        part, j = divmod(j, h)
        side = part % 2
    target = (a, b)[side]
    invert_child = part >= 2
    if exists:
        # Complemented child = target * W^-1. Inverse = W * target^-1.
        if not invert_child and j == 0:
            return target
        if invert_child and j == h:
            return inv(target)
        if not invert_child:
            j -= 1
        invert_child = not invert_child
    return address(prefix[1:], leaf, j, target, 2*path+side, invert_child)


def truth(prefix, table):
    for op in reversed(prefix):
        fn = all if op == 'U' else any
        table = [fn(table[i:i+2]) for i in range(0, len(table), 2)]
    return table[0]


def programs():
    for p in permutations(ID):
        children(conjugate(p, G))
        swaps(conjugate(p, G))
    count = 0
    for d in range(1, 4):
        for prefix in product('EU', repeat=d):
            for table in product((False, True), repeat=2**d):
                expected = G if truth(prefix, table) else ID
                # A runs all swaps. B includes unrelated complete factors on the right.
                out, start_frame, end_frame = ID, A, A
                for i in reversed(range(length(d))):
                    h = address(prefix, table.__getitem__, i)
                    for transposition in swaps(h):
                        out = mul(transposition, out)
                    start_frame = mul(start_frame, inv(h))
                # The preceding loop appended each inverse after A. Move A to the right.
                start_frame = mul(mul(inv(A), start_frame), A)
                assert mul(end_frame, inv(start_frame)) == out == expected
                count += 1
    d = 200
    for j in (0, 1, length(d)//3, length(d)//2, length(d)-1):
        h = address('EU'*(d//2), lambda x: x.bit_count() % 2, j)
        assert h == ID or len(set(cycle(h))) == 5
    print(f"{count} quantified truth tables, 24 conjugate targets, both gate orders passed.")
    print(f"Five addresses at depth {d}, unpadded length uses {length(d).bit_length()} bits.")


def layout():
    # Extremal word addresses. This is a finite check of the uniform estimates.
    worst = F(0)
    last = 0
    for n in range(1, 201):
        b = 2**(n+10)
        w = b**32
        l = 4**(n+2)
        assert length(n) <= l//4 and l*2**16 == b*b
        for m in (2**n, 2**(n+1)-1):
            s = -4*(m+1)*l*w
            assert s+l*w < last and abs(s)+1 <= b**36
            assert s+l*w+b**23 <= -w
            last = s
        # exp(-b) <= 10! / b^10 from the series for exp(b).
        switch = 4*(l+1)*F(b**23+b, w) + F(4*l*3628800,b**10)
        assert switch <= F(10,b**7)
        error = 64*(F(3000,b**7)+F(60000*l,b**8))
        assert error < F(1,100)
        worst = max(worst,error)
    print(f"Lengths 1..200, largest checked variation-of-constants bound {float(worst):.6e}.")


def rotations():
    # Real Fourier formula for exp(t log(g^-1)) on a five-cycle.
    def entries(g,t):
        s=cycle(g)
        return [[(1+2*sum(cos(2*pi*k*(s.index(i)-s.index(j)+t)/5)
                          for k in (1,2)))/5 for j in ID] for i in ID]
    err = 0
    for s in permutations(ID):
        g = conjugate(s,G)
        e = entries(g,1)
        h = entries(g,0.371)
        for i,j in product(ID,repeat=2):
            err = max(err,abs(e[i][j] - (inv(g)[j] == i)),
                      abs(sum(h[i][k]*h[j][k] for k in ID) - (i == j)))
    assert err < 1e-12
    # Ideal mechanical half and full turns.
    assert all(abs(sin(x)) < 1e-12 for x in (pi, 2*pi))
    print(f"Fourier rotation endpoint and orthogonality error {err:.3e}.")


if __name__ == '__main__':
    assert __debug__
    programs()
    layout()
    rotations()
