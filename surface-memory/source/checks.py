"""Deterministic cross-checks, Python 3.10+. No sampling or project imports.
Recover the example through monomial Hankel systems and polynomial remainders.
Check the oracle identity by direct enumeration on a rotated patch of side 3.
"""
from decimal import Decimal as D, localcontext
from itertools import product
from math import exp, expm1, fsum, log, log10, pi, sqrt

def solve_hankel(m, rhs):
    n = len(rhs)
    A = [m[i:i+n]+[rhs[i]] for i in range(n)]
    for j in range(n):
        # Positive definite moment matrix, so all leading pivots are positive.
        pivot = A[j][j]
        assert pivot > 0
        for k in range(j,n+1):
            A[j][k] /= pivot
        for i in range(n):
            if i == j:
                continue
            f = A[i][j]
            for k in range(j,n+1):
                A[i][k] -= f*A[j][k]
    return [v[-1] for v in A]

def node_poly(m,n):
    return solve_hankel(m,[-x for x in m[n:2*n]])+[D(1)]

def power_integral(k,P,m):
    # The monic polynomial P vanishes on every quadrature node.
    # Reduce x^k modulo P and integrate the low-degree remainder.
    n = len(P)-1
    def mul(a,b):
        c = [D(0)]*(2*n-1)
        for i,s in enumerate(a):
            for j,t in enumerate(b):
                c[i+j] += s*t
        for i in range(2*n-2,n-1,-1):
            for j,p in enumerate(P[:-1]):
                c[i-n+j] -= p*c[i]
        return c[:n]
    one = [D(1)]+[D(0)]*(n-1)
    r,x = one,[D(0)]+one[:-1]
    while k:
        if k%2:
            r = mul(r,x)
        k //= 2
        if k:
            x = mul(x,x)
    return sum(u*v for u,v in zip(r,m))

def verify_patch(d,prec):
    with localcontext() as ctx:
        ctx.prec = prec
        n = (d-1)**2
        def moment(k):
            return (D(16)/(D(16)+k)).sqrt().sqrt()
        m = [moment(k) for k in range(2*n+4)]
        fast = node_poly(m[1:],n+1)
        interior = node_poly([x-y for x,y in zip(m,m[1:])],n)
        endpoint = [x-y for x,y in zip([D(0)]+interior,interior+[D(0)])]
        assert endpoint[-1] == 1
        w = 1/sum(solve_hankel(m,[D(1)]*(n+1)))
        assert 0 < w < 1
        result = [w]
        err = D(0)
        show = {36,900,10000,40000}
        for k in sorted(set(range(2*n+3)) | show):
            a = moment(k)
            b = a-moment(k+1)+power_integral(k,fast,m[1:])
            c = power_integral(k,endpoint,m)
            if k <= 2*n:
                err = max(err,abs(b-a),abs(c-a))
            if k == 2*n+1:
                assert c > a and abs(b-a)<D('1e-85')
            if k == 2*n+2:
                assert b < a < c
            if k in show:
                assert 0 < b <= a+D('1e-85') and a <= c+D('1e-85') and c >= w-D('1e-85')
                result.extend([a,b,c])
        assert err < D('1e-85')
        print(f'D={d} digits={prec} w={w:.16f} max residual k=0..{2*n} {err:.3E}')
        return result

def certificate_scale():
    a,ell = .5,4
    A = sqrt(2*log(9))
    row = 4.
    for j in range(300):
        r = 2.**j
        row += 64*r*(1+(r/ell)**2)**(-a/2)
        V = min(1,row/r)
        A += 2*sqrt(V*log(r+1))
    t = 2*(A+1)
    print('A after 300 terms %.9f, log10 Mills upper estimate of cutoff %.3f' %
          (A,-t*t/log(10)-2*log10(t*sqrt(2*pi))))

def one_round(g):
    # Manually list the four X checks. Keys are syndrome and logical parity.
    rates = [-.5*expm1(-.08*exp(.9*x)) for x in g]
    checks = [(0,1,3,4),(2,5),(3,6),(4,5,7,8)]
    q = [[0.,0.] for _ in range(16)]
    for e in product(range(2),repeat=9):
        y = sum((sum(e[i] for i in check)%2)<<j for j,check in enumerate(checks))
        weight=1.
        for p,z in zip(rates,e):
            weight *= p if z else 1-p
        q[y][sum(e[:3])%2] += weight
    assert abs(fsum(map(sum,q))-1)<1e-13
    return q

def verify_parity():
    # Fixed conditioning values are sufficient to test the oracle formula.
    # The discrete mixtures here only check the algebra, not a Gaussian limit.
    q = [one_round([2.,-2.,-2.,-2.,-2.,-2.,-2.,-2.,-2.]),
         one_round([-3.,-3.,-3.,2.1,-3.,-3.,2.1,-3.,-3.])]
    risk = [fsum(map(min,probs)) for probs in q]
    for tag in ('frozen','fresh','persistent'):
        tables = {}
        for states in product(range(2),repeat=3):
            weight = .5
            prob_same = dict(frozen=1.,fresh=.5,persistent=.86)[tag]
            for i,j in zip(states,states[1:]):
                weight *= prob_same if i==j else 1-prob_same
            if weight:
                tables[states]=weight
        oracle=hidden=formula=0.
        for states,w in tables.items():
            x=1.
            for state in states:
                x *= 1-2*risk[state]
            formula += w*(1-x)/2
        for ys in product(range(16),repeat=3):
            joint=[0.,0.]
            for states,w in tables.items():
                row=[0.,0.]
                for bits in product(range(2),repeat=3):
                    mass=w
                    for state,y,bit in zip(states,ys,bits):
                        mass*=q[state][y][bit]
                    row[sum(bits)%2]+=mass
                oracle+=min(row)
                joint[0]+=row[0]
                joint[1]+=row[1]
            hidden+=min(joint)
        assert abs(oracle-formula)<1e-12 and hidden>oracle+1e-6
        print(f'{tag} oracle={oracle:.12f} product={formula:.12f} hidden={hidden:.12f}')

if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable assertions')
    verify_patch(2,180)
    r1=verify_patch(7,250)
    r2=verify_patch(7,330)
    assert max(abs(x-y) for x,y in zip(r1,r2))<D('1e-85')
    for j,r in enumerate([6,30,100,200]):
        print(r,*[f'{v:.12f}' for v in r2[1+3*j:4+3*j]])
    certificate_scale()
    verify_parity()
    print('All deterministic cross-checks passed.')
