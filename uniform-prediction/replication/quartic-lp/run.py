"""Reproduce the two 4-D feasibility witnesses and the coupled rejections."""
import sys
from fractions import Fraction as F
from math import comb
from subprocess import check_output
from actions import cells, fit, tilt, angle_grid, MON, noise, start, TOL, GAP, UNIT
from shape import K, DEG, phase_lp, check_phase
from recover import recover, reference, TIME, EPS, D

def box(first,second,mix):
    """Closed physical bounding box of a native product cell, in rational endpoints."""
    def cell(i):
        return F(i,32),F(i+1,32)
    q,p,s,r=map(cell,(*first,*second))
    if not mix:
        return q,p,s,r
    def rotate(a,b):
        return ((4*a[0]+3*b[0])/5,(4*a[1]+3*b[1])/5),((-3*a[1]+4*b[0])/5,(-3*a[0]+4*b[1])/5)
    q,s=rotate(q,s)
    p,r=rotate(p,r)
    prod=[a*b for a in q for b in s]
    square=[z*z for z in s]
    if s[0]<=0<=s[1]:
        square.append(F(0))
    return q,(p[0]+min(square)/32,p[1]+max(square)/32),s,(r[0]+min(prod)/16,r[1]+max(prod)/16)

def domain(mix):
    yield tuple((x-UNIT,x+UNIT) for x in start(mix))
    b=list(cells(2))
    for a in cells(1):
        for c in b:
            yield box(a,c,mix)

def cover():
    # Uniform width and displacement proof valid for ALL boxes. No sampling.
    counts=[]
    for j in (1,2):
        a=list(cells(j))
        counts.append(len(a))
        assert all(-[39,54][j-1]<=i<[39,54][j-1] and -32*j-1<=k<32*j+1 for i,k in a)
    m=F(7,5)  # maximum row sum of the rotation or its inverse
    assert (4*54+3*39)/F(5*32)<F(11,5)
    assert (4*65+3*33)/F(5*32)+F(11,5)**2/16<3
    dq=m*m/32
    dp=m*(m/32+2*F(11,5)/8*m/32)
    for j in (1,2):
        q0,p0=[F(6,5),F(17,10)][j-1],j*F(101,100)
        assert q0**4>=2*j*j*(1+GAP) and p0*p0>=j*j*(1+GAP)
        assert q0+dq<2 and p0+dp<3
        radius=GAP+(2*(q0+dq)**3*dq+2*(p0+dp)*dp)/(j*j)
        assert radius<F(1,2)
    # Boundary must lie outside the open band. Invert [[1,1],[1,2]].
    assert GAP/3>TIME*TOL
    return counts[0]*counts[1]+1

def main():
    if not __debug__:
        sys.exit("Run without -O. Verification requires assertions.")
    print(check_output(['z3','-version'],text=True).strip(),flush=True)
    boxes=cover()
    deg=(2*DEG+3)*(4*K+1)
    ell=deg+4*(9*(4*K+1)+2)+4
    divisions=16*ell**2
    assert divisions%16==0
    print(f't={TIME}, m=40, delta={float(TOL):.8g}, eps={EPS:.8g}')
    print(f'dense degree-{deg} 4-polynomial column count (implicit): {4*comb(deg+4,4)}')
    print(f'{boxes} boxes, degree u <= {deg}, ell={ell}, subdivisions={divisions}')
    print(f'{boxes*(divisions+1)**4} grid points, {48*boxes*(divisions+1)**4} signed inequalities (with repetitions)')
    print(f'boundary gap >= {GAP/3} > {TIME*TOL}, S>=0.99^3')
    for mix in (False,True):
        print('\n'+('MIXED' if mix else 'NATIVE'),flush=True)
        vs=[]
        for k in (1,2):
            act,v,_=fit(mix,k,0)
            assert v and all(c+e==0 for c,e in zip(v,noise(k)))
            # Global |v| and each coordinate derivative on |Z_i|<=3.
            assert sum(abs(c)*3**len(a) for a,c in zip(MON,v))<F(1,2)
            assert sum(abs(c)*len(a)*3**(len(a)-1) for a,c in zip(MON,v))<F(1,2)
            vs.append(v)
        sz,p,w=phase_lp(mix)
        clear,accel=check_phase(p,w)
        bs=[]
        assert clear+28**2*TOL/2**14<TOL/8
        for k in (1,2):
            ang,b,_=angle_grid(mix,k,w[1])
            assert b==[w[1]*c for c in tilt(k)]
            bs.append(b)
        # Euler derivative and Lie derivative control all four components.
        assert 3*F(3,100)*2+F(1,50)<F(1,2)
        assert (F(9,100)*2+F(3,10)*F(12,100)*F(3,2)+F(8,1024))<F(1,2)
        print(f'action LP 2 x {act}, phase shape LP {sz}, physical phase LP 2 x {ang}, total {2*(act[0]+ang[0])+sz[0]} vars / {2*(act[1]+ang[1])+sz[1]} rows')
        print(f'X(I)=0, cleared <= {float(clear):.8g}, X^2(theta) <= {float(accel):.8g}, sufficient delta <= {float(8*clear):.8g}')
        first,second=list(cells(1)),list(cells(2))
        nodes=[]
        for j in range(16):
            rect=box(first[(j*89)%len(first)],second[(j*157)%len(second)],mix)
            nodes.append(tuple(r[(j>>i)&1] for i,r in enumerate(rect)))
        z,gap,it=recover(mix,p,w,vs,bs,nodes)
        truth=reference(mix)
        err=max(abs(a-b) for a,b in zip(z,truth))
        print('predicted',', '.join(f'{x:.43f}' for x in z))
        print('reference',', '.join(f'{x:.43f}' for x in truth))
        print(f'Newton steps {it}, J0 residual {gap:.8E}, physical error {err:.8E}')
        assert 12000*EPS<D(2)**-41 and err<D(2)**-40
        size,v,lower=fit(mix,1,F(1,10))
        assert v is None
        print(f'coupling 1/10: UNSAT in first action LP {size}, unavoidable max residual >= {float(lower):.8g} vs {float(TOL/2):.8g}')
        print('exact lower bound',lower)
    print('\nPASS')
if __name__=='__main__':
    main()
