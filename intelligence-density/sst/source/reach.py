"""Verify the swap, the displacement table and the general one-score formula.

Run with Python 3 and NumPy. Uses only synthetic data.
"""
import numpy as np

rng = np.random.default_rng(871)
w = np.diag([4., 3., 2., 1.])
h = 1 / np.diag(w)
pair = (w, w[:, [0, 3, 2, 1]])
old = np.array([[1., 0., .6, 0.], [1., 0., -.6, 0.]])
for _ in range(100):
    d = rng.standard_normal((4, 4))
    np.testing.assert_allclose(h @ (pair[0] + d), h @ (pair[1] + d), atol=1e-14)


def distance(W, z):
    # All allowed changes are multiples of the following unit matrix.
    u, s, vt = np.linalg.svd(W)
    np.testing.assert_array_equal(s, [4., 3., 2., 1.])
    direction = np.outer(u[:, -1], vt[-1])
    np.testing.assert_allclose(np.linalg.norm(direction), 1.)
    np.testing.assert_allclose(old @ (h @ direction), np.zeros(2), atol=1e-14)
    gain = h @ direction @ z
    if abs(gain) < 1e-14:
        return np.inf
    delta = (4. / gain) * direction
    np.testing.assert_allclose(h @ (W + delta) @ z, 1.)
    np.testing.assert_allclose(old @ (h @ (W + delta)), old @ (h @ W))
    return np.linalg.norm(delta)


print("epsilon    original     swapped    unrestricted (both)")
for e in (0., .01, .1, .5, .9, .99, 1.):
    z = np.array([-4., e, 0., 1.-e])
    dz = z.copy()
    dz[[0, 2]] = 0.
    delta = 4. * np.outer(h, dz) / (h@h) / (dz@dz)
    for W in pair:
        np.testing.assert_allclose(h @ W @ z, -3.)
        np.testing.assert_allclose(h @ (W+delta) @ z, 1.)
        np.testing.assert_allclose(old @ (h @ (W+delta)), old @ (h @ W))
    costs = [distance(W, z) for W in pair]
    np.testing.assert_allclose(costs, [4./a if a else np.inf for a in (1.-e, e)])
    print(f"{e:7.2f} {costs[0]:11.5f} {costs[1]:11.5f} {np.linalg.norm(delta):17.5f}")


def kernel(a):
    _, s, vt = np.linalg.svd(a, full_matrices=True)
    return vt[np.count_nonzero(s > 1e-10):].T


def check(m, n, k, l, old_count, zero_head=False):
    # Independent check by projecting the flattened objective in matrix space.
    U = np.linalg.qr(rng.normal(size=(m, m)))[0][:, :k]
    V = np.linalg.qr(rng.normal(size=(n, n)))[0][:, :l]
    P, Q = U @ U.T, V @ V.T
    X = rng.normal(size=(old_count, n))
    head, z = rng.normal(size=m), rng.normal(size=n)
    if zero_head:
        head -= P @ head
    R = 2.25
    T = V @ kernel(X @ V)
    a, b = P @ head, T @ (T.T @ z)
    gain = R * np.linalg.norm(a) * np.linalg.norm(b)
    # Constrain d=P d Q and X d^T h=0 in row-major vector coordinates.
    constraints = np.vstack([np.eye(m*n) - np.kron(P, Q), np.kron(head[None], X)])
    K = kernel(constraints)
    ref = R * np.linalg.norm(K.T @ np.outer(head, z).ravel())
    np.testing.assert_allclose(gain, ref, atol=1e-10, rtol=1e-10)
    d = R**2 * np.outer(a, b) / gain if gain > 1e-11 else np.zeros((m,n))
    np.testing.assert_allclose(P @ d @ Q, d, atol=1e-10)
    assert np.linalg.norm(d) <= R + 1e-10
    np.testing.assert_allclose(X @ d.T @ head, 0., atol=1e-10)
    np.testing.assert_allclose(head @ d @ z, gain, atol=1e-10)


for _ in range(25):
    check(5, 7, 2, 4, 2)
    check(4, 6, 2, 3, 4)
    check(6, 4, 3, 3, 1, True)
    check(4, 4, 4, 4, 0)
print("100 displacement identities and 100 constrained matrix-space comparisons passed.")
