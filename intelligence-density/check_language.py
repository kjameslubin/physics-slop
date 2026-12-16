"""Exact counts and constructive tests for LANGUAGE.md. Standard library only."""
from collections import Counter
from fractions import Fraction as F
from itertools import product, permutations
from math import comb, factorial, log2, prod
from random import Random

from check_inheritance import optimum


def partitions(d,k=1):
    if d == 0:
        yield ()
    for i in range(k,d+1):
        for rest in partitions(d-i,i):
            yield (i,)+rest


def automorphisms(shape):
    order = 1 << sum(min(i,j) for i in shape for j in shape)
    for count in Counter(shape).values():
        for j in range(1,count+1):
            order *= 1-F(1,1 << j)
    assert order.denominator == 1
    return order.numerator


def counts(d):
    n = 1 << d
    raw = factorial(n)**3
    for shape in partitions(d):
        orbit = n*n*automorphisms(shape)
        assert raw % orbit == 0
        yield shape,raw//orbit


def table(shape,rng):
    """Test fixture only. The reconstruction routines never receive shape."""
    n = 1 << sum(shape)
    left,right,out = (rng.sample(range(n),n) for _ in range(3))
    masks = []
    pos = 0
    for width in shape:
        masks.append(((1 << width)-1) << pos)
        pos += width
    return [[out[sum(((a & m)+(b & m)) & m for m in masks)]
             for b in right] for a in left]


def active(n,ask):
    # Learn two axes, inferring the final entry in each by exclusion.
    def complete(axis):
        return axis + [next(iter(set(range(n))-set(axis)))]
    left = complete([ask(i,0) for i in range(n-1)])
    right = complete([left[0]]+[ask(0,i) for i in range(1,n-1)])
    li = {v:i for i,v in enumerate(left)}
    ri = {v:i for i,v in enumerate(right)}
    def add(x,y):
        return ask(li[x],ri[y])
    zero = left[0]
    known = [zero]
    sums = {(zero,zero):zero}
    while len(known) < n:
        # Pick a symbol outside the learned subgroup. Learn new cosets
        # by adding it once to each previous coset until the first return.
        x = next(i for i in range(n) if i not in known)
        layers = [{h:h for h in known}]
        while True:
            pivot = x if len(layers)==1 else add(x,layers[-1][zero])
            if pivot in known:
                break
            layer = {zero:pivot}
            for h in known[1:]:
                layer[h] = add(x,layers[-1][h])
            layers.append(layer)
        length = len(layers)
        for i,j in product(range(length),repeat=2):
            for h,k in product(known,repeat=2):
                l = sums[h,k]
                if i+j >= length:
                    l = sums[l,pivot]
                sums[layers[i][h],layers[j][k]] = layers[(i+j)%length][l]
        known = [layer[h] for layer in layers for h in known]
    return [[sums[a,b] for b in right] for a in left]


def check_counts():
    assert optimum(9,11) < F(9,10) <= optimum(8,11)
    assert 50*255**7 < 49*256**7
    catalog = dict(counts(8))
    assert len(catalog) == 22
    total = sum(catalog.values())
    bits = (total-1).bit_length()
    assert bits == 5030 and (bits+7)//8 == 629
    assert (F(99,100)*total > 2**(bits-1))
    print('22 operation types. log2(table count)',log2(total),'bits',bits)
    k = 128**2
    radius = max(i for i in range(k+1) if 50*(k-i)**7 >= 49*k**7)
    volume = sum(comb(k,i) for i in range(radius+1))
    lower = k-(volume.bit_length()-1)
    assert (radius,lower)==(47,15924)
    print('Unrestricted block choices: radius',radius,'lower',lower)


def small_exact():
    # Count distinct labeled tables from all triples of symbol bijections.
    perms = list(permutations(range(4)))
    seen = set()
    for shape,expected in counts(2):
        base = table(shape,Random(44))
        tables = {tuple(out[base[a][b]] for a in left for b in right)
                  for left,right,out in product(perms,repeat=3)}
        assert len(tables) == expected and not (tables & seen)
        seen.update(tables)
    assert len(seen)==576
    assert min(sum(x != y for x,y in zip(a,b))
               for i,a in enumerate(sorted(seen)) for b in sorted(seen)[:i]) >= 4
    print('All 576 labeled tables of order four enumerated')


def check_active():
    rng = Random(23871)
    count = 0
    for shape in partitions(8):
        truth = table(shape,rng)
        used = []
        def query(i,j):
            used.append((i,j))
            return truth[i][j]
        guess = active(256,query)
        assert guess == truth and len(used) == 3*256-4
        count += 1
    print(count,'shuffled tables of order 256 recovered from 764 calls each,',
          count*256*256,'predictions checked')


def check_model_test():
    # Fixed but arbitrary relabelings. Work in the original coordinates to
    # check the formula for every pair after translating via the two axes.
    rng = Random(817)
    n = 256
    switches = [[rng.randrange(2) for j in range(128)] for i in range(128)]
    l,r,o = (rng.sample(range(n),n) for _ in range(3))
    def call(a,b):
        x,y = l[a],r[b]
        return o[x ^ y ^ switches[x//2][y//2]]
    left = {call(a,0):a for a in range(n)}
    right = {call(0,b):b for b in range(n)}
    assert len(left)==len(right)==n
    inv = {v:i for i,v in enumerate(o)}
    def normalized(x,y):
        return call(left[x],right[y])
    def s(i,j):
        return switches[i^(l[0]//2)][j^(r[0]//2)]
    for x,y in product(range(n),repeat=2):
        i = (inv[x]^l[0]^r[0])//2
        j = (inv[y]^l[0]^r[0])//2
        diff = s(i,j)^s(j,i)^s(i,0)^s(j,0)^s(0,i)^s(0,j)
        assert (normalized(x,y) != normalized(y,x)) == bool(diff)
    bound = ((1+F(3,128)+F(12,128**2))/2)**7
    assert bound < F(924,100000)
    print('All normalized commutation tests checked. Miss bound',float(bound))


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    check_counts()
    small_exact()
    check_active()
    check_model_test()
