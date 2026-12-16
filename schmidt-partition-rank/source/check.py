"""Small numerical and exact checks for the four-register note. NumPy only."""
from fractions import Fraction as Q
from itertools import product, combinations
from math import log2, sqrt, pi
import numpy as np

rng=np.random.default_rng(83951)
def random(shape):
    return rng.normal(size=shape)+1j*rng.normal(size=shape)

def haar(n):
    u,r=np.linalg.qr(random((n,n)))
    return u*(np.diag(r)/abs(np.diag(r)))

def spectrum(t,rows):
    cols=tuple(j for j in range(t.ndim) if j not in rows)
    mat=t.transpose(tuple(rows)+cols).reshape(int(np.prod([t.shape[i] for i in rows])),-1)
    return np.linalg.svd(mat,compute_uv=False)**2

def flat(t,rows,k):
    a=spectrum(t,rows)
    np.testing.assert_allclose(a[:k],1/k,atol=1e-13,rtol=1e-12)
    np.testing.assert_allclose(a[k:],0,atol=1e-13)

def bell(q):
    for a,b in product(range(q),repeat=2):
        v=np.zeros((q,q),complex)
        for i in range(q):
            v[i,(i+a)%q]=np.exp(2j*np.pi*b*i/q)/sqrt(q)
        yield v.ravel()

def grid(q):
    # AB, AC, BD, CD bundles. Each vertex has two independent indices.
    t=np.zeros((q*q,)*4)
    for x,y,z,w in product(range(q),repeat=4):
        t[x*q+y,x*q+z,y*q+w,z*q+w]=1/q**2
    for i,rank in zip([1,2,3],[q*q,q*q,q**4]):
        flat(t,(0,i),rank)
    basis=np.stack(list(bell(q)))
    np.testing.assert_allclose(basis@basis.conj().T,np.eye(q*q),atol=1.e-13)
    for v in basis:
        y=np.tensordot(t,v.conj(),axes=1)
        assert abs(np.linalg.norm(y)-1/q)<1e-12
        for i in range(3):
            flat(q*y,(i,),q*q)
    print("grid bundle dimension",q,": all",q*q,"outcomes and three cuts verified")

def permutation(n,m):
    # Exchange the first m positions from each half.
    d=1<<n
    t=np.zeros((d,)*4)
    for i,j in product(range(d),repeat=2):
        diff=(i^j)&((1<<m)-1)
        t[i^diff,j^diff,i,j]=1/d
    for k,rank in enumerate((d*d,4**m,4**(n-m)),1):
        flat(t,(0,k),rank)
    # In D, swap min(m,n-m) pairs and measure leftover legs separately.
    # Verify the needed equality instead via local Pauli measurements and
    # Bell contractions on an explicit grouping of D's bits.
    small=min(m,n-m)
    t=t.reshape((d,d,d,2**(n-m-small),2**small,2**(m-small),2**small))
    for a,b,v in product(range(t.shape[3]),range(t.shape[5]),bell(2**small)):
        y=np.einsum('ijkxy,xy->ijk',t[:,:,:,a,:,b,:],v.reshape((2**small,)*2).conj())
        y=y/np.linalg.norm(y)
        # Output B retains all its wires to A'. Output A retains its wires
        # to A'. Measurement created one further bundle between A and B.
        for i,rank in enumerate((2**(n-m+small),2**(m+small),d)):
            flat(y,(i,),rank)

def gate_spectra():
    for d in (2,3,4,5):
        z=np.exp(2j*np.pi/d)
        phase=z**np.outer(np.arange(d),np.arange(d))
        t=np.diag(phase.ravel()).reshape((d,)*4)/d
        for i,rank in zip((1,2,3),(d*d,d,d*d)):
            flat(t,(0,i),rank)
    # One order-four family with the same three Schmidt lists.
    def controlled(delta):
        sign=np.array([[1,1,1,1],[1,delta,-1,-delta],[1,-1,1,-1],[1,-delta,-1,delta]])
        return np.diag(sign.ravel()).reshape((4,)*4)/4
    for t in [controlled(1.),controlled(1j),controlled(np.exp(.234j))]:
        for i,rank in zip((1,2,3),(16,4,16)):
            flat(t,(0,i),rank)
    print("small controlled-phase gates: all three Schmidt lists checked")

