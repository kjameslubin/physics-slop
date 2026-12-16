"""Exact bounds and finite checks for EMERGENCE.md. Python standard library."""
from collections import Counter, defaultdict
from fractions import Fraction as Q
from functools import lru_cache
from itertools import product
from math import comb, log2, fsum, prod
from check_inheritance import optimum
from check_meta import conditional, extend
from check_sample_budgets import adaptive, balanced, iid, GOAL, choices
from check_breadth import rank, MUL, INV, reach_bits

TARGET = Q(9,10)


@lru_cache(None)
def score(j, m):
    # j counts independent augmented inputs in the common span.
    return optimum(64,m) if j == 0 else conditional(m,j-1,8,56)[0]


def loss_term(mass, count):
    return -float(count*mass)*log2(float(mass)) if mass and count else 0.0


@lru_cache(None)
def entropy(j,t,d=8,D=56):
    # Mean entropy of t difference labels, conditioning on their masks.
    if not j:
        return float(sum(p*r for r,p in extend(t,d+D)))
    r = j-1
    lam = Q(2)**(r-d)
    terms = []
    for i,pi in extend(t,r):
        for h,ph in extend(t,D,i):
            for k,pk in extend(t,d-r,h):
                p2 = Q(1,2**k)
                p1 = p2-lam/2**h
                p0 = p1+lam/2**i
                cells = [(p0,2**i),(p1,2**h-2**i),(p2,2**k-2**h)]
                assert all(x >= 0 for x,n in cells) and sum(x*n for x,n in cells)==1
                terms.append(float(pi*ph*pk)*sum(loss_term(x,n) for x,n in cells))
    return fsum(terms)


def log_loss(j,m,d=8,D=56):
    return entropy(j,m,d,D)-entropy(j,m-1,d,D) if m else 1.


