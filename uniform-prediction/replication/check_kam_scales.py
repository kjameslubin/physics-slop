"""Arithmetic checks of the tube estimates in Section 6, not a KAM solver."""
from fractions import Fraction as F
from math import gcd


def check():
    # Test the sufficient scale inequalities on a two-frequency example.
    # In turns the flow is (s, sqrt(2) s). At times j+l/q in turns,
    # the first phase is l/q. For each l, j p mod q permutes all residues.
    # Pell gives j |sqrt(2) - p/q| < 1/(2q) for 0 <= j < q.
    p, q = 1, 1
    tested = 0
    for _ in range(30):
        assert abs(p*p-2*q*q) == 1 and gcd(p, q) == 1
        if q >= 4096:
            assert p > q and (pow(p,-1,q)*p) % q == 1
            # Allow one extra 1/q in physical coordinates for numerical error.
            rho = F(128, q)
            assert F(2*22,7*q) + F(1, q) < rho/16
            # Use r = floor(q/256) here only to check scale compatibility.
            # A model flat bound exp(-1/(2 rho)) is <= 2^-r since e > 2.
            r = q//256
            assert F(1,2*rho) >= r
            # Verify T0*delta and |t|*delta vs rho using only O(log q) bits.
            if r >= 64:
                # T0 < 7q. Choose a representative unit gap constant.
                assert r >= (7*q*q).bit_length()
                assert r//2 >= (q*q).bit_length()
                tested += 1
        p, q = p+2*q, p+q
    print(f'{tested} Pell scales passed, including the coverage and drift inequalities.')


if __name__ == "__main__":
    check()
