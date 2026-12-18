"""Rational bounds for the printed predictions in Section 12. Python standard library only.

Input comes from the printed predictions, never from the reference states.
All enclosures use rational endpoints. No integration steps, LP or ODE code.
"""
from fractions import Fraction as F
from math import isqrt
from pathlib import Path
from sys import argv

N = 400
SCALE = 1 << N


def floor_grid(x):
    return F((x.numerator * SCALE) // x.denominator, SCALE)


def sqrt_bounds(x):
    assert x > 0
    a = isqrt((x.numerator * SCALE**2) // x.denominator)
    return F(a, SCALE), F(a + 1, SCALE)


def atan_inverse(d):
    # The alternating-series error is at most the first omitted term.
    s = F(0)
    for j in range(N):
        s += F((-1)**j, (2*j+1)*d**(2*j+1))
    r = F(1, (2*N+1)*d**(2*N+1))
    return s - r, s + r


def binomial_weights():
    c = F(1)
    for k in range(N):
        yield c
        c *= F(2*k+1, 2*k+2)


def unit_period():
    # Machin's formula and the complete quartic period at amplitude 1.
    a, b = atan_inverse(5)
    c, d = atan_inverse(239)
    pi_lo, pi_hi = 16*a - 4*d, 16*b - 4*c
    s = sum(v*v / 2**k for k, v in enumerate(binomial_weights()))
    return 2*pi_lo*s, 2*pi_hi*(s + F(2, SCALE))


def flight_bounds(q, amplitude4):
    # From a positive crossing of q=0 to |q| on the rising branch.
    # Integrate (1 - u^4/A^4)^(-1/2) after scaling u to [0, |q|].
    ratio = q**4 / amplitude4
    assert 0 < ratio <= F(1, 2)
    lo, hi = F(0), F(2)  # entire remaining normalized tail at k=N
    for k, c in reversed(list(enumerate(binomial_weights()))):
        term = c / (4*k + 1)
        lo = floor_grid(term + ratio*lo)
        hi = -floor_grid(-term - ratio*hi)
    a, b = sqrt_bounds(F(2, amplitude4))
    return a*abs(q)*lo, b*abs(q)*hi


PERIOD = unit_period()


def enclose(q, p, amplitude4, time, initial_phase):
    # The evaluated point is on either the first or third quarter.
    # Use q exactly and recompute p from energy on the indicated branch.
    assert q*p > 0 and 1 <= amplitude4 <= 8
    al = sqrt_bounds(sqrt_bounds(F(amplitude4))[0])[0]
    ah = sqrt_bounds(sqrt_bounds(F(amplitude4))[1])[1]
    tl, th = PERIOD[0]/ah, PERIOD[1]/al
    fl, fh = flight_bounds(q, amplitude4)
    offset = (F(1, 2) if q < 0 else F(0)) - initial_phase
    # The lap number only needs to make the resulting error bound small.
    laps = round((time-fl)/tl - offset)
    u = laps + offset
    assert u > 0
    dl, dh = time-u*th-fh, time-u*tl-fl
    pm, pp = sqrt_bounds((amplitude4-q**4)/2)
    if q < 0:
        pm, pp = -pp, -pm
    dt, p0 = (dl+dh)/2, (pm+pp)/2
    width, perr = (dh-dl)/2, (pp-pm)/2
    length = max(abs(dl), abs(dh))
    assert 0 <= width <= length < F(1, 10**20)
    # |q| < 2 and |p| <= 2 everywhere on this true orbit.
    # |q''| <= 8, |p''| <= 24. Enclose the endpoint by Taylor's inequality.
    radius = 12*length**2 + 8*width + perr*(1+length)
    return (q+p0*dt, p0-q**3*dt), radius


def native(z):
    q, p, s, u = z
    p, u = p-s*s/32, u-q*s/16
    return (4*q-3*s)/5, (4*p-3*u)/5, (3*q+4*s)/5, (3*p+4*u)/5


def mixed(z):
    a, b, c, d = z
    q, s = (4*a+3*c)/5, (-3*a+4*c)/5
    return q, (4*b+3*d)/5+s*s/32, s, (-3*b+4*d)/5+q*s/16


def report(label, prediction, center, radius, digits, tolerance):
    err = max(abs(a-b) for a, b in zip(prediction, center, strict=True))
    scale = 10**digits
    lower = max(0, ((err-radius)*scale)//1)
    upper = -((-(err+radius)*scale)//1)
    assert F(upper, scale) < tolerance
    print(f"{label} max error in [{lower}, {upper}] x 10^(-{digits})")


def quartics():
    # 24-decimal output from check_uniform.py, initially (1,0).
    point = F("0.748244777174670339401634"), F("0.585894746096333617294036")
    center, radius = enclose(*point, 1, 2**180+77, F(1, 4))
    report("single", point, center, radius, 30, F(1, 2**64))

    path = Path(argv[1]) if len(argv) == 2 else Path(__file__).parent / "quartic-lp" / "results.txt"
    text = path.read_text()
    rows = [x for x in text.splitlines() if x.startswith("predicted ")]
    assert len(rows) == 2
    for transform, row in enumerate(rows):
        point = tuple(map(F, row.split(" ", 1)[1].split(",")))
        z = native(point) if transform else point
        if transform:
            assert mixed(z) == point
        # Each factor starts at a positive crossing, p = 1 or p = 2.
        a, ra = enclose(*z[:2], 2, 2**30, F(0))
        b, rb = enclose(*z[2:], 8, 2**30, F(0))
        center, radius = a+b, max(ra, rb)
        assert max(abs(center[i])+radius for i in (0, 2)) < 2
        if transform:
            # Rotated positions <= 2.8. The two shear row sums are <= 5.6/16.
            center, radius = mixed(center), 3*radius
        report("mixed" if transform else "native", point, center, radius,
               44, F(1, 2**40))


def translated_boxes():
    # Test the false bound obtained from translated-box half-widths.
    r = 2**30
    eps, delta, h = F(1, 2**36), F(1, 2**40), F(1, 2**48)
    claimed = 1024
    assert 2*(8*2 + 4*2*4 + 2*(4+2)) <= claimed < 2*r
    assert 2*claimed*h <= eps
    assert r*r//2 > delta+claimed*h
    assert 8*eps*(r+1+F(1, r)) < F(1, 2)
    angle = (r+h/4)**2-r**2
    assert 0 < angle < 1 and r*angle/4 > 512
    print("translated boxes: false Lipschitz bound permits endpoint separation > 512")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable assertions for this check.")
    if len(argv) > 2:
        raise SystemExit("Usage: python3 check_endpoints.py [experiment-log]")
    translated_boxes()
    quartics()
