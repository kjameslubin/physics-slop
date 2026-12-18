"""Polynomial arrays use ascending powers of h. All LP constants are rational."""
from math import isqrt
from actions import TOL, field, start
from lp import F, LP

def add(*args):
    return [sum(p[i] for p in args if i < len(p)) for i in range(max(map(len,args)))]
def mul(*args):
    a = [F(1)]
    for p in args:
        if not isinstance(p, list):
            p = [p]
        r = [F(0)]*(len(a)+len(p)-1)
        for i,c in enumerate(a):
            if c:
                for j,d in enumerate(p):
                    if d:
                        r[i+j] += c*d
        a = r
    return a
def der(a):
    return [i*a[i] for i in range(1,len(a))] or [F(0)]

z = [F(1,2)]*2
zz = mul(z,z)
B = add([F(6,5)],mul(F(1,2),z))
S = add([1],mul(-1,zz),mul(z,B,B))
T = add(mul(add([1],mul(-1,zz)),add(B,z)),mul(2,zz,B))
def L(p):
    return add(mul(add([1],mul(-3,zz)),p),mul(4,z,add([1],mul(-1,zz)),der(p)))

def residual(p,g=1):
    return add(mul(g,S,der(T)),mul(-g,T,der(S)),mul(S,S,der(L(p))))

def basis(n):
    # eliminate h^0..h^(n-1) in Lp + T/S - omega.
    a = add([1],mul(-3,zz))
    b = mul(4,z,add([1],mul(-1,zz)))
    ts = []
    for i in range(n):
        ti=T[i] if i<len(T) else 0
        ts.append((ti-sum(S[j]*ts[i-j] for j in range(1,min(len(S),i+1))))/S[0])
    def solve(u0,omega,unit):
        p = [F(u0)]
        for i in range(n):
            f=(omega if i==0 else 0)-unit*ts[i]
            f-=sum((a[j]+b[j+1]*(i-j))*p[i-j] for j in range(min(i+1,len(a))))
            p.append(f/(b[0]*(i+1)))
        return p
    return [solve(0,0,1),solve(1,0,0),solve(0,1,0)]

def angular(n,lp):
    names=lp.variables('u',2)
    base=basis(n)
    R=[residual(p,int(i==0)) for i,p in enumerate(base)]
    for row in zip(*R):
        if any(row):
            lp.bound(names,row[1:],row[0],F(1,2**146))
    return names, base

K, DEG = 180, 132
SCALE = 2**208
RHO = F(isqrt(2*SCALE**2),SCALE)
D0 = [F(isqrt(isqrt(SCALE**4//(2*p*p))),SCALE) for p in (1,2)]
SERIES = [F(1)]
for i in range(1,K+1):
    SERIES.append(-SERIES[-1]*F(4*i-3,4*i))

def ev(p,x):
    v=0
    for c in reversed(p):
        v=v*x+c
    return v

def phase_lp(mix):
    lp=LP()
    keys,base=angular(DEG,lp)
    # W(t) odd in the physical cross term. Bound every coefficient except
    # the last of A = 1+(1+t^2)W'(t), and bound the last by 2.
    w=lp.variables('w',13)
    for i in range(14):
        lp.bound(w,[(2*j+1)*int(i in (j,j+1)) for j in range(13)],
                 int(i==0),F(1,2**154) if i<13 else 2)

    # Actual center rows of the extra physical Markov box. h=-1 there.
    Qdot,_,Sdot,_=field(start(mix),mix)
    f0=[ev(v,-1) for v in base]
    for k in (1,2):
        t1=RHO*D0[0]**3
        t2=k*2*RHO*D0[1]**3
        dQ,dS=((4*t1+3*t2)/5,(-3*t1+4*t2)/5) if mix else (t1,t2)
        lp.bound(keys,[0,0],0,F(1,2))  # u(0)
        for i,c in enumerate((dQ,0,dS,0)):
            lp.bound(keys+w[:1],[c*f0[1],c*f0[2],F(int(i==2*k-2),1024)],
                     c*f0[0],F(1,2))
        sq=(RHO*D0[0]**2)**2 * (2*RHO*D0[1]**2)**(2*k)
        factor=sq**2*2*Qdot*Sdot/1024
        lp.bound(w[:1],[factor],factor,TOL/8)
    sol=lp.solve()
    assert sol is not None
    p=add(base[0],*(mul(sol[name],b) for name,b in zip(keys,base[1:])))
    t=[F(0)]*26
    t[1::2]=[sol[key] for key in w]
    return (len(lp.names),len(lp.rows)),p,t

def norm(p):
    return sum(map(abs,p))

def check_phase(p,t):
    # Global rational bounds, including the normalization errors (see README).
    a=F(1,2**165)
    assert 0<1-RHO**2/2 < a/2**30
    for j,d in enumerate(D0,1):
        assert 0<1-2*j*j*d**4<a/2**30
    assert F(1,2**K) * 20000 < a
    assert norm(p)<F(3,100) and norm(der(p))<F(1,10) and norm(der(der(p)))<1
    # Rational mesh in normalized h, with Lipschitz remainder.
    l=L(p)
    maxL=max(abs(ev(l,F(i,32))) for i in range(-32,33))
    assert maxL+norm(der(l))/64+100*a < F(3,100)
    g=residual(p)
    assert max(map(abs,g))<=F(1,2**146)
    x2=20*(2*norm(g)+10000*a)
    A=add([1],mul([1,0,1],der(t)))
    assert max(map(abs,A[:-1]))<=F(1,2**154) and abs(A[-1])<=2
    def weighted(v):
        return sum(abs(c)*F(1,64)**i for i,c in enumerate(v))
    assert weighted(t)<F(1,50) and weighted(der(t))<2
    cross=2*weighted(A)+weighted(der(A))
    cleared=28**2*(3*x2+cross)
    assert cleared<TOL/8
    return cleared,3*x2+cross
