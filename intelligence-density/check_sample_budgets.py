"""Exact sample counts for SAMPLE_BUDGETS.md, using only the standard library."""
from fractions import Fraction as Q
from functools import lru_cache
from itertools import product
from math import comb, prod
from check_inheritance import optimum

GOAL = Q(99, 100)


def choices(stage, d):
    """Number of draws increasing augmented rank from stage to stage+1."""
    return (1 << d) - ((1 << (stage-1)) if stage else 0)


def completed_counts(d, n):
    """Integer counts of ordered streams whose affine span is full."""
    counts = [1] + [0]*(d+1)
    done = [0]
    for _ in range(n):
        after = [0]*len(counts)
        for i, c in enumerate(counts):
            k = choices(i, d)
            after[i] += ((1 << d) - k) * c
            if k:
                after[i+1] += k * c
        counts = after
        done.append(counts[-1])
    return done


def full(d, n):
    if n < d+1:
        return Q(0)
    return prod(1-Q(1 << i, 1 << (n-1)) for i in range(d))


def balanced(d, sites, n):
    k, r = divmod(n, sites)
    return full(d, k)**(sites-r)*full(d, k+1)**r


def adaptive(d, sites, n):
    """Finish each site before moving on. Stage counts the useful samples so far."""
    goal = (d+1)*sites
    counts = [1] + [0]*goal
    probs = [Q(0)]
    for j in range(1, n+1):
        after = [0]*(goal+1)
        for i, c in enumerate(counts):
            k = choices(i % (d+1), d) if i < goal else 0
            after[i] += ((1 << d) - k)*c
            if k:
                after[i+1] += k*c
        counts = after
        assert sum(counts) == 1 << (d*j)
        probs.append(Q(counts[-1], 1 << (d*j)))
    return probs


def iid(d, sites, n):
    """Double the site set by interleaving all ordered successful streams."""
    a = completed_counts(d, n)
    h = 1
    while h < sites:
        b = [0]*(n+1)
        start = h*(d+1)
        for t in range(2*start, n+1):
            b[t] = sum(comb(t,i)*a[i]*a[t-i]*(1+(i*2<t))
                       for i in range(start, t//2+1))
        a = b
        h *= 2
    assert h == sites
    return [Q(c, (sites << d)**j) for j, c in enumerate(a)]


def miss_bound(m):
    return Q(240,224)*Q(25,9)*Q(2)**(m-64)


def independent_iid_bounds(n):
    # Count failures of one site and of two specified sites directly from
    # binomial and multinomial occupancies. No stream-doubling recurrence.
    failures = [int((1-full(8,k)) * (256**k)) for k in range(n+1)]
    one = sum(comb(n,k)*failures[k]*(15*256)**(n-k) for k in range(n+1))
    two = 0
    for k in range(n+1):
        other = sum(comb(k,j)*failures[j]*failures[k-j] for j in range(k+1))
        two += comb(n,k)*other*(14*256)**(n-k)
    lo = 1-Q(16*one, 4096**n)
    return lo,lo+Q(120*two,4096**n)


def tests():
    # In dimension one a site is complete exactly when both values have occurred.
    a = adaptive(1, 2, 7)
    b = iid(1, 2, 7)
    for n in range(8):
        fixed = max(full(1,k)*full(1,n-k) for k in range(n+1))
        assert fixed == balanced(1,2,n)
        assert b[n] == Q(sum(len(set(seq)) == 4 for seq in product(range(4), repeat=n)), 4**n)
        def hit(seq):
            j = next((i for i in range(1,n) if seq[i]!=seq[0]), n)
            return len(set(seq[j+1:])) == 2
        assert a[n] == Q(sum(hit(seq) for seq in product(range(2),repeat=n)),2**n)

    # Independent optimization over every available next site on small instances.
    @lru_cache(None)
    def best(d, state, remaining):
        if min(state) == d+1:
            return Q(1)
        if not remaining:
            return Q(0)
        scores = []
        for i, r in enumerate(state):
            if r == d+1:
                continue
            q = Q(choices(r,d),1<<d)
            new = state[:i]+(r+1,)+state[i+1:]
            scores.append(q*best(d,new,remaining-1)+(1-q)*best(d,state,remaining-1))
        return max(scores)
    for d, h in [(1,2),(2,3),(3,2)]:
        assert all(v == best(d,(0,)*h,n) for n,v in enumerate(adaptive(d,h,18)))
    for n, c in enumerate(completed_counts(8, 32)):
        assert Q(c,256**n) == full(8,n)
    print('Small-stream enumeration, optimal adaptive policy and rank checks passed.')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable assertions')
    tests()
    assert optimum(8,10) < Q(9,10) <= optimum(8,11)
    assert optimum(64,67) >= Q(9,10)
    a = adaptive(8,16,200)
    b = iid(8,16,426)
    for n in (425,426):
        low, high = independent_iid_bounds(n)
        assert low <= b[n] <= high
        if n==425:
            assert high+(1-high)*miss_bound(56) < GOAL
        else:
            assert low >= GOAL
        print('Independent iid coverage bounds',n,float(low),float(high))
    for policy, n, before, at in [
        ('choose site and input', 144, Q(0), Q(1)),
        ('adaptive site', 187, a[186], a[187]),
        ('fixed schedule', 316, balanced(8,16,315), balanced(8,16,316)),
        ('iid sites', 426, b[425], b[426])]:
        for m in range(11,57):
            ceiling = before+(1-before)*miss_bound(m)
            assert ceiling < GOAL <= at
        print(f'{policy}: {n}. Coverage before {float(before):.10%}, at {float(at):.10%}.')
        print(f'  Success upper bound one task short at m=56: {float(ceiling):.10%}')
    print('Conditional residual bound at m=11 and 56:', float(miss_bound(11)),float(miss_bound(56)))
    print('144 random draws on a balanced schedule:',float(balanced(8,16,144)))
    for k in [9,12,16,19,20]:
        print(f'{k} per site, {16*k} prior tasks: {float(full(8,k)**16):.10%} coverage')
