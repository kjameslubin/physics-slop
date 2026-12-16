"""Independent tests of the pooled-list inequalities. Use Python 3 and NumPy."""
from itertools import combinations, product
from math import sqrt
import numpy as np

rng = np.random.default_rng(511376)


def random_array(shape):
    return rng.normal(size=shape) + 1j*rng.normal(size=shape)


def flatten(y, left):
    order = list(left) + [j for j in range(y.ndim) if j not in left]
    return y.transpose(order).reshape(np.prod([y.shape[j] for j in left]), -1)


def reduced(y, left):
    m = flatten(y, left)
    return m@m.conj().T


def filtered(x, a, axis):
    return np.moveaxis(np.tensordot(a, x, axes=(1, axis)), 0, axis)


def filters(spec, t):
    mats, losses = [], []
    for vals, vecs in spec:
        w = np.ones_like(vals)
        w[vals > t] = np.sqrt(t/vals[vals > t])
        mats.append((vecs*w)@vecs.conj().T)
        losses.append(sum(np.maximum(vals-t, 0)))
    return mats, losses


def design(d):
    # Basis vectors with weight 1/(d+1), otherwise equal amplitudes
    # with independent uniform cube-root phases. Fix the global phase.
    for v in np.eye(d):
        yield v, 1/(d*(d+1))
    for z in product(range(3), repeat=d-1):
        v = np.exp(2j*np.pi*np.array((0,)+z)/3)/sqrt(d)
        yield v, d/((d+1)*3**(d-1))


def verify(y):
    y = y/np.linalg.norm(y)
    d = y.shape[-1]
    singles = [reduced(y,[i]) for i in range(3)]
    spec = [np.linalg.eigh(a) for a in singles]
    purity = np.array([np.linalg.norm(a)**2 for a in singles])
    pairs = [reduced(y, [j for j in range(3) if j != i]) for i in range(3)]
    variance = (d*purity-np.array([np.linalg.norm(a)**2 for a in pairs]))/(d+1)
    avg = np.zeros(3)
    for v, w in design(d):
        z = sqrt(d)*np.tensordot(y, v.conj(), axes=1)
        for i in range(3):
            sigma = reduced(z, [j for j in range(3) if j != i])
            avg[i] += w*np.linalg.norm(sigma-pairs[i])**2
    np.testing.assert_allclose(variance, avg, rtol=0, atol=2e-12)
    # Exact product cases can have zero variance up to roundoff.
    assert min(variance) >= -2e-12
    variance = np.maximum(variance, 0)

    pieces = []
    for i in range(3):
        order = [i, 3]+[j for j in range(3) if j != i]
        u, s, vh = np.linalg.svd(flatten(y, order[:2]), full_matrices=False)
        dims = [y.shape[j] for j in order]
        pieces.append([(s[j]**2, i, (s[j]*np.outer(u[:,j], vh[j])).reshape(dims)
                        .transpose(np.argsort(order))) for j in range(len(s))])
    budgets, cross = 0, 0
    for k in range(1,4):
        for allowed in combinations(range(3),k):
            pool = sorted((p for i in allowed for p in pieces[i]), key=lambda x:-x[0])
            marginal = sorted((a for i in allowed for a in spec[i][0]),reverse=True)
            accum = np.zeros((3,)+y.shape, dtype=complex)
            counts = np.zeros(3, dtype=int)
            mass = 0
            for r,(p, i, term) in enumerate(pool,1):
                mass += p
                accum[i] += term
                counts[i] += 1
                budget = sum(marginal[:r//2]) + (0.5*marginal[r//2] if r%2 and r//2<len(marginal) else 0)
                t = max(marginal[r//2], 0) if r//2 < len(marginal) else 0
                mats, loss = filters(spec, t)
                assert abs(r*t+2*sum(loss[j] for j in allowed)-2*budget)<1.e-10
                for j,l in combinations(allowed,2):
                    def soft(x):
                        return filtered(filtered(x,mats[j],j),mats[l],l)
                    before = np.vdot(accum[j],accum[l])
                    after = np.vdot(soft(accum[j]),soft(accum[l]))
                    assert abs(after) <= t*sqrt(counts[j]*counts[l])+1.e-10
                    assert abs(before-after) <= loss[j]+loss[l]+1.e-10
                    cross += 1
                x = accum.sum(axis=0)
                f = abs(np.vdot(y,x))**2/np.linalg.norm(x)**2
                assert f >= mass-2*(k-1)*budget-1.e-10
                assert f <= mass+sqrt(r*sum(variance[j] for j in allowed))+1.e-10
                budgets += 1
    return budgets, cross


if __name__ == "__main__":
    cases = []
    for dims in [(2,3,4,1),(2,3,5,2),(3,2,4,3),(2,2,2,4),(4,3,2,5)]:
        y = random_array(dims)
        cases += [y, y*np.geomspace(1,.005,dims[-1]), y*np.geomspace(.001,1,dims[0])[:,None,None,None]]
    for d in (2,3,4,5):
        eye = np.eye(d*d).reshape((d,)*4)
        gate = np.linalg.qr(random_array((d*d,d*d)))[0].reshape(eye.shape)
        ghz = np.zeros_like(eye)
        idx = np.arange(d)
        ghz[idx,idx,idx,idx] = 1
        cases += [eye, gate, ghz, ghz+.01*random_array(eye.shape)]
    budgets, cross = np.sum([verify(y) for y in cases],axis=0)
    print(f"{len(cases)} targets, {3*len(cases)} exact-design centered moments")
    print(f"{budgets} pooled truncations over all seven nonempty sets of allowed cuts")
    print(f"{cross} tests of the filtered cross term and discarded contribution")
    for d in (2,4,16):
        # Identity gate has unit fidelity with one spatial product. Appendix D
        # with its single term assigned to the ordinary division gives 1/sqrt(d).
        wrong = sqrt(d/(d+1)*(1/d+1/d**2))
        assert wrong < 1
        print(f"Identity D={d}, F_1=1, bound for ordinary allocation only {wrong:.6f}")
