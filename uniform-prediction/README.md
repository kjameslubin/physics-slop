# Polynomial-Time Prediction Near Regular Liouville Tori

[Read the paper](output/pdf/prediction.pdf) · [LaTeX source](source/prediction.tex) · [Replication guide](replication/README.md)

**Can we predict a distant state just because we know that some choice of coordinates makes the motion simple?** The answer depends on what we know about the whole family of inputs.

Doron-Arad and Mossel's December 2026 preprint [*The Three-Body Problem is Computationally Hard*](https://arxiv.org/abs/2612.22767) shows that approximating a single distance can be PSPACE-hard for collision-free planar Newtonian motion, even at a fixed observation time. We ask whether integrability rules out this kind of hardness. Our examples show that it can persist even when the system separates globally into independent motions. Our positive results identify conditions under which the existence of regular coordinates alone gives a fast prediction algorithm.

## What integrability tells us about computation

Once the initial angles and frequencies are known, the action-angle equations give the state at time $t$ directly.

$$
I(t)=I(0), \qquad \theta(t)=\theta(0)+t\,\omega(I(0)) \pmod{2\pi}.
$$

If a frequency is wrong by $\epsilon$, the resulting phase error before reduction modulo a turn is $|t|\epsilon$. Doubling the horizon costs one extra bit of frequency precision for the same phase accuracy. This explains why it is reasonable to hope for an algorithm whose cost depends polynomially on the number of digits in the time.

How precisely must we measure the initial physical state? And how much computation does it take to predict the final physical state from those measurements?

Under Theorem 1, for an error tolerance of $2^{-m}$ at time $2^{100}$, it suffices to query the initial state to $m+100+O(1)$ bits per coordinate. The additive constant depends on the fixed system and compact set. The algorithm also uses polynomially many bit operations, even when the only description of the dynamics is the polynomial vector field. The proof uses the existence of regular coordinates to guarantee a successful search for approximate ones.

This is a statement about **computational complexity**. It neither decides which systems are integrable nor establishes that nonintegrable systems must be hard. The high-energy example below shows why integrability alone cannot give the same bound across arbitrary input families unless P = PSPACE.

## Three results

[Page 3 of the manuscript](output/pdf/prediction.pdf#page=3) states all three theorems.

1. **Fast prediction without a supplied change of coordinates.** Fix a polynomial vector field with rational coefficients and a compact set of initial states covered by regular torus charts of finite Gevrey order. Analytic action-angle charts suffice. Given the field, initial state, time and requested precision, one algorithm recovers the full state. Its running time is polynomial in the input length, precision and bit length of time. The bound can depend on the fixed field and set. The algorithm needs no formulas for the charts, first integrals or frequencies.
2. **Selected tori with gaps.** For polynomial Hamiltonians, the same bound holds on selected Diophantine tori with common arithmetic bounds on each patch and a Gevrey normal form whose remainder vanishes to all orders there. A short simulation proposes a region for the calculation. The proof does not assume that every nearby orbit is regular.
3. **Hard prediction despite integrability.** Two fixed analytic mechanical systems have PSPACE-hard prediction at high energy. One has Euclidean kinetic energy and noncompact joint levels. The other separates globally into six independent motions, has a position-dependent mass matrix and has compact regular tori with nonsingular frequency derivative. In the second system, one position at time 1 to absolute error 1/32 suffices to read the answer to a quantified Boolean formula. The hard inputs range over tori of increasing energy. Both constructions use analytic laws outside the polynomial class of the positive results.

## Why approximate coordinates work

Write $X$ for differentiation along a trajectory. A conserved quantity $I$ satisfies $XI=0$. An angle $\theta$ that advances at a constant rate satisfies $X^2\theta=0$, even when the rate is unknown. Both equations are linear in the function we seek.

Constant functions also pass those tests. The algorithm therefore tries rough coordinate maps and uses linear programming to find small polynomial corrections. It accepts a prediction only after checking confinement and bounding the diameter of the possible endpoint set. The proof shows why a suitable candidate eventually succeeds within a polynomial time bound on the promised inputs. The constants can be large.

## Check the numerical example

The two oscillators have a frequency ratio of √2, so their joint trajectory has no positive return time. Page 19 describes the test at time 2³⁰. To check the printed predictions with Python 3.11 or later, run this command from the `uniform-prediction` directory.

```sh
python3 -B replication/check_endpoints.py
```

The last two lines enclose the maximum errors in the original and mixed coordinates. Both are below 5.42 × 10⁻³⁸. The experiment uses a supplied polynomial basis. It tests the prediction steps for these examples and leaves the general chart search to the proof.

The [replication guide](replication/README.md) describes the solver, negative controls and additional checks. Download the [TeX archive](source.zip) or the [replication archive](replication.zip) to work with the files separately. [Checksums](SHA256SUMS) cover both archives, the source and the reading copy.

## Manuscript status

This is an unsigned research draft. The reading copy was rendered from the manuscript text with a separate typesetting tool. The native TeX build still needs verification. The paper discloses AI assistance in Section 12.2.
