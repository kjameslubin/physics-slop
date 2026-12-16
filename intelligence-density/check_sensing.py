"""Reproduce the finite bounds in SENSING.md using the standard library."""
from math import exp, log, sqrt, pi, e, fsum
from random import Random
from statistics import NormalDist

normal = NormalDist()


def constants():
    d,G,m = 2**20,1024,4096
    x = sqrt(2*m*G/(pi*d))
    early = normal.cdf(x)-m/d*(1-2/pi)/(2*sqrt(2*pi*e))
    late = .5+.5*sqrt(m/d)
    coeff = normal.inv_cdf(.9)**2/(2*log(2))
    assert early>.944558 and late==.53125
    assert 1.18472<coeff<1.18473
    print('Early lower, late upper, 90% asymptotic coefficient:',early,late,coeff)


def sphere_check():
    # Integrate the sensor's conditional success using a fixed-seed sample.
    # Empirical checks are independent of the analytic constant above.
    rng=Random(52471)
    n,d,G,m = 12000,64,16,16
    values = []
    for _ in range(n):
        v = [rng.gauss(0,1) for _ in range(d)]
        values.append(sqrt(m/G)*fsum(abs(x) for x in v[:G])/sqrt(fsum(x*x for x in v)))
    second = m/d*(1+(G-1)*2/pi)
    empirical = fsum(normal.cdf(h) for h in values)/n
    x = sqrt(2*m*G/(pi*d))
    assert abs(fsum(h*h for h in values)/n-second)<.035
    assert abs(fsum(values)/n-x)<.025
    assert empirical>normal.cdf(x)-m/d*(1-2/pi)/(2*sqrt(2*pi*e))-.003
    print('Small sphere simulation, conditional success:',empirical)


def adaptive_check():
    # Compare the padded likelihood statistic to N(B*C,C) in an
    # adaptive two-probe experiment with two branches and a stopping rule.
    rng = Random(44392)
    n,C = 60000,1.8
    for sign in (-1,1):
        totals = []
        stopped = 0
        for _ in range(n):
            a = .6
            y = sign*a+rng.gauss(0,1)
            b = 1.3 if y>.8 else (.7 if y>0 else -.45)
            if a*a+b*b>C:
                b = 0.
                stopped+=1
            z = sign*b+rng.gauss(0,1)
            c = sqrt(C-a*a-b*b)
            w = sign*c+rng.gauss(0,1)
            totals.append(a*y+b*z+c*w)
        avg = fsum(totals)/n
        var = fsum((v-avg)**2 for v in totals)/n
        success = sum(sign*v>0 for v in totals)/n
        assert 0<stopped<n
        assert abs(avg-sign*C)<.028 and abs(var-C)<.045
        assert abs(success-normal.cdf(sqrt(C)))<.007
        print('Adaptive padded test: sign, mean, variance, correct fraction',
              sign,avg,var,success)


def block_integral():
    # E max of 2**b independent normals by tail integration.
    # Fixed-step midpoint approximation checks the asymptotic direction.
    previous = 0.
    for b in [2,4,8,12,16,20]:
        n = 1<<b
        width = .001
        mean = width*fsum(1-(1-normal.cdf(-(j+.5)*width))**n
                          -normal.cdf(-(j+.5)*width)**n for j in range(12000))
        ratio=mean/sqrt(2*b*log(2))
        assert previous<ratio<1
        previous = ratio
        print('Block bits and normalized mean maximum:',b,round(ratio,6))


if __name__=='__main__':
    if not __debug__:
        raise RuntimeError('Enable assertions')
    constants()
    block_integral()
    sphere_check()
    adaptive_check()
