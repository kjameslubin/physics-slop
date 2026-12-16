"""Finite and exhaustive checks for SELECTION.md and PRACTICE.md. Standard library."""
from collections import Counter
from fractions import Fraction as Q
from functools import lru_cache
from itertools import combinations, permutations, product
from math import comb, log2
from random import Random


def selection():
    q = 2**16
    t = 2*(q-1)
    first = (1+Q(1,q*q))/2
    later = Q(1,2)+Q(t+1,q*q)
    spread = (Q(1,q)+Q(1,q*q))/2
    assert first+later == 1+Q(2*t+3,2*q*q)
    assert later < Q(50003052,100000000)
    eps = Q(2*t+3,2*q*q)
    for w in [Q(49,100),Q(51,100)]:
        attainable = max(w*spread+1-w,w*first+(1-w)*Q(1,2))
        boundary = (attainable-w*(1+eps))/(1-2*w)
        if w<Q(1,2):
            assert boundary>=1-Q(49,2)*eps>Q(99925,100000)
        else:
            assert boundary<=Q(1,2)+Q(51,2)*eps<Q(50078,100000)
        print('Immediate weight',float(w),'one-sided final boundary',float(boundary))
    print('Two problems: optimal initial, later upper, spread initial')
    print(*(f'{float(z):.10%}' for z in (first,later,spread)))

    for size in range(2,6):
        def search(valid):
            for x in range(size-1):
                if valid(x):
                    return x
            return size-1

        correct = 0
        for a,b,c,d,e in product(range(size), repeat=5):
            L, R = (a,b,c), (c,d,e)
            x = search(lambda h: (a,b,h)==L)
            y = search(lambda h: (x,d,h)==R)
            assert (x,y)==(c,e)
            for left,target in [(True,L),(False,R)]:
                registers = [a,c,0] if left else [c,d,0]
                for h in range(1,size):
                    i,j,_ = registers
                    trial = (i,h,j) if left else (i,j,h)
                    if trial==target:
                        registers[2]=h
                i,j,k = registers
                assert ((i,k,j) if left else (i,j,k))==target
            correct += int(L==(a,b,0))+int(R==(0,d,0))
        assert Q(correct,2*size**5)==(Q(1,size)+Q(1,size**2))/2

    # Independent check. For one fixed message and one initially correct
    # answer, optimize over every adaptive trial tree on the candidate worlds.
    size = 3
    worlds = list(product(range(size),repeat=2))
    @lru_cache(None)
    def best(cell,t,heldout):
        if not t:
            return max(Counter((u if heldout else (u,v)) for u,v in cell).values(),
                       default=0)
        # Trials on the known side are constant. On the other side they
        # isolate one of the remaining pairs, or have a constant response.
        return max(best(cell,t-1,heldout),
                   max((1+best(cell[:i]+cell[i+1:],t-1,heldout)
                        for i in range(len(cell))),default=0))
    for t in range(10):
        assert best(tuple(worlds),t,False)==min(size**2,1+t)
        assert best(tuple(worlds),t,True)==min(size**2,size+t)
    print('Two-problem policies and exhaustive conditional trial trees passed.')


def proper_selection():
    for q in (16,17,32,64,128,256,512):
        t = 2*(q-1)
        for k in range(1,q*q+1):
            residual = max(0,k-t)*log2(max(1,k-t))/k
            assert residual >= 2*log2(k)-2*log2(q)-3
    for p in (Q(1,2),Q(3,5),Q(3,4),Q(9,10)):
        for w in (Q(49,100),Q(51,100),2*(1-p)):
            objectives = []
            for j in range(11):
                h = Q(j,10)
                initial = 2*(1-p)+(2*p-1)*h
                later = 2*(1-p)*(1-h)
                objectives.append(w*initial+(1-w)*later)
            assert objectives[-1]-objectives[0]==w-2*(1-p)
            if w==2*(1-p):
                assert len(set(objectives))==1
    print('Log loss cell bound and selection thresholds passed.')


def projective(d):
    return [(i-1,j-1,(i^j)-1) for i in range(1,1<<d)
            for j in range(i+1,1<<d) if (i^j)>j]


