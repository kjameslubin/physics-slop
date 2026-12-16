"""Check the two-word rotation and its interface to the original matching code.

Use Python 3.10+ and NumPy. No network access. Does not test asymptotic hardness.
"""
from pathlib import Path
import runpy
import numpy as np


def flatten(u, j):
    d = round(len(u)**0.5)
    rest = [i for i in (1, 2, 3) if i != j]
    return u.reshape((d,)*4).transpose((0, j, *rest)).reshape(u.shape)


def perfect(n):
    # n=4^k, with componentwise addition by xor.
    def twice(x):
        if not x:
            return 0
        return (0, 2, 3, 1)[x % 4] + 4*twice(x//4)
    p = np.zeros((n*n, n*n))
    for i in range(n):
        for j in range(n):
            p[(i^j)*n+(i^twice(j)), n*i+j] = 1
    for a in (1, 2, 3):
        m = flatten(p, a)
        assert (m.sum(0) == 1).all() and (m.sum(1) == 1).all()
    return p


def build(b, s):
    rng = np.random.default_rng(61215)
    p, flag = perfect(b), perfect(4)
    n = b*b
    w, r = np.linalg.qr(rng.standard_normal((n, n)))
    w *= np.sign(np.diag(r))
    wp = p @ w.T @ p
    indices = np.argmax(flag, axis=0)
    pair = [0, 5]
    out0, out1 = indices[pair]
    c = np.sqrt(1-s*s)
    blocks = np.kron(flag, p).reshape(16, n, 16, n)
    blocks[out0, :, pair[0], :] = c*p
    blocks[out1, :, pair[1], :] = c*p
    blocks[out0, :, pair[1], :] = s*w
    blocks[out1, :, pair[0], :] = -s*wp
    u = blocks.reshape(4,4,b,b,4,4,b,b).transpose(0,2,1,3,4,6,5,7)
    # Four local projections recover sW and -sW' exactly.
    for row, col, target in [(out0,pair[1],s*w), (out1,pair[0],-s*wp)]:
        piece = u[row//4,:,row%4,:,col//4,:,col%4,:].reshape(n,n)
        assert np.array_equal(piece, target)
        assert abs(np.linalg.norm(piece)**2/(16*n)-s*s/16) < 1e-15
    u = u.reshape(16*n, 16*n)
    np.testing.assert_allclose(u.T@u, np.eye(len(u)), atol=1e-13, rtol=0)
    norms = [np.linalg.norm(flatten(x,j),2) for j in (2,3) for x in (w,wp)]
    bound = 2*(1-c)+2*s*max(norms)
    for j in (2, 3):
        sv = np.linalg.svd(flatten(u,j),compute_uv=False)
        assert np.max(abs(sv-1)) <= bound+1e-12
    print(f"d={4*b} s={s:g}, both projections and unitarity passed, singular value deviation <= {bound:.6g}")
    return u


if __name__ == "__main__":
    original = runpy.run_path(str(Path(__file__).resolve().parent/"separation.py"))
    build(4, .25)
    d = 16
    u = build(d//4, .001)
    exchange, phase, swapped = original["base"](d,d)
    hard, easy = [u,exchange]*4, [phase,swapped]*4
    for j in (2,3):
        vals = np.linalg.svd(flatten(u,j),compute_uv=False)**2
        a, b = original["correction"](vals,d,j)
        hard.extend(a)
        easy.extend(b)
    assert len(hard) == len(easy) == 72
    for j in (1,2,3):
        def pooled(gates):
            return np.sort(np.concatenate([np.linalg.svd(flatten(x,j),compute_uv=False)**2 for x in gates]))
        x, y = pooled(hard), pooled(easy)
        err = np.max(abs(x-y))
        assert err < 1.e-9
        print(f"cut {j}: {len(x)} squared values, maximum discrepancy {err:.3g}")
    assert all(min(np.linalg.matrix_rank(flatten(g,j),tol=1.e-9) for j in (2,3)) <= d for g in easy)
    print("All 72 easy gates respect the rank cap.")
