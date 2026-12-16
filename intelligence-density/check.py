"""Run with python3 check.py. No model, data files, network or extra packages."""
from itertools import combinations, product
from math import comb, exp, log2, prod, sqrt
from random import Random


def entropy(d):
    return 0.0 if d == 0 or d == 1 else -d*log2(d) - (1-d)*log2(1-d)


def giant(c):
    if c <= 1:
        return 0.
    lo, hi = 0., 1.
    for _ in range(90):
        g = (lo+hi)/2
        if 1-exp(-c*g) > g:
            lo = g
        else:
            hi = g
    return (lo+hi)/2


def bits(p, g=1., k=2):
    """Asymptotic bits per item at unrestricted read cost."""
    assert k >= 2 and k % 2 == 0 and 0.5 <= p <= 1 and 0 <= g <= 1
    q = (2*p-1)**(1/k)
    if not q:
        return 0.
    if q > g + 1e-14:
        return float("inf")
    return g*(1-entropy(max(0., (1-q/g)/2)))


def random_ceiling(n, m, rng):
    """Draw m distinct uniform pairs. Integrate over all unseen test pairs."""
    parent = list(range(n))
    size = [1]*n

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    edges = set()
    within = 0
    while len(edges) < m:
        i = rng.randrange(n)
        j = rng.randrange(n)
        edge = (min(i,j), max(i,j))
        if i == j or edge in edges:
            continue
        edges.add(edge)
        a, b = root(i), root(j)
        if a != b:
            if size[a] < size[b]:
                a, b = b, a
            within += size[a]*size[b]
            parent[b] = a
            size[a] += size[b]
    return .5 + .5*(within-m)/(comb(n,2)-m)


def check_tables(n, k):
    # Exhaust all tables, including those inconsistent with any set of signs.
    queries = list(combinations(range(n), k))
    targets = [tuple(prod(x[j] for j in q) for q in queries)
               for x in product((-1,1), repeat=n)]
    m = len(queries)
    assert all(sum(row[i]*row[j] for row in targets) == 0
               for i,j in combinations(range(m), 2))
    for power in (2,4,6):
        bound = sum(sum(row)**power for row in targets)
        for a in product((-1,1), repeat=m):
            score = sum(sum(u*v for u,v in zip(a,row))**power for row in targets)
            assert score <= bound
    return 2**m


def check_local_codes():
    # Two pairs of vertices give four cross-pairs. Invert one prediction.
    for a,b,c,d in product((-1,1), repeat=4):
        truth = (a*c,a*d,b*c,b*d)
        targets = (a*c,a*d,b*c,-b*d)
        stored = 1 if sum(targets)>0 else -1
        recovered = (stored,stored,stored,-stored)
        assert sum(t==r for t,r in zip(truth,recovered)) == 3
    # Optimize every group of up to four pair targets on the first five vertices.
    queries = list(combinations(range(5),2))
    targets = [tuple(x[i]*x[j] for i,j in queries) for x in product((-1,1), repeat=5)]
    for h, best in enumerate([1,1,1.5,2],1):
        optimum = max(sum(abs(sum(sign*row[i] for sign,i in zip(signs,group)))
                          for row in targets) for group in combinations(range(10),h)
                      for signs in product((-1,1),repeat=h))
        assert optimum == len(targets)*best
    # A triple summarized by its majority has average coordinate correlation 1/2.
    assert sum(abs(sum(x)) for x in product((-1,1),repeat=3)) == 12
    print('Four-cycle, small groups, and majority checks passed')

    # Sixteen edges between two sets of four, with fixed Hadamard signs.
    scores = []
    for x in product((-1,1), repeat=8):
        scores.append(abs(sum(x[i]*x[j+4]*(-1)**((i & j).bit_count())
                              for i in range(4) for j in range(4))))
    assert 2*sum(scores) == 7*len(scores)
    print('Hadamard block mean absolute score 7/2 verified')


def check_hamming(a):
    b = (1 << a)-1
    keep = [i for i in range(1,b+1) if i & (i-1)]
    masks = []
    for j in range(1,b+1):
        sources = [j] if j in keep else [i for i in keep if i & j]
        assert all(i in keep for i in sources)
        masks.append(sum(1 << (i-1) for i in sources))
    counts = [0]*b
    for word in range(1 << b):
        syndrome = 0
        for j in range(b):
            if word >> j & 1:
                syndrome ^= j+1
        encoded = word ^ (1 << (syndrome-1) if syndrome else 0)
        recovered = sum(((encoded & mask).bit_count() % 2) << j
                        for j,mask in enumerate(masks))
        assert recovered == encoded
        if word != recovered:
            counts[(word ^ recovered).bit_length()-1] += 1
    assert counts == [1 << (b-a)]*b
    reads = [mask.bit_count() for mask in masks]
    assert all(r % 2 for r in reads)
    assert max(reads) == (1 << (a-1))-1
    f = (1 << (a-1))*(1-sqrt(.8))
    mean = 2*(1-f+f*sum(reads)/b)
    assert abs((1-2*f*counts[0]/(1 << b))**2-.8) < 1e-12
    print(f'Hamming-{b}: rate {1-f*a/b:.9f}, reads mean {mean:.6f}, max {2*max(reads)}')


def check_hidden_rule(n):
    # Compute the Bayes error on every unseen question given each possible transcript.
    star = [(0,i) for i in range(1,n)]
    for design, expected in [(star, .5), (star[:-1]+[(1,2)], 1-1/(n-2))]:
        unseen = sorted(set(combinations(range(n),2))-set(design))
        counts = {}
        for rule in (-1,1):
            for x in product((-1,1),repeat=n):
                labels = tuple(rule*x[i]*x[j] for i,j in design)
                num, sums = counts.setdefault(labels,[0,[0]*len(unseen)])
                counts[labels][0] = num+1
                for k,(i,j) in enumerate(unseen):
                    sums[k] += rule*x[i]*x[j]
        assert len(counts) == 2**(n-1)
        for num,sums in counts.values():
            assert num == 4
            best = .5 + sum(map(abs,sums))/(2*num*len(unseen))
            assert abs(best-expected) < 1e-12


if __name__ == '__main__':
    for size in range(4,11):
        check_hidden_rule(size)
    print('Hidden rule checked on every world and unseen pair for n = 4 through 10')
    check_local_codes()
    for a in (3,4):
        check_hamming(a)
    print('All decoder tables checked at powers 2, 4, 6')
    for n,k in ((5,2), (5,4)):
        print(n, k, check_tables(n,k))
    assert abs(bits(.90)-.7018824866054365) < 1e-12
    assert abs(bits(.90,giant(3))-.78443199) < 1e-6
    assert bits(1)==1 and bits(.5,0)==0 and bits(.9,giant(2))==float("inf")
    print('k  minimum bits per item for 90% with connected training')
    for k in (2,4,8,16):
        print(k, round(bits(.9,k=k),6))
    print('m/n  limit  mean unseen-pair ceiling (n=4000, 50 graphs)  R90')
    rng = Random(1711)
    for r in (.35,.5,.75,1.,1.5,2.):
        g = giant(2*r)
        limit = (1+g*g)/2
        mean = sum(random_ceiling(4000,round(r*4000),rng) for _ in range(50))/50
        print(f'{r:4.2f} {limit:.6f} {mean:.6f} {bits(.9,g):.6f}')
        assert abs(mean-limit) < .02