def cartan():
    pi4=pi/4
    x=np.array([[0,1],[1,0]])
    y=np.array([[0,-1j],[1j,0]])
    z=np.diag([1,-1])
    for angles in product((0,.075,.2,.33,.6,pi4),repeat=3):
        U=np.eye(4)
        for a,p in zip(angles,(x,y,z)):
            U=U@(np.cos(a)*np.eye(4)+1j*np.sin(a)*np.kron(p,p))
        t=U.reshape(2,2,2,2)/2
        rows=[]
        for i,values in [(2,np.cos(2*np.array(angles))),(3,np.sin(2*np.array(angles)))]:
            p=spectrum(t,(0,i))
            found=np.sort(abs(2*(p[0]+p[1:])-1))
            expected=np.sort([a*b for a,b in combinations(values,2)])
            np.testing.assert_allclose(found,expected,atol=1.e-12,rtol=0)
            rows.append(found)
        u,v=rows
        if u[0]>1e-9:
            a,b,c=u
            recovered=np.sqrt([a*b/c,a*c/b,b*c/a])
        elif v[0]>1e-9:
            a,b,c=v
            recovered=np.sqrt(np.maximum(0.,1-np.array([a*b/c,a*c/b,b*c/a])))
        else:
            recovered=np.array([0,u[2],1])
        np.testing.assert_allclose(np.sort(recovered),np.sort(np.cos(2*np.array(angles))),atol=2.e-7,rtol=0)
    print("216 Cartan gates: both pair-product lists and reconstruction passed")

def projected_purity():
    # Exact qubit projective 2-design on D, including probability factors.
    t=random((2,3,4,2)); t/=np.linalg.norm(t)
    bases=[np.eye(2),np.array([[1,1],[1,-1]])/sqrt(2),np.array([[1,1j],[1,-1j]])/sqrt(2)]
    for i in range(3):
        lhs=sum(sum(spectrum(np.tensordot(t,v.conj(),axes=1),(i,))**2)
                for basis in bases for v in basis)/3
        rhs=1/3*(sum(spectrum(t,(i,))**2)+sum(spectrum(t,(i,3))**2))
        assert abs(lhs-rhs)<1e-12
    print("unnormalized post-measurement purity identity passed on three cuts")

def walk(q,n,depth):
    # Each layer acts on bonds whose left endpoint has parity layer mod 2.
    mass={n:Q(1)}
    for layer in reversed(range(1,depth+1)):
        new={}
        for x,p in mass.items():
            if x in (0,2*n) or (x-layer)%2:
                new[x]=new.get(x,0)+p
            else:
                for y in (x-1,x+1):
                    new[y]=new.get(y,0)+p*Q(q,q*q+1)
        mass=new
    spatial=sum(p*Q(1,q**abs(n-x)) for x,p in mass.items())
    crossed=sum(p*Q(1,q**(2*n-abs(n-x))) for x,p in mass.items())
    return spatial,crossed

def circuits():
    for q in (2,3,5):
        for n in range(1,9):
            a=Q(2*q,q*q+1)
            for depth in range(1,6*n+1):
                s,c=walk(q,n,depth)
                assert s<=a**(depth-1)+Q(1,q**n) and c<=Q(1,q**n)
                assert s<=a**(depth-1)+2*Q(1,q**(2*n))
                assert c<=a**(depth-1)+2*Q(1,q**(2*n))
    for n in range(1,33):
        p=list(range(2*n))
        for layer in range(1,2*n+1):
            for j in range((layer-1)%2,2*n-1,2):
                p[j],p[j+1]=p[j+1],p[j]
            count=sum(i>=n for i in p[:n])
            assert count==(layer+(n%2))//2
        assert p==list(reversed(range(2*n)))
    print("648 exact Haar walks and 32 reversal schedules passed")
    print(f"separation threshold u > {1/(1+log2(5/4)):.9f}")
    # Independent dense circuits on four physical qubits. Monte Carlo is
    # a numerical cross-check of the mean, not part of the proof.
    trials=3000
    for depth in (2,5):
        ys=[]
        for _ in range(trials):
            U=np.eye(16)
            for l in range(1,depth+1):
                W=np.kron(haar(4),haar(4)) if l%2 else np.kron(np.eye(2),np.kron(haar(4),np.eye(2)))
                U=W@U
            t=U.reshape((4,)*4)/4
            ys.append([sum(spectrum(t,(0,i))**2) for i in (2,3)])
        exact=np.array(list(map(float,walk(2,2,depth))))
        means=np.mean(ys,axis=0)
        se=np.std(ys,axis=0,ddof=1)/sqrt(trials)
        assert np.all(abs(means-exact)<6*se)
        print(f"depth {depth}: Haar mean {means}, standard error {se}, exact {exact}")

if __name__=="__main__":
    for q in (2,3,4): grid(q)
    for n in range(1,5):
        for m in range(n+1): permutation(n,m)
    print("14 partial exchanges: input, output and measured spectra checked")
    gate_spectra()
    cartan()
    projected_purity()
    circuits()
