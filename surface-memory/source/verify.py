"""Finite checks for the multiscale proof. Only Python 3.10+ is required.
Run without -O. Tests are diagnostics, not a replacement for the lemmas.
"""
from functools import lru_cache
from itertools import product
from math import isqrt
from random import Random
rng = Random(102318)

def checks(d):
    # Integer masks. Same X checks and logical X as in the rotated patch.
    result = []
    for y in range(d-1):
        for x in range(-(y % 2), d, 2):
            result.append(sum(1 << (d*yy+xx)
                              for yy in (y, y+1)
                              for xx in (x, x+1) if 0 <= xx < d))
    assert len(result) == (d*d-1)//2
    return result, (1 << d)-1

def null_basis(rows, n):
    mat = list(rows)
    piv = []
    for c in range(n):
        i = len(piv)
        j = next((j for j in range(i, len(mat)) if mat[j] >> c & 1), None)
        if j is None:
            continue
        mat[i],mat[j] = mat[j],mat[i]
        for k in range(len(mat)):
            if k != i and mat[k] >> c & 1:
                mat[k] ^= mat[i]
        piv.append(c)
    assert len(piv) == len(mat)
    return [(1 << f) | sum(1 << p for p,r in zip(piv,mat) if r >> f & 1)
            for f in range(n) if f not in piv]

def witness_count(d, support):
    # Max number of marked leaves, including multiplicity. The split is
    # horizontal or vertical. Each half has its own independent offset.
    @lru_cache(None)
    def score(x,y,n):
        if n == 1:
            return max(support >> (d*(y+dy)+x+dx) & 1
                       for dx,dy in product(range(2), repeat=2))
        s = n//2
        hz = sum(max(score(x+t,y+v,s) for t in range(s+1)) for v in (0,s))
        vt = sum(max(score(x+v,y+t,s) for t in range(s+1)) for v in (0,s))
        return max(hz,vt)
    R = 1 << ((d-1).bit_length()-1)
    result = max(score(x,y,R) for x,y in product(range(d-R), repeat=2))
    score.cache_clear()
    return result,R

def test_operators(d, trials):
    rows, top = checks(d)
    basis = null_basis(rows,d*d)
    n = 0
    masks = range(1 << len(basis)) if trials is None else (
        rng.getrandbits(len(basis)) for _ in range(trials))
    for mask in masks:
        E = 0
        for i,m in enumerate(basis):
            if (mask >> i) & 1:
                E ^= m
        if not (top & E).bit_count() % 2:
            continue
        assert not any((m & E).bit_count() % 2 for m in rows)
        score,R = witness_count(d,E)
        assert score == R, (d,E,score,R)
        n += 1
    assert n > 0
    if trials is None:
        assert n == (1 << (len(basis)-1))
    print('All' if trials is None else 'Sampled', 'logical differences',d,n,'passed')

def test_decoder():
    d=3
    rows,top=checks(d)
    best={}
    records=[]
    for e in range(512):
        syn = tuple((r & e).bit_count()%2 for r in rows)
        logical=(top & e).bit_count()%2
        v,R=witness_count(d,e)
        best[syn]=min(best.get(syn,(R+1,0)),(v,logical))
        records.append((syn,v,logical))
    for syn,v,logical in records:
        if logical != best[syn][1]:
            assert 2*v >= R
    print('Exhaustive syndrome decoder d=3, all 512 errors passed')

def test_serpent(d,m):
    assert m%2 == 1 and 2*m+5 < d
    y0 = (d-2)//2-m
    x0 = (d-2)//2
    x0 += (y0-x0)%2
    # (x,y) labels the X check whose upper left corner is (x,y).
    grid=[(x0+u-v,y0+u+v) for v in range(m)
          for u in (range(m) if v%2 == 0 else reversed(range(m)))]
    assert len(set(grid)) == m*m
    assert grid[-1] == (x0,y0+2*m-2)
    def col(y):
        return (x0+(y-y0)%2,y)
    path = ([col(y) for y in range(y0)] + grid
            + [col(y) for y in range(grid[-1][1]+1,d-1)])
    assert len(set(path))==len(path)
    assert all(0 <= x < d-1 and 0 <= y < d-1 and (x-y)%2==0 for x,y in path)
    assert all(abs(x-u)==abs(y-v)==1 for (x,y),(u,v) in zip(path,path[1:]))
    data = ([(path[0][0],0)] +
            [(max(x,u),max(y,v)) for (x,y),(u,v) in zip(path,path[1:])] +
            [(path[-1][0],d-1)])
    assert len(set(data)) == len(data) == d-2*(m-1)+m*m-1
    assert all(max(abs(x-u),abs(y-v))<=1 for (x,y),(u,v) in zip(data,data[1:]))
    # Count incident errors directly. Avoid storing a large dense matrix.
    count={}
    for x,y in data:
        for v in (y-1,y):
            if 0 <= v < d-1:
                check=(x-(x-v)%2,v)
                count[check]=count.get(check,0)+1
    assert set(count.values()) == {2} and set(count)==set(path)
    assert m*m-1 > len(data)/2
    print('Disk example, d, m, internal and total lengths',d,m,m*m-1,len(data))

def test_packing():
    # Pick concentric/opposite alignments and corners biased toward the center.
    R=128
    for j in range(100):
        nodes=[(0,0)]
        s=R
        while s>1:
            t=s//2
            children=[]
            for x,y in nodes:
                axis=rng.randrange(2)
                for gap in (0,t):
                    delta=rng.choice([0,t,rng.randrange(t+1)])
                    children.append((x+gap,y+delta) if axis==0 else (x+delta,y+gap))
            nodes=children
            s=t
        pts=[(x+int(x<R//2),y+int(y<R//2)) if j%2
             else (x+rng.randrange(2),y+rng.randrange(2)) for x,y in nodes]
        assert len(pts)==R
        for x,y in pts:
            distances=sorted(max(abs(x-u),abs(y-v)) for u,v in pts)
            for k,r in enumerate(distances,1):
                assert k <= (4 if r==0 else 32*r)
    print('Packing with multiplicities, R=128, 100 trees passed')

if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Assertions are required')
    test_decoder()
    for d in (3,5):
        test_operators(d,None)
    for d in (7,9,11,13,15,17,19,31,33):
        test_operators(d,100)
    for d in (41,101,401,1001):
        test_serpent(d,isqrt(d)+2-(isqrt(d)+1)%2)
    test_packing()
