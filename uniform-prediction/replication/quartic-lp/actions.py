"""Physical grid, canonical maps, Lie derivatives and degree-two LP columns."""
from itertools import combinations_with_replacement
from lp import F, LP

GAP = F(1,256)
TOL = F(1,2**120)
UNIT = F(1,64)
MON = [(i,) for i in range(4)] + list(combinations_with_replacement(range(4),2))

def rot(x,y):
    return ((4*x+3*y)/5,(-3*x+4*y)/5)

def push(x,mix):
    if not mix:
        return x
    a,b,c,d=x
    q,s=rot(a,c)
    p,r=rot(b,d)
    return (q,p+s*s/32,s,r+q*s/16)

def pull(x,mix):
    if not mix:
        return x
    q,p,s,r=x
    p,r=p-s*s/32,r-q*s/16
    a,c=rot(q,-s)
    b,d=rot(p,-r)
    return (a,b,-c,-d)

def field(x,mix,coupling=0):
    a,b,c,d=pull(x,mix)
    f=(b,-a**3-2*coupling*a*c*c,d,-c**3-2*coupling*c*a*a)
    if not mix:
        return f
    q,_,s,_=x
    h,k=rot(f[0],f[2])
    g,l=rot(f[1],f[3])
    return (h,g+s*k/16,k,l+(q*k+s*h)/16)

def start(mix):
    return push(tuple(map(F,(0,1,0,2))),mix)

def grid(mix):
    for i in range(17):
        off=[UNIT*(((i*a + i**b + i**2*c) % 17)-8)/8 for a,b,c in ((3,0,7),(6,3,1),(9,4,2),(8,5,5))]
        yield tuple(a+b for a,b in zip(start(mix),off))

def cells(p):
    # All signed native 1/32-cells meeting the thick band.
    for i in range(-64,64):
        for j in range(-96,96):
            lo,hi=sorted((abs(i),abs(i+1)))
            l,h=sorted((abs(j),abs(j+1)))
            k=2*p*p*32**4
            if (lo**4+2048*l*l)*256 <= k*257 and (hi**4+2048*h*h)*256 >= k*255:
                yield (i,j)

def energies(x,mix):
    q,p,s,r=pull(x,mix)
    return ((q**4+2*p*p)/2,(s**4+2*r*r)/8)

def cols(x,dx=None):
    if dx is None:
        return list(x)+[x[i]*x[j] for i,j in MON[4:]]
    return list(dx)+[x[i]*dx[j]+x[j]*dx[i] for i,j in MON[4:]]

def dot(a,b):
    return sum(x*y for x,y in zip(a,b,strict=True))

def noise(k):
    return [F((7*i+3*k)%11-5,4096) for i in range(len(MON))]

def independent(rows):
    """Select 14 independent grid rows. Return their exact inverse."""
    basis={}
    picks=[]
    for j,(r,_) in enumerate(rows):
        a=r+[F(i==len(picks)) for i in range(len(MON))]
        for i,p in basis.items():
            if a[i]:
                a=[x-a[i]*y for x,y in zip(a,p)]
        pivot=next((i for i,x in enumerate(a[:len(MON)]) if x),None)
        if pivot is None:
            continue
        picks.append(j)
        b=[x/a[pivot] for x in a]
        for i,p in basis.items():
            basis[i]=[x-p[pivot]*y for x,y in zip(p,b)]
        basis[pivot]=b
        if len(picks)==len(MON):
            return picks,[basis[i][len(MON):] for i in range(len(MON))]
    raise ValueError("insufficient rank")

def accel(x,mix):
    # Df f for the integrable field, including the shear's second derivative.
    a,b,c,d=pull(x,mix)
    if not mix:
        return (-a**3,-3*a*a*b,-c**3,-3*c*c*d)
    q,_,s,_=x
    h,_,k,_=field(x,mix)
    h2,k2=rot(-a**3,-c**3)
    g,l=rot(-3*a*a*b,-3*c*c*d)
    return (h2,g+(k*k+s*k2)/16,k2,l+(q*k2+2*h*k+s*h2)/16)

def curvature(x,mix):
    f=field(x,mix)
    return [b+(2*f[a[0]]*f[a[1]] if len(a)==2 else 0)
            for a,b in zip(MON,cols(x,accel(x,mix)))]

def tilt(k):
    return [F(int(m in ((0,2),(2*k-2,))),1024) for m in MON]

def fit(mix,k,coupling):
    rows=[]
    for x in grid(mix):
        f=field(x,mix,coupling)
        q,p,s,r=pull(x,mix)
        drift=-coupling*(4*p*q*s*s+k*r*s*q*q)
        row=cols(x,f)
        rows.append((row,dot(noise(k),row)+drift))
    return grid_lp(mix,rows,TOL/2,F(1,2))

def angle_grid(mix,k,w1):
    # Free physical quadratic part B of W(H), including all four-variable
    # columns. Reserve a margin for the high-order terms certified separately.
    rows=[]
    for x in grid(mix):
        row=curvature(x,mix)
        f=field(x,mix)
        a=accel(x,mix)
        x2h=(a[0]*x[2]+2*f[0]*f[2]+x[0]*a[2]+a[2*k-2])/1024
        rows.append((row,-w1*x2h))
    return grid_lp(mix,rows,TOL/2**14,F(1,32))

def grid_lp(mix,rows,tol,limit):
    lp=LP()
    names=lp.variables('v',len(MON))
    pts=list(grid(mix))
    picks,inv=independent(rows)
    offset=[-dot(row,[rows[i][1] for i in picks]) for row in inv]
    # Exact change of LP variables. y = 14 selected grid residuals.
    def change(row,bias=0):
        return [dot(row,c) for c in zip(*inv)],bias+dot(row,offset)
    for i in range(len(MON)):
        lp.bound(names,[int(i==k) for k in range(len(MON))],0,tol)
    extra=next(i for i in range(len(rows)) if i not in picks)
    a,b=change(*rows[extra])
    lp.bound(names,a,b,tol)
    for x in pts:
        lp.bound(names,*change(cols(x)),limit)
        for i in range(4):
            lp.bound(names,*change(cols(x,[int(j==i) for j in range(4)])),limit)
    sol=lp.solve()
    size=(len(names),len(lp.rows))
    if sol is None:
        lower=abs(b)/(1+sum(map(abs,a)))
        assert lower>tol
        return size,None,lower
    v=[c+dot(row,[sol[key] for key in names]) for c,row in zip(offset,inv)]
    assert all(abs(dot(v,row)+b)<=tol for row,b in rows)
    return size,v,None