def small_checks():
    # Two independent scalar-output maps of two-bit inputs over F2.
    # Each earlier input set may be empty. Cross-check the actual
    # distribution on a sum of the two maps by enumerating all completions.
    def value(f,w):
        return ((f & (4+w)).bit_count() % 2)
    def span(mask):
        null = [f for f in range(8)
                if all(not value(f,w) for w in range(4) if mask >> w & 1)]
        return null, {w for w in range(4) if all(not value(f,w) for f in null)}
    sets = [span(mask) for mask in range(16)]
    active = Counter()
    for i,(u,a) in enumerate(sets):
        for j,(v,b) in enumerate(sets):
            common = a & b
            n = len(common)
            dim = n.bit_length()
            active[i.bit_count()+j.bit_count()] = max(active[i.bit_count()+j.bit_count()],dim)
            for w in range(4):
                hits = sum(value(f^g,w) for f in u for g in v)
                assert (hits==0 if w in common else 2*hits==len(u)*len(v))
    assert all(active[t]==min(3,t//2) for t in range(9))
    # Enumerate transcripts and fresh queries directly, including the
    # unknown offset. Each common span has the same posterior up to a shear.
    for common in [set(),{0},{0,1},set(range(4))]:
        j = len(common).bit_length()
        maps = [f for f in range(8) if all(value(f,w)==0 for w in common)]
        worlds = [(w+(value(f,w)<<2),b) for w,f,b in product(range(4),maps,range(2))]
        answers = [[((q & x).bit_count()%2)^b for q in range(8)] for x,b in worlds]
        for m in range(4):
            correct = 0
            terms = []
            per_map = Counter()
            for masks in product(range(8),repeat=m):
                cells = defaultdict(list)
                for index,row in enumerate(answers):
                    cells[tuple(row[q] for q in masks)].append(index)
                for indices in cells.values():
                    for q in range(8):
                        ones = sum(answers[i][q] for i in indices)
                        size = len(indices)
                        correct += max(ones,size-ones)
                        for k in (ones,size-ones):
                            if k:
                                terms.append(-k*log2(k/size))
                        for i in indices:
                            per_map[(i//2)%len(maps)] += (1 if 2*ones==size else
                                2*int(answers[i][q] == (2*ones>size)))
            total = 8**(m+1)*len(answers)
            theory = optimum(3,m) if not j else conditional(m,j-1,2,1)[0]
            assert Q(correct,total)==theory
            assert len(set(per_map.values()))==1
            assert abs(fsum(terms)/total - log_loss(j,m,2,1)) < 1e-11
    print('256 input designs and 16 complete transcript/entropy checks passed')


def check_sites():
    # Evaluate interpolation weights on all P sites. The sparse design
    # uses 28 different nonzero slopes on each of eight pairs of sites.
    dense = []
    for site in range(16,240):
        row = []
        for j in range(16):
            a = 1
            for k in range(16):
                if k != j:
                    a = MUL[a][MUL[site^k][INV[j^k]]]
            row.append(a)
        dense.append(row)
    sparse = [[0]*(2*h)+[1,a]+[0]*(14-2*h) for h in range(8) for a in range(1,29)]
    for rows,weight in [(dense,16),(sparse,2)]:
        assert len(rows)==224 and rank(rows)==16
        assert all(sum(v!=0 for v in row)==weight for row in rows)
        norm = {tuple(MUL[x][INV[next(y for y in row if y)]] for x in row) for row in rows}
        assert len(norm)==224
        masks = Counter(sum(1<<i for i,x in enumerate(row) if x) for row in rows)
        best = Counter()
        for subset in range(1<<16):
            k = subset.bit_count()
            h = sum(v for u,v in masks.items() if u & subset == u)
            best[k] = max(best[k],h)
        for t in range(145):
            assert best[t//9] == (224*(t==144) if weight==16 else 28*(t//18))
    print('Both designs: all 65,536 prerequisite sets checked')


def check_groups():
    # Three 2->1 source maps, each observed on any subset of four inputs.
    # A general consistent set is a translate of the all-zero response case.
    null = []
    for subset in range(16):
        null.append([f for f in range(8) if all(
            (f & (4+w)).bit_count()%2 == 0 for w in range(4) if subset >> w & 1)])
    witnessed = 0
    for a,b,c in product(null,repeat=3):
        sums = Counter(x^y^z for x,y,z in product(a,b,c))
        assert len(set(sums.values())) == 1
        assert (len(sums)==1) == (len(a)==len(b)==len(c)==1)
        if {1,2,5} <= set(a+b+c):   # w1, w2, 1+w1 each missing at one source
            assert len(sums)==8
            witnessed += int(max(map(len,(a,b,c)))<8)
    assert witnessed>0
    # With two groups, show that either grouping leaves the same distribution
    # on three new maps (output alphabet F_256). Restrict to one byte.
    for groups in [[0,0,1,1],[0,1,1,1]]:
        sources = [[int(i==j) for j in range(4)] for i in range(4)]
        targets = [[1 if g==0 else slope for g in groups] for slope in [1,2,3]]
        assert rank(targets)==2
        known = [row for row,g in zip(sources,groups) if g==0]
        assert rank(known+targets)==len(known)+1
        assert all(rank(known+[row])==len(known)+1 for row in targets)
    print('4,096 group histories checked, including',witnessed,
          'with all three witnesses and no empty source')


def coverage_margin(m):
    # Upper bound on success given at least one uncovered site.
    return Q(240,224)*Q(25,9)*Q(2)**(m-64)


@lru_cache(None)
def flats(j,l):
    """Number of affine (l-1)-flats in a (j-1)-flat, 0 denotes empty."""
    if l==0:
        return 1
    if l>j:
        return 0
    a = prod(2**(j-1)-2**i for i in range(l-1))
    b = prod(2**(l-1)-2**i for i in range(l-1))
    assert a%b==0
    return 2**(j-l)*(a//b)


def common_span(d,sites,n):
    """Distribution of common augmented dimension for each iid budget <= n."""
    # At one site, count ordered streams whose affine span contains
    # a particular flat. Subsequent doublings interleave site groups.
    size = 1 << d
    counts = [1]+[0]*(d+1)
    cover = [[] for l in counts]
    for t in range(n+1):
        after = [0]*len(counts)
        for j,c in enumerate(counts):
            q = choices(j,d)
            after[j] += (size-q)*c
            if q:
                after[j+1] += q*c
        for l,a in enumerate(cover):
            v = sum(c*flats(j,l) for j,c in enumerate(counts))
            assert v % flats(d+1,l) == 0
            a.append(v//flats(d+1,l))
        counts = after
    coeff = [[comb(t,i)*(1+(2*i<t)) for i in range(1+t//2)] for t in range(n+1)]
    h = 1
    while h < sites:
        for l,a in enumerate(cover):
            b = [0]*(n+1)
            for t in range(2*h*l,n+1):
                b[t] = sum(coeff[t][i]*a[i]*a[t-i] for i in range(h*l,1+t//2))
            cover[l] = b
        h *= 2
    assert h==sites
    result = []
    for t in range(n+1):
        row = [0]*(d+2)
        for l in reversed(range(d+2)):
            row[l] = (flats(d+1,l)*cover[l][t]
                      - sum(flats(j,l)*row[j] for j in range(l+1,d+2)))
        assert min(row)>=0 and sum(row)==(sites*size)**t
        result.append([Q(v,(sites*size)**t) for v in row])
    return result


def check_passive(complete):
    # For d=2 a span has 0, 1, 2 or 4 points. Three points span all four.
    for t,row in enumerate(common_span(2,2,5)):
        counts = Counter()
        for stream in product(range(8),repeat=t):
            common = set(range(4))
            for i in (0,1):
                points = {x//2 for x in stream if x%2==i}
                if len(points)<3:
                    common &= points
            counts[len(common).bit_length()] += 1
        assert row==[Q(counts[j],8**t) for j in range(4)]
    distribution = common_span(8,16,len(complete)-1)
    assert [row[-1] for row in distribution] == complete
    means = [sum(v*score(j,11) for j,v in enumerate(row)) for row in distribution]
    assert all(a<=b for a,b in zip(means,means[1:]))
    # Reserve a prefix for the partial maps. A full map can collide with it.
    error = Q(1,2**(56*16-68))
    assert means[325] < TARGET <= means[326]-error
    assert Q(656,10**7) < means[426]-means[425]-error
    assert means[426]-means[425]+error < Q(658,10**7)
    print('Random T    P mean accuracy    Complete coverage')
    for t in [144,192,224,256,288,316,325,326,352,384,425,426]:
        print(f'{t:8d} {float(means[t]):18.10%} {float(complete[t]):18.10%}')
    print('First T with mean accuracy >= 90%',next(i for i,v in enumerate(means) if v >= TARGET))
    print('Maximum one-step change',float(max(b-a for a,b in zip(means,means[1:]))))


def check_counts():
    a = adaptive(8,16,187)
    r = iid(8,16,426)
    check_passive(r)
    for h in range(1,15):
        assert reach_bits(h+1)>504*h
    for name,n,prev,now in [
        ('chosen',144,Q(0),Q(1)), ('adaptive',187,a[186],a[187]),
        ('fixed',316,balanced(8,16,315),balanced(8,16,316)),
        ('random',426,r[425],r[426])]:
        ceiling = prev+(1-prev)*coverage_margin(56)
        assert ceiling < GOAL <= now
        # At m=11, even one passing family cannot meet the reliability target.
        assert prev+(1-prev)*224*coverage_margin(11) < GOAL
        print(name,n,'probability upper one task short (m=56)',float(ceiling))
    assert 240*Q(25,9)*Q(2)**(54-64) < GOAL
    assert 16*Q(25,9)*Q(2)**(54-64) < GOAL
    # Upper threshold for the 16 Q families rescuing failures on P sites.
    u = Q(31,100)
    c = min(sum(comb(16,i)*u**i*(1-u)**(16-i) for i in range(min(k,17)))/k
            for k in range(1,225))
    assert c == (1-u)**16
    print('Rescue bound constant',float(c))
    for m,j in [(63,8),(65,7),(66,4)]:
        p0 = score(0,m)
        variance = (1-p0)**2/256
        assert variance/(variance+(TARGET-p0)**2) < u
        floor = 2*p0-1
        lost = 224*(TARGET-score(j,m))/(TARGET-floor)
        assert c*lost > 1-GOAL
        print('m, j, expected failures lower, failure probability lower',
              m,j,float(lost),float(c*lost))
    assert score(9,10) < TARGET <= score(9,11)
    assert score(8,63) < TARGET <= score(8,64)
    assert score(7,65) < TARGET and score(5,66) >= TARGET
    assert score(4,66) < TARGET and score(0,67) >= TARGET
    assert all(score(j,11) <= score(j+1,11) for j in range(9))
    print('T   bits   P accuracy@11    log loss    R@11   minimum m')
    for t in [0,16,32,48,64,80,96,112,128,143,144]:
        j = min(t//16,9)
        minimum = 11 if j==9 else 64 if j==8 else 66 if j>=5 else 67
        print(f'{t:3d} {56*t:5d} {float(score(j,11)):16.12%} '
              f'{log_loss(j,11):.10f} {224*int(j==9):4d} {minimum:6d}')
    assert abs(log_loss(9,11)-2*(1-float(score(9,11)))) < 1e-12
    assert log_loss(8,11)-log_loss(9,11) > .515


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    small_checks()
    check_sites()
    check_groups()
    check_counts()
