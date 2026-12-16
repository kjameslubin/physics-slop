"""Checks for SOURCE_FEEDBACK.md. Python standard library."""
from fractions import Fraction as F
from math import prod
from itertools import product
from check_emergence import common_span, flats, score
from check_sample_budgets import adaptive
from check_inheritance import ranks


def contained(d, t, j):
    if not t:
        return F(int(j == 0))
    return sum(p * F(flats(r+1, j), flats(d+1, j))
               for r, p in ranks(d, t-1).items())


def fixed_distribution(d, sizes):
    out = [F(0)] * (d+2)
    for j in reversed(range(d+2)):
        count = flats(d+1, j)*prod(contained(d,t,j) for t in sizes)
        out[j] = count - sum(p*flats(i,j) for i,p in enumerate(out) if i > j)
    assert min(out) >= 0 and sum(out) == 1
    return out


def best_point(d, k, budget):
    # Good streams of length t whose affine span contains a single fixed point.
    base = 1 << d
    good = [0]
    counts = [1]+[0]*d
    for t in range(1,budget+1):
        good.append(sum(c << r for r,c in enumerate(counts)))
        after = [0]*(d+1)
        for r,c in enumerate(counts):
            after[r] += c << r
            if r < d:
                after[r+1] += (base-(1 << r))*c
        counts = after
    for t in range(min(16, budget+1)):
        assert F(good[t],base**t) == contained(d,t,1)
    dp = [1]+[0]*budget
    for _ in range(k):
        dp = [max(dp[i]*good[t-i] for i in range(t+1)) for t in range(budget+1)]
    return F(dp[-1], base**budget)


def hitting_cost(d,j):
    return sum((1-F(flats(r,j),flats(d+1,j)))/(1-(F(2)**(r-1-d) if r else 0))
               for r in range(d+1))


def small():
    # Explicit spans and exact expected times using small-set transitions.
    d = 2
    def span(s):
        return frozenset(range(4)) if len(s)>=3 else frozenset(s)
    for a,b in product(range(5), repeat=2):
        counts = [0]*4
        for trial in product(range(4), repeat=a+b):
            common = span(set(trial[:a])) & span(set(trial[a:]))
            counts[len(common).bit_length()] += 1
        assert fixed_distribution(d,[a,b]) == [F(c,4**(a+b)) for c in counts]
    for goal in (set(),{0},{0,1},set(range(4))):
        def expected(s):
            if goal <= s:
                return F(0)
            return (4+sum(expected(span(s|{i})) for i in set(range(4))-s))/(4-len(s))
        assert expected(frozenset()) == hitting_cost(d,len(goal).bit_length())
    print('25 small schedules and 4 hitting times checked by direct enumeration')


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('Enable assertions')
    small()
    T = 187
    random = common_span(8,16,T)[T]
    fixed = fixed_distribution(8,[11]*5+[12]*11)
    for name,row in [('Random',random),('Balanced',fixed)]:
        mean = sum(p*score(j,11) for j,p in enumerate(row))
        print(name,'full data ceiling',f'{float(mean):.10%}')
    point = best_point(8,16,T)
    assert point == sum(p*F(flats(j,1),256) for j,p in enumerate(fixed))
    bound = (1+point)/2 + (1-point)*F(1,2**47)
    success = adaptive(8,16,T)[T]
    achieved = success*score(9,11)+(1-success)/2
    assert bound < F(63531,100000)
    assert achieved > F(93780,100000) and achieved-bound>F(30249,100000)
    print('Every fixed schedule upper bound',float(bound))
    print('Adaptive full coverage',float(success),'accuracy lower bound',float(achieved))
    last = F(0)
    for j in range(1,10):
        v = hitting_cost(8,j)
        assert v > last
        print('j',j,'mean tasks/source',v,float(v),'accuracy',float(score(j,11)))
        last = v
