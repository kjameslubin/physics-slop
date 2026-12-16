"""Finite checks for COMPOSITION.md. Standard library."""
from collections import Counter, defaultdict
from fractions import Fraction as Q
from itertools import combinations, product

swaps = [(0,1,2,3),(1,0,3,2),(2,3,0,1),(3,2,1,0)]


def answers(x,y,s):
    return tuple(sorted({(x,y),(swaps[s][x],swaps[s][y])}))


def structure(n,edges,kinds):
    pending = set(range(n))
    tests = []
    while pending:
        marked = {pending.pop()}
        while True:
            count = len(marked)
            for i,j in edges:
                if i in marked or j in marked:
                    marked.update((i,j))
            if len(marked)==count:
                break
        pending.difference_update(marked)
        indices = [i for i,(x,y) in enumerate(edges) if x in marked]
        styles = {kinds[i] for i in indices}
        if len(styles)==1 and 0 not in styles:
            e = indices[0]
            tests.append((e,1 if kinds[e]!=1 else 2))
    return tests


def local_tables(n,edges):
    worlds = list(product(range(4),repeat=n))
    table = [[tuple(answers(w[i],w[j],s) for w in worlds)
              for s in range(4)] for i,j in edges]
    counts = Counter()
    for kinds in product(range(4),repeat=len(edges)):
        tests = structure(n,edges,kinds)
        c = len(tests)
        counts[c] += 1
        records = zip(*(table[i][s] for i,s in enumerate(kinds)))
        classes = defaultdict(set)
        for w,r in zip(worlds,records):
            # Test the first candidate from each ambiguous component's table.
            changes = tuple(r[k][0] in answers(w[edges[k][0]],w[edges[k][1]],s)
                            for k,s in tests)
            assert changes not in classes[r]
            classes[r].add(changes)
        assert len(classes)==4**n//(1<<c)
        assert all(len(cell)==1<<c for cell in classes.values())
    print(n,'vertices,',len(edges),'edges. Counts by ambiguity:',dict(counts))


def trials():
    # With full configurations as the only remaining tests, the all-fail
    # path deletes one candidate at a time. Optimize every two-bin split.
    for c in range(1,7):
        worlds = 1<<c
        for t in range(worlds+1):
            best = max(min(h,t+1)+min(worlds-h,t+1) for h in range(worlds+1))
            assert best==min(worlds,2*(t+1))
    cap = Q(1441,1<<32)
    assert cap<Q(34,10**8) and (1+cap)/2<Q(50000017,10**8)
    print('Integrated score upper, mean score upper:',float(cap),float((1+cap)/2))


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable assertions')
    local_tables(3,list(combinations(range(3),2)))
    local_tables(4,list(combinations(range(4),2)))
    local_tables(4,[(0,1),(2,3)])
    local_tables(5,[(0,1),(1,2),(3,4)])
    trials()
