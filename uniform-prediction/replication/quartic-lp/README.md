# A four-dimensional LP test on two quartic oscillators

See the [replication guide](../README.md) for dependencies and commands. The [run log](results.txt) contains dimensions, error estimates, final states and exact rejection bounds.

## Results at t = 1,073,741,824

Tested with Python 3.14.6 and Z3 5.4.1. A full run took about four seconds with a free compute slot.

| Physical coordinates | State error, max norm | Newton steps | Largest sampled angular acceleration | Coupled control |
|---|---:|---:|---:|---|
| Original | 5.415 × 10⁻³⁸ | 7 | 2.232 × 10⁻⁴⁶ | First action infeasible |
| Rotated and sheared | 5.247 × 10⁻³⁸ | 7 | 2.326 × 10⁻⁴⁶ | First action infeasible |

Values in the table are rounded up. Both runs give zero action drift and a whole-domain angular acceleration bound below 3.174 × 10⁻⁴². The cleared bound is below 2.488 × 10⁻³⁹. Thus δ = 1.991 × 10⁻³⁸ suffices for the residual rows, versus the requested 2⁻¹²⁰. The 40-bit state tolerance is about 9.095 × 10⁻¹³.

Each positive test uses five exact LP solves with 71 variables and 870 signed inequalities in total. The strongest limitation is the supplied polynomial basis. The solver works in mixed physical coordinates, but the high-degree features already encode the normal modes. This tests whether the residual method can work with that information.

As a check separate from the bounds, `recover.py` estimates angular acceleration at 16 physical grid corners. It evaluates the full chart on z ± hf + h²(Df f)/2 for h=10⁻²⁵, then takes the imaginary part of the second difference of each unit phase times its conjugate. This includes the second derivative of the nonlinear shear. The sample maxima are numerical diagnostics only.

## What this tests

The Hamiltonian in the original coordinates is

    H = (p₁² + p₂²)/2 + (q₁⁴ + q₂⁴)/4 + κ q₁² q₂².

Start at (0,1,0,2) in interleaved order. At κ=0 the frequency ratio is √2. A common return is impossible. The other run uses κ=1/10 with exactly the same candidate family. Its rejection tests the family. It is not a test of integrability in general.

This is a **structured feasibility solve** for Sections 3 and 12 of the paper. The basis uses the known quartic scaling, energy functions and the known canonical transformation. It does not discover the transformation or enumerate charts. The LP gets no periods, frequencies, endpoint data or sampled trajectories. The physical action columns include every linear and quadratic monomial in all four coordinates. The two phases include both modes and a physical cross term. The shape coefficients are shared by scaling symmetry. This reduces the cost substantially and limits what the mixed test demonstrates.

The full Markov matrix is far too large to materialize. We seek a witness in a subspace of its polynomial columns. Use selected literal grid inequalities and additional sufficient coefficient inequalities, then check **all** remaining rows by uniform bounds over D. A validated feasible point solves the original feasibility problem at the stated degree. Failure of the stronger constraints would be inconclusive. For the control we use a contradictory subset of actual grid rows for quadratic action corrections only. The proof below explains the bound for unsampled rows. The solver uses rational linear arithmetic. Newton iteration and the independent comparison use 100-digit decimal arithmetic. This is a test of one construction, with no independent verification of the general theorem.

## Domain and the physical field

For the mixed test let (Q,S) = R(q₁,q₂) and (P,U) = R(p₁,p₂) + (S²/32,QS/16) with R = [[4,3],[−3,4]]/5. This is a rotation of both pairs followed by adding the gradient of QS²/32. Hence it is canonical. The physical Hamiltonian is H composed with the inverse transformation. The mixed input is (Q,P,S,U) = (0,2,0,1). For the native test take the identity. The code differentiates the transformation to evaluate the physical field.

Set j = 1,2 and eⱼ = (qⱼ⁴+2pⱼ²)/(2j²). Each initial eⱼ is 1. The generator `domain(mix)` specifies D in physical coordinates.

1. For each mode take the closed 1/32 grid squares meeting |eⱼ−1| ≤ 1/256. Exact min and max tests give 352 and 564 squares.
2. Form all products. In the mixed case take interval bounding boxes of the forward images. Add the physical cube of radius 1/64 around the start for the literal LP rows.
3. Every point in the open energy band lies in the interior of D. All boxes have |Q|, |S| ≤ 11/5 and |P|, |U| ≤ 3. From a band point of a given product cell, offsets in the native coordinates of any point of its physical box are bounded by
       
       dq = 1.4²/32,    dp = 1.4(1.4/32 + 2(2.2/8)1.4/32).

   These follow from the rotation row sums and the shear derivative, once forward and once backward. The extra cube admits the same bounds about its center. The mean value estimate in `cover()` proves 1/2 < eⱼ < 3/2 for all of D. This uses widths of whole boxes, including corners added by rotation.

## Action constraints

Let cₖ = e₁ + k e₂ + nₖ for k=1,2. The fixed rational polynomial nₖ uses the 14 physical nonconstant monomials of degree ≤2 in `actions.py`, in the order MON. Its coefficients are ((7i+3k) mod 11 − 5)/4096 starting with i=0. Solve for vₖ in this same basis. Take η=1 and δ=2⁻¹²⁰.

