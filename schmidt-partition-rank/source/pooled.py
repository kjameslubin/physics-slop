"""Check the truncation bounds and the conditional moment in the paper.
No code here optimizes the mixed rank or certifies the asymptotic theorem.
"""
from itertools import combinations, product
import numpy as np
from separation import matrix, perfect, phase, swap

rng = np.random.default_rng(11025)
def haar(n):
    z = rng.normal(size=(n,n))+1j*rng.normal(size=(n,n))
    q,r = np.linalg.qr(z)
    return q*(np.diag(r)/abs(np.diag(r)))

def pieces(T, cut):
    order = [0,cut]+[j for j in (1,2,3) if j!=cut]
    m = T.shape[0]**2
    u,s,v = np.linalg.svd(T.transpose(order).reshape((m,m)),full_matrices=False)
    return s*s, [((u[:,:r]*s[:r])@v[:r]).reshape(T.shape).transpose(np.argsort(order)) for r in range(m+1)]

def overlap(T,X):
    n = np.linalg.norm(X)
    return 0 if n<1e-12 else abs(np.vdot(X,T)/n)**2

def projected(T, v, i):
    d = T.shape[0]
    Y = np.sqrt(d)*np.tensordot(T,v.conj(),axes=(3,0))
    M = np.moveaxis(Y,i,-1).reshape(d*d,d)
    return M@M.conj().T

def averaged_moment(T):
    d=T.shape[0]
    # The three eigenbases of the Pauli operators form an exact design.
    bases = [np.eye(2),np.array([[1,1],[1,-1]])/np.sqrt(2),
             np.array([[1,1],[1j,-1j]])/np.sqrt(2)]
    for i in range(3):
        rho=sum(projected(T,v,i) for v in bases[0].T)/d
        avg=np.mean([np.linalg.norm(projected(T,v,i)-rho)**2 for B in bases for v in B.T])
        target=(1-np.linalg.norm(rho)**2)/(d+1)
        assert abs(avg-target)<1e-12

def trials(T):
    d=T.shape[0]
    if d==2: averaged_moment(T)
    S,blocks=zip(*(pieces(T,j) for j in range(1,4)))
    M = d*d
    for j,k in combinations(range(3),2):
        for r,u in product(range(1,M+1), repeat=2):
            corr=abs(np.vdot(blocks[j][r],blocks[k][u]))
            assert corr<=np.sqrt(r*u)/d+1.e-10
    order=np.argsort(-np.concatenate(S),kind='stable')
    counts=np.zeros(3,dtype=int)
    mass=0
    for r,idx in enumerate(order[:M],1):
        j=idx//M
        counts[j]+=1
        mass+=S[j][counts[j]-1]
        X=sum(B[c] for B,c in zip(blocks,counts))
        F=overlap(T,X)
        assert abs(np.vdot(X,T)-mass)<1e-10
        assert F>=mass-2*r/d-1.e-10
        assert F<=mass+np.sqrt(3*r/(d+1))+1.e-10
    # Verify the particular commuting-projector certificate before averaging.
    for _ in range(6):
        r=1+int(rng.integers(d))
        X=np.zeros_like(T,dtype=complex)
        arrays=[[] for _ in range(3)]
        for k in range(r):
            i=int(rng.integers(3))
            A,B=[rng.normal(size=(d,d))+1j*rng.normal(size=(d,d)) for _ in range(2)]
            pos=[i,3]+[a for a in range(3) if a!=i]
            X+=np.einsum('ij,kl->ijkl',A,B).transpose(np.argsort(pos))
            arrays[i].append(A)
        cap=0.
        for v in haar(d).T:
            Z=np.tensordot(T,v.conj(),axes=(3,0))
            for i,As in enumerate(arrays):
                if not As: continue
                Q,_=np.linalg.qr(np.column_stack([A@v.conj() for A in As]))
                cap+=np.linalg.norm(Q.conj().T@np.moveaxis(Z,i,0).reshape(d,-1))**2
        assert overlap(T,X)<=cap+1.e-10
    return 3*M*M, M

if __name__=='__main__':
    n=0
    for d in [2,3,4,6,8]:
        gates=[np.eye(d*d),swap(np.eye(d*d)),phase(d),swap(phase(d))]
        if d==4: gates.append(perfect(d))
        gates.extend(haar(d*d) for _ in range(8))
        counts=sum(np.array(trials(U.reshape((d,)*4)/d)) for U in gates)
        n+=len(gates)
        print(f"D={d}, {len(gates)} gates, {counts[0]} truncation pairs, {counts[1]} pooled budgets")
    print(f"Passed on {n} gates, including {n*6} random conditional projection tests.")
    print("Qubit second moments verified with exact projective design on each of 3 cuts.")
