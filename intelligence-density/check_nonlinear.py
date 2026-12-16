"""Finite checks for the nonlinear bounds. Run python3 -B check_nonlinear.py."""
from fractions import Fraction as F
from itertools import product
from math import comb, sqrt

LAMBDA = F(4,9)


def layout(lengths):
    rates = [F(1,k) for k in lengths]+[F(0)]
    corrs = [F(comb(k-1,(k-1)//2),2**(k-1)) for k in lengths]+[F(0)]
    dx = [a-b for a,b in zip(rates,rates[1:])]
    de = [a-b for a,b in zip(corrs,corrs[1:])]
    slopes = [x/y for x,y in zip(dx,de)]
    area = sum(q*x for q,x in zip(slopes,dx))
    assert all(a >= b > 0 for a,b in zip(slopes,slopes[1:]))
    assert F(2,5)*slopes[0]**2 <= area
    # Rationally verify the squared Cauchy equality. Also reconstruct
    # the probabilities and directly sum over every pair of group sizes.
    assert sum(y*q*q for y,q in zip(de,slopes)) == area
    factor = sqrt(F(2,5)/area)
    tail = [1.0]+[factor*float(q) for q in slopes]+[0.0]
    mass = [a-b for a,b in zip(tail,tail[1:])]
    assert min(mass) >= 0 and abs(sum(mass)-1) < 1e-12
    bits = 1+sum(p*float(r) for p,r in zip(mass,rates))
    loss = sum(p*q*(1-float(max(x,y))) for p,x in zip(mass,corrs)
               for q,y in zip(mass,corrs))
    assert abs(loss-.4) < 1e-10 and abs(bits-(2-sqrt(F(2,5)*area))) < 1e-11
    print('lengths through', lengths[-1], 'count',len(lengths),'rate',f'{bits:.10f}')
    return area


def check_small():
    for k in range(1,14,2):
        score = sum(x[0]*(1 if sum(x)>0 else -1) for x in product((-1,1), repeat=k))
        assert score == 2*comb(k-1,(k-1)//2)
    # Enumerate all sign triples with orthogonal target signs (the three
    # absolute sums are 1, 1, 3/2 for k=1,2,3). Also check all choices
    # of sign errors on a triangle of products with a fair target product.
    for k in (2,3):
        mean = F(sum(abs(sum(x)) for x in product((-1,1),repeat=k)),2**k)
        assert mean-k*LAMBDA <= F(2,9)
    for k in range(4,10001):
        assert k <= (k*LAMBDA+F(2,9))**2
    signs = list(product((-1,1),repeat=3))
    even = [x for x in signs if x[0]*x[1]*x[2] == 1]
    odd = [x for x in signs if x[0]*x[1]*x[2] == -1]
    for x,y in product(even,odd):
        assert F(sum(x)+sum(y),2) <= 2
    # Remove the largest correlation edge. Enumerate the neighboring
    # maxima at multiples of 1/90, for all single and multiple cases.
    for i in range(41,91):
        for j in range(41,i+1):
            if 2*i+j > 180:
                continue
            for u,v in product((1,2),repeat=2):
                a = i-40 if u==1 else 20
                b = j-40 if v==1 else 20
                assert a+b <= 50
    assert 2*(F(4,5)-LAMBDA)/(1-LAMBDA) == F(32,25)
    print('Majority correlations, triangle and edge bounds checked')


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable Python assertions')
    check_small()
    assert layout([1,3]) == F(10,9)
    layout([1,7])
    for last in (7,31,255):
        area = layout(list(range(1,last+1,2)))
    assert F(2,5)*area > (2-F(131649,100000))**2