The 17 physical grid nodes are specified by `grid`. They sit on sixteenth subdivisions of the extra cube. For each action the LP uses 15 two-sided Lie derivative bounds at δ/2, 17 value bounds and 68 partial derivative bounds at 1/2. The variables are the 14 independent grid residuals, an invertible affine change verified by exact row elimination. After solving, the code checks cancellation of nₖ coefficient by coefficient. For κ=0 this proves XÎ=0 everywhere. Bounds on the sums of the absolute coefficients times 3 to the appropriate power verify the value and gradient rows throughout D.

On the boundary some |eⱼ−1| ≥ 1/256. The inverse of [[1,1],[1,2]] has maximum row sum 3. Hence ‖Î−Î(start)‖∞ ≥ 1/768 > 2³⁰δ. This certifies confinement without sampling faces.

With κ=1/10, write the additional grid residual as a·y+b, where y contains the 14 selected residuals. Any candidate with all 15 magnitudes at most τ must have τ ≥ |b|/(1+‖a‖₁). The program computes the exact fraction and compares it to δ/2. No angle or endpoint result is accepted for these runs.

## Phase constraints

Here are the rational polynomials used for both tests. Each product below denotes an ordinary polynomial in the four physical coordinates via the polynomial inverse transformation. The code evaluates the factors without expanding the products.

For mode j take ρ and d₀ the downward 208-bit dyadic approximations of √2 and (2j²)^(−1/4). Define

    d = d₀ Σ_{i=0}^{180} binom(−1/4,i)(e−1)^i
    x = dq,   y = ρ d²p,   z = x²,   h = 2z−1,   B = 6/5+z/2
    Cⱼ = y + i x B,     Hₖ = (QS + Qₖ)/1024,   (Q₁,Q₂) = (Q,S)
    aₖ + i bₖ = C₁ C₂^k (1+iHₖ)
    uₖ = x₁y₁ F(h₁) + k x₂y₂ F(h₂) + Vₖ(Q,P,S,U) + W(Hₖ) − W′(0)Hₖ.

F has degree 132, W is odd of degree 25, and Vₖ is a free physical polynomial of degrees one and two. Primes on F denote derivatives in h. Both windings are needed. The winding matrix [[1,1],[1,2]] has determinant one. The term Hₖ uses physical coordinates even after mixing.

### Reduce the angular-acceleration rows

For κ=0, e and d are constant along the field. Put R = ρ²/2, E = y² + R x⁴, ν = 1/(ρd). Then Xx = νy, Xy = −2Rνx³. For a single factor Cⱼ write

    s = E − Rz² + zB²
    T = (E − Rz²)(B+z) + 2Rz²B
    LF = (E − 3Rz²) F + 4z(E − Rz²) F′
    G = sT′ − Ts′ + s²(LF)′.

Here z=(h+1)/2. Direct differentiation gives X(arg Cⱼ + xyF) = ν(T/s + LF) and X²(arg Cⱼ + xyF) = 4ν²xy G/s². The shape LP in `shape.py` uses E=R=1 with a rigorous allowance below for replacing the two constants.

* Seek a polynomial whose first 132 Taylor coefficients of LF + T/s − ω vanish at h=0. This is an extra restriction. Since the constant term of the multiplier of F′ is 3/2, forward elimination expresses F in terms of F(0) and ω. Both are unknown. The nine remaining nonzero coefficient rows of G are bounded by 2⁻¹⁴⁶ in magnitude.
* For A = 1+(1+H²)W′(H), bound all coefficients below degree 26 by 2⁻¹⁵⁴ and the top coefficient by 2. These 14 two-sided rows control the time derivatives of arg(1+iH)+W(H). Include all 12 two-sided phase rows of Section 3 at the center of the extra cube for the proposal Vₖ=W′(0)Hₖ. The shape block has 15 variables and 70 signed inequalities.
* Next allow all 14 coefficients in each Vₖ. The physical grid block bounds |X²Vₖ − W′(0)X²Hₖ| by δ/2¹⁴ at 15 nodes. This suffices for the full cleared row because 28²δ/2¹⁴ plus the previously bounded residual is less than δ/8. Use value and partial derivative budgets of 1/32 at 17 nodes. The code forms X² on physical monomials from f and Df f. Each block has 14 variables and 200 signed rows. The returned Vₖ agrees with W′(0)Hₖ exactly, which removes this extra error everywhere. Neither a sample nor a failed search in this smaller space decides the unrestricted LP.

The five calls per accepted system total 71 solver variables and 870 signed rows. These are counts across sequential subproblems. The action and physical phase fits use different derivative matrices. Degree at most 721 suffices for x and 1442 for y, so degree 192507 suffices for u. Degree 6491 suffices for aₖ,bₖ. A Lie derivative increases total degree by at most two. Thus ℓ=218475 suffices for every row. Each box side has 16ℓ² subdivisions. All selected nodes are members of that grid. The formal matrix has 48 signed rows per point. `results.txt` counts it with repetitions.

