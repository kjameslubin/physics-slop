"""Direct tests for the allocation, measured-register and spectral tail bounds.

These tests do not solve the global optimization over all mixed sums.
"""
from itertools import combinations, product
from math import sqrt
import numpy as np
from probe import design, flatten, reduced, filtered

rng = np.random.default_rng(438109)


def rand(shape):
    return rng.normal(size=shape)+1j*rng.normal(size=shape)


def ky(vals,r):
    return sum(vals[:r])


def values(H):
    return np.maximum(np.linalg.eigvalsh(H)[::-1],0)


def near(a,b):
    np.testing.assert_allclose(a,b,atol=2e-10,rtol=1e-10)


def candidate(dims, counts):
    x=np.zeros(dims,complex)
    for i,r in enumerate(counts):
        order=[i,3]+[j for j in range(3) if j!=i]
        for _ in range(r):
            a=rand([dims[k] for k in order[:2]])
            b=rand([dims[k] for k in order[2:]])
            x+=np.multiply.outer(a,b).transpose(np.argsort(order))
    return x/np.linalg.norm(x)


def caps(T, i, samples, R):
    out=np.zeros(R+1)
    for v,weight in samples:
        z=np.sqrt(T.shape[3])*np.tensordot(T,v.conj(),axes=1)
        spec=np.linalg.svd(flatten(z,[i]),compute_uv=False)**2
        out+=weight*np.array([ky(spec,j) for j in range(R+1)])
    return out


def test(T):
    T=T/np.linalg.norm(T)
    d=T.shape[-1]
    e_val,e_vec=np.linalg.eigh(reduced(T,[3]))
    e_val=e_val[::-1]
    basis=[(v,1/d) for v in e_vec.T[::-1]]
    samples=list(design(d))
    # The finite design resolves the identity. The direct-sum projection bound
    # also holds after this local isometry on the measured register.
    near(d*sum(w*np.outer(v,v.conj()) for v,w in samples),np.eye(d))
    singles=[reduced(T,[i]) for i in range(3)]
    eig=[np.linalg.eigh(rho) for rho in singles]
    P=[np.linalg.norm(rho)**2 for rho in singles]
    pairs=[values(reduced(T,[i,3])) for i in range(3)]
    coeff=[sqrt(d/(d+1)*(P[i]+pairs[i]@pairs[i])) for i in range(3)]
    R=4
    design_cap=np.array([caps(T,i,samples,R) for i in range(3)])
    basis_cap=np.array([caps(T,i,basis,R) for i in range(3)])
    for i,(x,U) in enumerate(eig):
        for r in range(R+1):
            # Apply the filter at many thresholds. Check the pointwise
            # averaged loss separately from the centered-moment identity.
            for tau in np.unique(np.maximum(np.r_[x,.03,.21,0.,1.],0)):
                filt=np.ones_like(x)
                mask=x>tau
                filt[mask]=np.sqrt(tau/x[mask])
                L=(U*filt)@U.conj().T
                H=filtered(T,L,i)
                h=np.maximum(x-tau,0).sum()
                near(np.linalg.norm(H)**2,1-h)
                remcap=caps(H,i,samples,R)[r]
                assert design_cap[i,r]<=remcap+h+1e-10
                sigma=reduced(H,[j for j in range(3) if j!=i])
                assert remcap<=ky(values(sigma),r)+sqrt(r*tau)+1e-10
                assert design_cap[i,r]<=ky(pairs[i],r)+h+sqrt(r*tau)+1e-10
            assert design_cap[i,r]<=sqrt(r)*coeff[i]+1e-10
    n=0
    for k in range(1,4):
        for allowed in combinations(range(3),k):
            pool=sorted((x for i in allowed for x in pairs[i]),reverse=True)
            H=sorted((x for i in allowed for x in values(singles[i])),reverse=True)
            for r in range(1,R+1):
                allocations=[a for a in product(range(r+1),repeat=3)
                             if sum(a)==r and sum(a[i] for i in allowed)==r]
                mx=max(sum(np.sqrt(a)*coeff) for a in allocations)
                assert mx<=sqrt(r*sum(coeff[i]**2 for i in allowed))+1e-10
                for a in allocations:
                    x=candidate(T.shape,a)
                    F=abs(np.vdot(T,x))**2
                    bound=sum(design_cap[i,a[i]] for i in allowed)
                    assert F<=bound+1e-10 and bound<=mx+1e-10
                    alpha=ky(H,r)
                    assert bound<=ky(pool,r)+alpha+sqrt(k*alpha)+1e-10
                    assert F<=sum(basis_cap[i,a[i]] for i in allowed)+1e-10
                    for s in range(d+1):
                        # Use actual target projection mass for omitted outcomes.
                        partial=1-sum(e_val[:s])
                        for v,w in basis[:s]:
                            z=np.tensordot(T,v.conj(),axes=1)
                            partial+=sum(ky(values(reduced(z,[i])),a[i]) for i in allowed)
                        assert F<=partial+1e-10
                        assert partial<=ky(pool,s*r)+1-sum(e_val[:s])+1e-10
                    n+=1
    return n


def regression():
    for d in (2,4,16):
        T=np.eye(d*d).reshape([d]*4)/d
        x=np.einsum('ac,be->abce',np.eye(d),np.eye(d))/d
        near(abs(np.vdot(T,x))**2,1.)
        c=[]
        for i in range(3):
            p=np.linalg.norm(reduced(T,[i]))**2
            q=np.linalg.norm(reduced(T,[i,3]))**2
            c.append(sqrt(d/(d+1)*(p+q)))
        near(c[2],1/sqrt(d))
        near(max(c),1)
        print(f"Identity d={d}: ordinary allocation {c[2]:.6f}, corrected maximum {max(c):.6f}, attained 1.")


if __name__=='__main__':
    regression()
    cases=[]
    for ds in [(2,3,4,1),(2,3,2,4),(3,2,3,2)]:
        x=rand(ds)
        cases.extend([x,x*np.geomspace(1,1e-5,ds[-1]),np.multiply.outer(rand(ds[:3]),rand(ds[3:]))])
    cases.append(np.eye(4).reshape((2,)*4))
    total=0
    for T in cases:
        for j in range(4):
            total+=test(np.moveaxis(T,j,-1))
    print(f"{len(cases)} targets, {4*len(cases)} choices of measured register, {total} candidate and allocation checks.")
    print("Passed finite-design, clipping, measured-tail, and allocation bounds for all seven cut sets.")
