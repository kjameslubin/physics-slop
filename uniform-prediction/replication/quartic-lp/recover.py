"""Advance at t=2^30, invert the four physical equations, then check independently."""
from decimal import Decimal as D, getcontext
from pathlib import Path
import sys
from actions import accel, cols, dot, energies, field, noise, pull, push, start
from shape import D0, RHO, SERIES, ev

getcontext().prec=100
TIME=2**30
EPS=D(2)**-58

def dec(x):
    return D(x.numerator)/D(x.denominator)

def cmul(a,b):
    return a[0]*b[0]-a[1]*b[1], a[0]*b[1]+a[1]*b[0]

def conj(a):
    return a[0],-a[1]

def expi(x,degree=60):
    n=0
    while abs(x)>1:
        x/=2
        n+=1
    a,b=D(1),D(0)
    for j in range(degree,0,-1):
        a,b=1-b*x/j,a*x/j
    for _ in range(n):
        a,b=cmul((a,b),(a,b))
    return (a,b)

def linear(a,b):
    a=[row+[v] for row,v in zip(a,b)]
    for k in range(4):
        j=max(range(k,4),key=lambda i:abs(a[i][k]))
        a[k],a[j]=a[j],a[k]
        a[k]=[x/a[k][k] for x in a[k]]
        for i in range(4):
            if i!=k:
                a[i]=[x-a[i][k]*y for x,y in zip(a[i],a[k])]
    return [r[-1] for r in a]

def recover(mix,p,w,vs,bs,nodes):
    # Decimal conversion for evaluation only. The LP and residual bounds are rational.
    p,w,ds,series=[list(map(dec,v)) for v in (p,w,D0,SERIES)]
    rho=dec(RHO)
    v=[[dec(x) for x in a] for a in vs]
    poly=[[dec(x) for x in a] for a in bs]
    w[1]=D(0) # low-order part comes from the physical grid solve
    c=[[dec(x) for x in noise(k)] for k in (1,2)]
    def chart(z,degree=60):
        q,r,s,l=pull(z,mix)
        es=energies(z,mix)
        Q,_,S,_=z
        ab=[]
        u=[]
        for x,y,d,e in zip((q,s),(r,l),ds,es):
            scale=d*ev(series,e-1)
            x,y=x*scale,y*rho*scale**2
            ab.append((y,x*(D('1.2')+x*x/2)))
            u.append(x*y*ev(p,2*x*x-1))
        out=[]
        for i,k in enumerate((1,2)):
            h=(Q*S+z[2*i])/1024
            pair=cmul(cmul(ab[0],ab[1]),(1,h))
            if k==2:
                pair=cmul(pair,ab[1])
            size=(pair[0]**2+pair[1]**2).sqrt()
            ang=cmul((pair[0]/size,pair[1]/size),expi(u[0]+k*u[1]+dot(poly[i],cols(z))+ev(w,h),degree))
            action=es[0]+k*es[1]+dot(c[i],cols(z))+dot(v[i],cols(z))
            out.append((*ang,action))
        return out

    # Independent spot checks of the 4-D Lie derivatives. Evaluate the chart
    # along the second-order time jet, without the univariate reduction.
    observed=D(0)
    for point in nodes:
        z=tuple(map(dec,point))
        f=field(z,mix)
        a=accel(z,mix)
        dt=D("1e-25")
        def jet(h):
            return chart(tuple(x+h*(y+h*r/2) for x,y,r in zip(z,f,a)))
        for left,mid,right in zip(jet(-dt),chart(z),jet(dt)):
            assert abs((right[2]-left[2])/(2*dt))<D("1e-42")
            dd=[(l-2*m+r)/dt**2 for l,m,r in zip(left,mid,right)]
            observed=max(observed,abs(mid[0]*dd[1]-mid[1]*dd[0]))
    assert observed<D("3.18e-42")
    print(f"{len(nodes)} physical grid checks, max numerical |X^2(theta)| {observed:.6E}")
    z0=tuple(map(dec,start(mix)))
    initial=chart(z0)
    # At the specified origin x=0, Xx=p*d and Xy=0. Compute N/S + Xu.
    vel=field(z0,mix)
    speed=[D('1.2')/(rho*d)+ev(p,-1)*rho*j*j*d**3 for j,d in enumerate(ds,1)]
    target=[]
    for i,k in enumerate((1,2)):
        rate=speed[0]+k*speed[1]+vel[2*i]/1024+dot(poly[i],cols(z0,vel))
        pair=cmul(initial[i][:2],expi(TIME*rate))
        target.append((*pair,initial[i][2]))

    # Undo the integer winding only for a starting guess. Solve in physical coordinates.
    a,b=target[0][:2],target[1][:2]
    v1=cmul(cmul(a,a),conj(b))
    v2=cmul(b,conj(a))
    z=push((v1[1]/ds[0],v1[0],v2[1]/ds[1],2*v2[0]),mix)
    def equations(z):
        return [x for (a,b,c),(r,s,t) in zip(chart(z),target)
                for x in (b*r-a*s,c-t)]
    for it in range(16):
        err=equations(z)
        if max(map(abs,err))<D('1e-65'):
            break
        step=D('1e-36')
        jac=[]
        for i in range(4):
            zz=list(z)
            zz[i]+=step
            jac.append([(x-y)/step for x,y in zip(equations(zz),err)])
        dz=linear(list(map(list,zip(*jac))),err)
        z=tuple(x-y for x,y in zip(z,dz))
    # Section 3 uses the full pair, including the sign of the real component.
    z=tuple(x.quantize(D('1e-55')) for x in z)
    gap=max(abs(x-y) for r,t in zip(chart(z,16),target) for x,y in zip(r,t))
    assert gap<3*EPS and max(abs(e-1) for e in energies(z,mix))<D(1)/256
    return z,gap,it

def reference(mix):
    # The only path that imports the period and ODE code.
    sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
    import check_uniform as ref
    getcontext().prec=100
    period=ref.integral_period()
    state=[]
    for p in (1,2):
        amp=D(2*p*p).sqrt().sqrt()
        phase=TIME*amp
        s=phase-(phase/period).to_integral_value()*period
        q,r=ref.advance((D(0),D(1)/D(2).sqrt()),s)
        state.extend([amp*q,amp*amp*r])
    return push(tuple(state),mix)