### Uniform bounds used for unlisted rows

The checks in `check_phase` use rational arithmetic. The following estimates give the connection to the physical grid.

* Write α = 2⁻¹⁶⁵. The binomial coefficients in d/d₀ have magnitudes at most one. On |e−1|≤1/2 the value tail is at most 2⁻¹⁸⁰ and the derivative tail at most 364·2⁻¹⁸⁰. With the dyadic errors checked in code, |R−1|, |E−1| and |1+4e d′(e)/d| are below α. Indeed E=2Rj²ed⁴ and e^(−1/4)>0.9. Hence 1/2<ν<2, |x|,|y|≤1+4α, |h|≤1+16α. Since s=E+1.44z+(1.2−R)z²+z³/4, we have 0.99≤s≤3. Also |Hₖ|≤1/64. Thus **0.99³ ≤ aₖ²+bₖ² ≤ 28**, including the cross term.
* The code checks coefficient 1-norms of F,F′,F″ below 0.03,0.1,1. The h mesh with the derivative bound gives |LF|<0.03. Replacing E,R by their actual values changes s,s′,T,T′,LF,(LF)′ by at most (3,2,10,20,10,20) times α by substitution. The allowance 100α also covers the short extension of h past 1 in the LF test. On this extension the coefficient bounds increase by a factor below two. With |s|≤3, |s′|≤6, |T|≤10, |T′|≤15, |(LF)′|≤12, the resulting change in G is below 10000α. Therefore 20(2‖G‖₁+10000α) bounds each single-mode angular acceleration, using the ideal coefficient norm.
* The field gives |XQ|,|XS|≤5 and |X²Q|,|X²S|≤12. Thus |XH|,|X²H|≤1. The derivative of the cross phase with respect to H is A/(1+H²). The second derivative in time is bounded by twice the weighted coefficient norm of A plus that of A′, with weight (1/64)^i. Add this to three times the single-mode bound. Multiplying by 28² bounds the **cleared polynomial** in Section 3. The log gives this upper bound, the unscaled acceleration bound and eight times the cleared bound as a sufficient δ. None is an estimate of the minimum feasible δ.
* For U=xyF, define g=qU_q+2pU_p. Scaling gives g=(1+4ed′/d)(3xyF+4x³yF′), so |g|<α. Together with pU_q−q³U_p=νLF this gives |U_q|≤0.09/j and |U_p|≤0.12/j² by division by 2j²e. In the mixed coordinates a partial of a native q or p with respect to its rotated coordinate is at most one. The additional partials of p from the shear have magnitude ≤0.30. Including W, each partial of uₖ is bounded by 2·0.09 + 0.30·1.5·0.12 + 8/1024 for position derivatives, or 1.5·0.12 for momentum derivatives. Values are below 3·0.06+0.02. These and the action bounds are all below η/2.

## Advance, invert, compare

Use t=2³⁰, m=40, b=31, C=18, ε=2⁻⁵⁸. Evaluate the normalized complex pairs at the start and multiply them by exp(it(Xβ+Xu)). At q=0 the single-mode rate is (6/5)/(ρd₀)+F(−1)ρj²d₀³. Add the physical cross-rate term. No period or reference code enters the advance.

Undo the winding for an initial guess. Solve two phase alignment equations and two action equations by Newton iteration in the four physical variables. Check the entire complex pairs to reject antipodal roots. As in Section 3, use the degree-16 exponential Taylor polynomial for J₀. Its error at |u|≤0.2 is below ε. Check the recovered state lies in the band and ‖J₀−Y‖∞≤3ε. These checks use decimal arithmetic, without interval rounding or general real quantifier elimination.

**Diameter bound for this example.** For two points passing the set test, the action difference is ≤6ε, so their e values differ by at most 18ε. The unit pairs differ by at most 8ε per component. Chord to arc conversion costs at most π/2. The residual cross phase W(H)+arg(1+iH) has magnitude below ε by integrating the bound on A. Inverting the winding gives single-mode angular differences below 64ε. Compare points at equal e by scaling (q,p) as (e^(1/4),e^(1/2)) along fixed scaled directions. The position and momentum derivatives in e have magnitude ≤3, and the angular derivative is below one by the bound on 1+4ed′/d and the lower bound on s. This costs at most 54ε in state and 18ε in angle. On the same oval the adjusted phase winds once and Xφ=ν(T/s+LF)>1/6 because T≥1.2E. Native speed is ≤8 in maximum norm. The shorter phase arc thus costs ≤48·82ε in state. The forward physical map has Lipschitz constant below 3 here. Consequently the entire possible endpoint set has diameter below 12000ε < 2⁻⁴¹. This argument is specific to the example. The Newton residual by itself would not certify uniqueness.

Only after recovery, evaluate the period of the unit-amplitude oscillator from the convergent elliptic integral series in the parent script. For amplitude Aⱼ=(2j²)^(1/4), reduce Aⱼt modulo that period, integrate from (0,1/√2) for the short remainder by a Taylor recurrence, and scale by (Aⱼ,Aⱼ²). Transform the reference into the physical coordinates of the experiment. The reported error is the maximum absolute difference of the four physical components.
