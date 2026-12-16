"""Partial-exchange example and integer certificates for four Chernoff rates."""
from fractions import Fraction as Q
from math import isqrt, log2, sqrt
from statistics import NormalDist
import numpy as np

scale = 10**15

def sqrt_bracket(x):
    k=isqrt((x.numerator*scale**2)//x.denominator)
    a,b=Q(k,scale),Q(k+1,scale)
    assert a*a<=x<b*b
    return a,b

def pair_list(x):
    # Rigorous upper bounds on the two roots and the repeated entries.
    z=Q(9,100)
    a=1-2*z*x
    C=z*z*(x*x+4*x*(1-x))
    lo,hi=sqrt_bracket(a*a-4*C)
    return [(a+hi)/2,z*x,z*x,(a-lo)/2]

def power_up(x,y):
    # Upper endpoint of a rational interval for a positive rational power.
    p,q=y.numerator,y.denominator
    lo=0
    hi=2*scale
    rhs=x.numerator**p*scale**q
    factor=x.denominator**p
    assert hi**q*factor>=rhs
    while hi-lo>1:
        mid=(hi+lo)//2
        if mid**q*factor>=rhs:
            hi=mid
        else:
            lo=mid
    return Q(hi,scale)

def certify(name,probs,t,b,rate):
    # Test sum(p**(1-t)) < 2**(t*b-rate) by raising both sides
    # to the denominator of t*b-rate. All arithmetic here is exact.
    bound=sum(power_up(x,1-t) for x in probs)
    x=t*b-rate
    left=bound.numerator**x.denominator * 2**max(0,-x.numerator)
    right=bound.denominator**x.denominator * 2**max(0,x.numerator)
    assert left<right
    print(f"{name:9s} certified bit exponent > {float(rate):.4f}")

def spectrum(y,j):
    A=y.swapaxes(1,j).reshape(4,4)
    return np.linalg.svd(A,compute_uv=False)**2

def H(p):
    return -sum(float(x)*log2(float(x)) for x in p)

if __name__=="__main__":
    z=[Q(9,10),Q(1,10)]
    ordinary=[a*b for a in z for b in z]
    spatial=pair_list(Q(1,4))
    crossed=pair_list(Q(3,4))
    S=np.eye(4).reshape([2]*4).swapaxes(2,3).reshape(4,4)
    U=(sqrt(3)*np.eye(4)-1j*S)/2
    T=(U@np.diag(np.sqrt(np.array(ordinary,float)))).reshape((2,)*4)
    for j in range(4):
        A=T.swapaxes(0,j).reshape(2,8)
        np.testing.assert_allclose(A@A.conj().T,np.diag([.9,.1]),atol=2e-15,rtol=0)
    for j,(name,prob) in enumerate(zip(("ordinary","spatial","crossed"),(ordinary,spatial,crossed)),1):
        q=spectrum(T,j)
        np.testing.assert_allclose(q,np.sort(np.array(prob,float))[::-1],atol=2e-15,rtol=0)
        print(f"{name:9s} H = {H(q):.10f}, list {q}")
    lam=spectrum(T,2)
    sigma=sqrt(lam@((-np.log2(lam)-H(lam))**2))
    h2=-log2(sum(x*x for x in z))
    assert h2<H(lam)<H(z)<min(H(ordinary),H(crossed))
    print(f"single H = {H(z):.10f}, collision entropy = {h2:.10f}")
    print(f"standard deviation = {sigma:.10f}, coefficient at 90 percent = {sigma*NormalDist().inv_cdf(.9):.10f}")
    certify("spatial",spatial,Q(4,100),Q(418,1000),Q(1,1000))
    certify("single",z,-Q(8,100),Q(425,1000),Q(15,10000))
    for name,prob in [("ordinary",ordinary),("crossed",crossed)]:
        certify(name,prob,-Q(1,10),Q(6,10),Q(1,100))
    # At n=10000 and beyond, after dividing by 2**(-n/1000),
    # these terms decrease. Replace sqrt(3) by 2 for this check.
    assert 3*Q(1,2**5)+2*Q(1,2**90)+2*Q(1,2**1810)+2*Q(1,2**25)<1
    print("Uniform advantage at n=10000 is at most 1/1024 in squared fidelity.")
