"""Check the exact spectrum construction on small registers with NumPy."""
from itertools import product
import numpy as np

rng=np.random.default_rng(739120)
I=np.eye(2)
X=I[::-1]
Y=np.array([[0,-1j],[1j,0]])
Z=np.diag([1.,-1.])
pauli=[I,X,Y,Z]
def matrix(U,j):
    d=int(round(np.sqrt(U.shape[0])))
    col=[i for i in (1,2,3) if i!=j]
    return U.reshape([d]*4).transpose([0,j]+col).reshape(d*d,d*d)
def spec(U,j):
    return np.linalg.svd(matrix(U,j),compute_uv=False)**2
def equal(a,b):
    np.testing.assert_allclose(a,b,atol=5e-10,rtol=5e-11)
def unitary(U):
    equal(U.conj().T@U,np.eye(len(U)))
    return U
def swap(U):
    d=round(np.sqrt(len(U)))
    return U.reshape(d,d,d,d).swapaxes(2,3).reshape(d*d,d*d)
def labels(d):
    # P over the direct product of copies of F4, F3 and F5.
    def times(x,d):
        if d==1: return 0
        if d%4==0: return [0,2,3,1][x%4]+4*times(x//4,d//4)
        if d%3==0: return (2*x)%3+3*times(x//3,d//3)
        assert d%5==0
        return (2*x)%5+5*times(x//5,d//5)
    def add(x,y,d):
        if d==1: return 0
        if d%4==0: return (x%4 ^ y%4)+4*add(x//4,y//4,d//4)
        if d%3==0: return (x+y)%3+3*add(x//3,y//3,d//3)
        return (x+y)%5+5*add(x//5,y//5,d//5)
    L=[(add(i,j,d),add(i,times(j,d),d),i,j) for i,j in product(range(d),repeat=2)]
    for a in range(4):
        for b in range(a): assert len({(l[a],l[b]) for l in L})==d*d
    return L
def perfect(d):
    P=np.zeros([d]*4)
    for a,b,c,e in labels(d): P[a,b,c,e]=1
    return P.reshape(d*d,d*d)
def tangent(d,t):
    P=perfect(d)
    m=d*d
    Pc=matrix(P,3)
    def J(H): return matrix(H@P,3)@Pc.T
    # Inverse J from entry indices.
    idx=J(np.arange(m*m).reshape(m,m)).astype(int)
    def Ji(K): return K.ravel()[np.argsort(idx.ravel())].reshape(m,m)
    def T(H): return Ji(J(H).T)
    raw=rng.normal(size=(m,m))/np.sqrt(m)
    A=(raw+raw.T)/2
    H=(A+T(A))/2
    equal(H,H.T)
    equal(T(raw.T),T(raw).T)
    equal(J(H),J(H).T)
    w,V=np.linalg.eigh(H)
    U=(V*np.exp(1j*t*w))@V.T@P
    vh=(V*np.exp(.5j*t*w))@V.T@P
    delta=max(abs(spec(U,3)-1))
    smaller=max(abs(spec(vh,3)-1))
    assert 3.8<delta/smaller<4.2
    print(f"d={d} crossed deviation ratio at t and t/2 {delta/smaller:.8f}")
    return unitary(U)
def twin(row):
    # Order is [1+xy-xz-yz, 1+xy+xz+yz, 1-xy+xz-yz, 1-xy-xz+yz]
    a,b,c,e=row
    yz=(b+e)/2-1
    xz=(b+c)/2-1
    xy=(b+a)/2-1
    x,y,z=np.sqrt([xy*xz/yz,xy*yz/xz,xz*yz/xy])
    ang=np.arcsin([x,y,z])/2
    def pair(B,C):
        U=np.eye(16)
        for v,L,R in zip(ang,B,C):
            U=U@(np.cos(v)*np.eye(16)+1j*np.sin(v)*np.kron(L,R))
        return U
    A=[np.kron(p,I) for p in pauli[1:]]
    B=[np.kron(Z,I),np.kron(I,Z),np.kron(Z,Z)]
    C=[B[0],B[1],-B[2]]
    G=pair(A,A)
    D=pair(B,C)
    equal(spec(G,3),np.sort(np.repeat(row,4))[::-1])
    equal(spec(D,3),np.ones(16))
    return G,D
def pack(rows,k):
    R=np.zeros((2,k,4,k,4,k,4,k,4),complex)
    for j,row in enumerate(rows):
        a,b=divmod(j,k)
        R[:,a,:,b,:,a,:,b,:]=np.array(twin(row)).reshape(2,4,4,4,4)
    A,B=R.reshape(2,16*k*k,16*k*k)
    equal(spec(A,2),spec(B,2))
    assert np.linalg.matrix_rank(matrix(A,2),tol=1e-9)<=4*k
    return unitary(A),unitary(B)
def correction(lam,d,j):
    assert max(abs(lam-1))<.01
    plus=list(lam[lam>=1])
    minus=list(lam[lam<1])
    r=1.36
    rows=[[],[]]
    while plus or minus:
        a=minus.pop() if (r>=1.36 and minus) or not plus else plus.pop()
        h=4-a-r-.76
        rows[0].append([a,r,.76,h])
        r+=a-1
        rows[1].append([1.,r,.76,h])
        assert abs(r-1.36)<.010001
    equal(r,1.36)
    Xs=[]; Ys=[]
    k=d//4
    for i in range(16):
        (C,D),(E,F)=[pack(row[i*k*k:(i+1)*k*k],k) for row in rows]
        L=[E,D]; R=[C,F]
        if j==2: L,R=[swap(u) for u in L],[swap(u) for u in R]
        Xs.extend(L); Ys.extend(R)
    return Xs,Ys
def tensor(U,V):
    a,b=round(np.sqrt(len(U))),round(np.sqrt(len(V)))
    return np.kron(U,V).reshape([a,a,b,b]*2).transpose(0,2,1,3,4,6,5,7).reshape((a*b)**2,-1)
def phase(h):
    return np.diag(np.exp((2j*np.pi/h)*np.outer(range(h),range(h))).ravel())
def base(d,h):
    assert round(np.sqrt(h))**2==h
    M=tensor(swap(np.eye(h)),np.eye(d*d//h))
    F=tensor(phase(h),np.eye((d//h)**2))
    G=tensor(swap(phase(h)),perfect(d//h))
    for U,r in [(M,(h,d*d//h)),(F,(h,d*d)),(G,(d*d,d*d//h))]:
        unitary(U)
        for j,k in enumerate(r,2): equal(spec(U,j),np.r_[np.full(k,d*d/k),np.zeros(d*d-k)])
    return M,F,G
def construction(d,h):
    U=tangent(d,.001)
    M,F,G=base(d,h)
    L=[U,M]*4; R=[F,G]*4
    for j in (2,3):
        A,B=correction(spec(U,j),d,j)
        L+=A; R+=B
    assert len(L)==len(R)==72
    for j in (1,2,3):
        a,b=[np.sort(np.concatenate([spec(x,j) for x in gates])) for gates in [L,R]]
        equal(a,b)
        print(f"d={d}, h={h}, cut {j}, {len(a)} squared values, max absolute gap {max(abs(a-b)):.2e}")
    if h==d: assert max(min(np.linalg.matrix_rank(matrix(x,j),tol=1e-9) for j in (2,3)) for x in R)<=d
if __name__=='__main__':
    for q in [12,20]:
        labels(q)
        print(f"{q*q} control words: all six projections bijective")
    construction(4,4)
    construction(16,16)
    construction(16,4)
    print("All spectrum, unitarity, control and rank checks passed.")
