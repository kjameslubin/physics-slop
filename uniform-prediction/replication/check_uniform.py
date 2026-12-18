"""One-dimensional return and short-time reference calculation. Standard library only.

q'' = -q^3, q(0) = 1, p(0) = 0. No claim of interval certification.
The second period comes from expanding (1 - cos(theta)^2 / 2)^(-1/2)
and integrating each power over [0, pi/2]. No ODE integration in that step.
"""
from decimal import Decimal as D, getcontext
from fractions import Fraction

getcontext().prec = 110
ORDER = 96
TIME = 2**180 + 77
M = 64
R = M + (TIME + 1).bit_length() + 12
START = (D(1), D(0))


def coefficients(q, p):
    # Equate coefficients in q'' = -q^3.
    a = [q, p]
    a2 = []
    for k in range(ORDER - 1):
        a2.append(sum(a[i] * a[k-i] for i in range(k+1)))
        cube = sum(a[i] * a2[k-i] for i in range(k+1))
        a.append(-cube / ((k+1) * (k+2)))
    return a


def evaluate(a, h):
    q, p = a[-1], D(0)
    for c in reversed(a[:-1]):
        p = h * p + q
        q = h * q + c
    return q, p


def advance(state, dt):
    steps = 1 + int(abs(dt) * 10)
    for _ in range(steps):
        state = evaluate(coefficients(*state), dt / steps)
    return state


def return_period():
    center = D("7.4")
    a = coefficients(*advance(START, center))
    lo, hi = D("-0.02"), D("0.02")
    assert evaluate(a, lo)[1] > 0 > evaluate(a, hi)[1]
    for _ in range(R + 5):
        mid = (lo + hi) / 2
        if evaluate(a, mid)[1] > 0:
            lo = mid
        else:
            hi = mid
    offset = (lo + hi) / 2
    q, p = evaluate(a, offset)
    assert abs(q - 1) + abs(p) < D(2) ** -R
    return center + offset


def atan_inverse(k):
    term = D(1) / k
    total = D(0)
    i = 0
    while abs(term) > D("1e-107"):
        total += term / (2*i+1)
        term /= -k*k
        i += 1
    return total


def integral_period():
    pi = 16 * atan_inverse(5) - 4 * atan_inverse(239)
    total = term = D(1)
    for j in range(1, 370):
        term *= (D(2*j-1)/(2*j))**2 / 2
        total += term
    return 2*pi*total


def reduce_time(t, period):
    # Round the period to R binary digits past the point. Reduce exactly.
    T = Fraction(round(Fraction(period) * 2**R), 2**R)
    laps = round(t / T)
    s = t - laps*T
    assert 2*abs(s) <= T
    return D(s.numerator)/D(s.denominator)


def check():
    T1, T2 = return_period(), integral_period()
    print(f"Period by return     {T1:.32f}")
    print(f"Period by integral   {T2:.32f}")
    print(f"Absolute difference  {abs(T1-T2):.3E}")
    assert abs(T1 - T2) < D(2)**-R
    s = reduce_time(TIME, T1)
    q, p = advance(START, s)
    # Use the full integral period and the adjacent lap as a separate check.
    t = D(TIME)
    other = t - ((t / T2).to_integral_value() + (1 if s >= 0 else -1)) * T2
    q2, p2 = advance(START, other)
    error = max(abs(q-q2), abs(p-p2))
    assert error < D(2)**-M
    assert abs(p**2/2 + q**4/4 - D("0.25")) < D("1e-85")
    assert reduce_time(-TIME, T1) == -s
    print(f"t = 2^180 + 77, m = {M}, r = {R}")
    print(f"Reduced time         {s:.26f}")
    print(f"State                ({q:.24f}, {p:.24f})")
    print(f"Adjacent-lap error   {error:.3E}")
    print(f"Target               {D(2)**-M:.3E}")
    print("PASS")


if __name__ == "__main__":
    check()
