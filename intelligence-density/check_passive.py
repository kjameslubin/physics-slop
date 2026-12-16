"""Verify the relation learner in PASSIVE.md by modular elimination."""
from itertools import product
from math import exp, factorial
from random import Random
from check_language import table


def solve(n,triples):
    """Solve f(a)+g(b)-h(c)=0 mod n: log2(kernel size), row signatures.

    Pack rows with wide lanes. All updates are nonnegative with a lane
    strictly wider than a product plus one coefficient. No carry crosses
    a lane. Lower the modulus only when all remaining entries are even.
    """
    d = n.bit_length()-1
    assert 1 << d == n
    width = 2*d+1
    shifts = [i*width for i in range(3*n)]
    unit = sum(1 << s for s in shifts)
    rows = [(1 << shifts[a])+(1 << shifts[b+n])+((n-1) << shifts[c+2*n])
            for a,b,c in triples]
    pivots = []
    capacity = [d]*(3*n)
    # Each eliminated pivot equation makes its variable a function of
    # later free coordinates modulo 2^k, with d-k free upper bits.
    for k in range(d,0,-1):
        modulus = 1 << k
        modmask = modulus-1
        lanes = modmask*unit
        for j,shift in enumerate(shifts):
            if not capacity[j]:
                continue
            idx = next((i for i,row in enumerate(rows) if (row >> shift) & 1),None)
            if idx is None:
                continue
            pivot = rows.pop(idx)
            inverse = pow((pivot >> shift) & modmask,-1,modulus)
            pivot = (pivot*inverse) & lanes
            for i,row in enumerate(rows):
                factor = (-(row >> shift)) & modmask
                if factor:
                    rows[i] = (row+factor*pivot) & lanes
            pivots.append((j,k,[(i,(pivot >> s)&modmask) for i,s in enumerate(shifts)
                                if i!=j and (pivot >> s)&modmask]))
            capacity[j] = 0
        assert all(not (row & unit) for row in rows)
        rows = [row >> 1 for row in rows if row]
    assert not rows
    bits = 3*n*d-sum(k for j,k,terms in pivots)
    # Back-substitute one generator per free variable or high-bit choice.
    power = [0]*(3*n)
    for j,k,terms in pivots:
        power[j] = k
    generators = []
    for free,value in enumerate(power):
        if value == d:
            continue
        x = [0]*(3*n)
        x[free] = 1 << value
        for j,k,terms in reversed(pivots):
            x[j] = (x[j]-sum(x[i]*z for i,z in terms)) % n
        assert all((x[a]+x[b+n]-x[c+2*n])%n == 0 for a,b,c in triples)
        generators.append(x)
    assert bits == sum(d-k for k in power)
    return bits,list(zip(*generators))


def recover(n,triples):
    used = [set(col) for col in zip(*triples)]
    assert len(used)==3 and min(map(len,used))>n//2
    missing = [n-len(s) for s in used]
    bits,rows = solve(n,triples)
    # Matching this number certifies all solutions on seen symbols.
    if bits != (3+sum(missing))*(n.bit_length()-1):
        return missing, bits, None
    def plus(x,y):
        return tuple((a+b)%n for a,b in zip(x,y))
    def minus(x,y):
        return tuple((a-b)%n for a,b in zip(x,y))
    blocks = [{j:rows[n*i+j] for j in group} for i,group in enumerate(used)]
    left = list(blocks[0].values())
    group = {minus(x,y) for x in left for y in left}
    assert len(group)==n
    for block in blocks:
        coset = {plus(next(iter(block.values())),w) for w in group}
        extras = sorted(coset-set(block.values()))
        unused = sorted(set(range(n))-block.keys())
        assert len(extras)==len(unused)
        block.update(zip(unused,extras))
    l,r,o = blocks
    inverse = {v:j for j,v in o.items()}
    result = [[inverse[plus(l[i],r[j])] for j in range(n)] for i in range(n)]
    assert all(result[i][j]==k for i,j,k in triples)
    return missing,bits,result


def limit(c):
    lam = exp(-c)
    return (exp(-lam)*sum(lam**j/factorial(j)**2 for j in range(50)))**3


def small():
    # Check every subset of the 2-by-2 table by enumerating raw solutions.
    for mask in range(16):
        triples = [(i,j,i^j) for i,j in product(range(2),repeat=2)
                   if mask >> (2*i+j) & 1]
        bits,rows = solve(2,triples)
        brute = {x for x in product(range(2),repeat=6)
                 if all((x[i]+x[2+j]-x[4+k])%2==0 for i,j,k in triples)}
        span = {tuple(sum(z*w for z,w in zip(row,coefs))%2 for row in rows)
                for coefs in product(range(2),repeat=len(rows[0]))}
        assert len(brute)==1<<bits and span==brute
    # Exercise a non-field modulus. Include cases with order-two pivots.
    for shape in [(1,1),(2,)]:
        n = 4
        truth = table(shape,Random(7))
        triples = [(i,j,truth[i][j]) for i,j in product(range(n),repeat=2)]
        for subset in [triples,triples[1:],triples[::2],triples[:11]]:
            bits,rows = solve(n,subset)
            # Output variables are fixed for seen outputs. Count assignments
            # of both inputs then multiply by choices on absent outputs.
            count = 0
            for vals in product(range(4),repeat=8):
                out = {}
                for i,j,k in subset:
                    v=(vals[i]+vals[4+j])%4
                    if out.setdefault(k,v)!=v:
                        break
                else:
                    count += 4**(4-len(out))
            assert count == 1<<bits
            if bits <= 10:
                span = {tuple(sum(z*w for z,w in zip(row,coefs))%n for row in rows)
                        for coefs in product(range(n),repeat=len(rows[0]))}
                assert len(span)==count
        missing,bits,result = recover(n,triples)
        assert missing==[0]*3 and bits==6 and result==truth
        # Remove one symbol from two roles and recover by exclusion.
        subset = [(i,j,k) for i,j,k in triples if max(j,k)<3]
        missing,bits,result = recover(n,subset)
        assert missing==[0,1,1] and bits==10 and result==truth
        # With a third omission one table has extra solutions. Check
        # that the certificate withholds the unsupported conclusion.
        subset = [(i,j,k) for i,j,k in triples if max(i,j,k)<3]
        missing,bits,result = recover(n,subset)
        assert missing==[1]*3
        if shape == (1,1):
            assert bits==14 and result is None
        else:
            assert bits==12 and result==truth
    print('Small kernels, generators and missing-symbol completion checked')


def full():
    for shape in [(8,), (1,)*8, (1,2,5)]:
        rng = Random(418)
        n = 256
        truth = table(shape,rng)
        triples = []
        for _ in range(2048):
            i,j = rng.randrange(n),rng.randrange(n)
            triples.append((i,j,truth[i][j]))
        missing,bits,result = recover(n,triples)
        print('shape',shape,'absent',missing,'solution bits',bits,
              'all 65536 recovered',result==truth,flush=True)
        assert max(missing)<=1 and result==truth


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    small()
    full()
    print('Limiting success at c = -1, 0, 1, 2, 3:',[round(limit(c),8) for c in range(-1,4)])