def cyclic(d):
    s = (1<<(d-1))-1
    inf = 2*s
    result = projective(d-1)
    for i in range(s):
        result.append((i,s+i,inf))
        for x in range(1,(s+1)//2):
            result.append(tuple(sorted((i,s+(i+x)%s,s+(i-x)%s))))
    return result


def closure(edges,seed):
    known = set(seed)
    while True:
        old = len(known)
        for row in edges:
            if sum(x in known for x in row)>=2:
                known.update(row)
        if len(known)==old:
            return known


def cost(edges,n,alpha):
    # Shortest path over all masks, coalescing all orders at the same mask.
    # All transitions increase the integer value, so masks are topological.
    weights = [max(0,Q(k)-alpha) for k in range(4)]
    candidates = [sum(1<<x for x in e) for e in edges]
    states = [None]*(1<<n)
    states[0] = Q(0)
    for seen,u in enumerate(states):
        if u is None:
            continue
        for c in candidates:
            target = seen | c
            if target==seen:
                continue
            v = u+weights[(c & ~seen).bit_count()]
            if states[target] is None or v<states[target]:
                states[target] = v
    return states[-1]


def structures():
    for d in range(4,10):
        n = 2**d-1
        basis = [(1<<x)-1 for x in range(d)]
        a,b = projective(d),cyclic(d)
        for edges in [a,b]:
            assert len(edges)==n*(n-1)//6
            pairs = Counter(pair for e in edges for pair in combinations(e,2))
            assert len(pairs)==comb(n,2) and set(pairs.values())=={1}
            assert all(0<=i<j<k<n for i,j,k in edges)
        assert len(closure(b,[0,1,n-1]))==n
        assert len(closure(a,basis[:3]))==7
        extra = [(0,1,x) for x in basis[3:]]
        assert not set(extra)&set(a)
        assert len(closure(a+extra,basis[:3]))==n
        if d==4:
            for alpha in (Q(1),Q(4,3),Q(3,2),Q(2)):
                assert cost(a,n,alpha)==3-alpha+(d-2)*(2-alpha)
                assert cost(b,n,alpha)==5-2*alpha
            assert cost(a+extra,n,Q(1))==3
            assert min(len(closure(b,e)) for e in b)==3
    print('All pair counts, seed closures, and exact 15-point order costs passed.')


def hidden():
    # No vertex labels at practice. Query anonymous problems by index only.
    rng = Random(49802)
    n = 15
    labels = rng.sample(range(n),n)
    answers = [tuple(labels[x] for x in e) for e in cyclic(4)]
    rng.shuffle(answers)
    def verify(index,guess):
        return guess==answers[index]
    known = set(labels[x] for x in [0,1,n-1])
    while len(known)<n:
        old = len(known)
        for j in range(len(answers)):
            guesses = (g for x,y in permutations(tuple(known),2)
                       for z in range(n) if z not in known
                       for g in [(x,y,z),(x,z,y),(z,x,y)])
            hit = next((g for g in guesses if verify(j,g)),None)
            if hit is not None:
                known.update(hit)
                break
        assert len(known)>old
    earlier = {x:set() for x in known}
    for j in range(len(answers)):
        x,y,z = next(g for g in permutations(sorted(known),3) if verify(j,g))
        earlier[y].add(x)
        earlier[z].update((x,y))
    assert sorted(known,key=lambda x:len(earlier[x]))==labels
    print('Anonymized 15-point practice and reconstruction passed.')


def finite_bound():
    d,q = 9,2**32
    n = 2**d-1
    m = n*(n-1)//6
    assert m==43435 and comb(n,2)==130305
    assert 4*255*254//6 < m
    trials = 2**56
    full = sum(Q(comb(trials+m,h),q**(d+h-3)) for h in range(1,d))
    modified = (n-3)*(q-1)
    ac = Q(3,4)+full/4
    assert full<Q(24802,10**9) and ac<Q(75001,100000)
    assert modified==2181843385860 and trials>33000*modified
    print('Original rank upper',float(full),'pair accuracy upper',float(ac))
    print('Modified trials',modified,'ratio lower',float(Q(trials,modified)))
    print('Batch exponents between',2-7.5/n,'and',2-4/(n-1))


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable assertions')
    selection()
    proper_selection()
    structures()
    hidden()
    finite_bound()
