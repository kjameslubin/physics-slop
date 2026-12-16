# The exact sample thresholds for noisy affine parity

[Noise and reuse](NOISE.md) · [Inheritance](INHERITANCE.md) · [Guide](INDEX.md)

The test asks for **one clean answer** on an independent uniform mask. Training masks are independent and uniform, with replacement. Each training answer flips independently with probability $1/10$. Average over the task, evidence and test mask. The learner knows the distribution and has unlimited computation.

| Unknown slope bits $d$ | Last failure, upper bound | First success, lower bound | Minimum for 90% |
|---:|---:|---:|---:|
| 8 | $P(19)\le 89.98573\%$ | $P(20)\ge 90.27104\%$ | **20** |
| 64 | $P(132)\le 89.99717\%$ | $P(133)\ge 90.05226\%$ | **133** |

The bounds round outward. The integer thresholds are exact because the learner can discard a sample. We do not need exact values of $P$ at the four endpoints. The proof uses up to five joint moments. Treating all the candidate rules as independent would change those moments.

## 1. Put the Bayes decision under a uniform reference law

Write $N=2^d$. The slope $x$ and offset $\beta$ are uniform and independent. The $m$ training masks form the rows of $H$. Write $y$ for the observed labels and $q$ for the test mask. Arithmetic in masks and labels is binary. For a slope $x$, put $R_x=y+Hx$ and let $i=|R_x|$ denote Hamming weight. The likelihoods for offsets 0 and 1 are $9^{m-i}/10^m$ and $9^i/10^m$. For general noise $\eta$, replace these by $(1-\eta)^{m-i}\eta^i$ and $(1-\eta)^i\eta^{m-i}$.

For the calculation only, take $y$ uniform and independent of $H,q$. Introduce a fair auxiliary bit $c$ and set $\chi_x=(-1)^{q^Tx+c}$. Choose $k=3$ for $d=8$ and $k=16$ for $d=64$. Define

$$
D_i=9^{m-i}-9^i,\qquad w_i=D_i/D_k,\qquad
\lambda=\frac{2^m D_k}{2N10^m}.
$$

Then the optimal accuracy satisfies

$$
2P(m)-1=\lambda\,\mathbb E\left|\sum_x\chi_x w_{|R_x|}\right|. \tag{1}
$$

For fixed $H,q$, sum over transcripts $y$ the larger of the two joint masses for the test bit. Twice this success probability minus one is the sum of the absolute differences. Within each slope, subtraction pairs the two offsets and gives $(-1)^{q^Tx}D_i/(2N10^m)$. Uniform averaging over $y$ requires the factor $2^m$. The common sign from $c$ disappears in the absolute value. This is a posterior vote for the answer. Choosing the likeliest whole rule solves a different decision problem.

## 2. Count the dependent tuples

In the reference law the words $R_x$ form a random affine map. The signs $\chi_x$ come from an independent random affine bit. Any three distinct indices give independent evaluations. Four distinct indices with XOR zero give a relation in both maps.

For functions of words let $M(f_1\cdots f_l)$ denote the expected sum of $\prod_i f_i(R_{x_i})$ over **ordered distinct** indices. Write $\bar f$ for the uniform word average. The number of ordered affinely independent tuples is

$$
L_0=1,\qquad L_l=N\prod_{j=0}^{l-2}(N-2^j)\quad(l\ge1).
$$

Each new point must avoid the affine span of the preceding points. For $l\le5$ any dependence of distinct points has exactly one four-point relation. Each relation has even size, size two is impossible, and two different four-subsets among five would imply a size-two relation. For each possible set of four positions, choose the other $l-1$ independent entries including three of the four. This determines the last point. Hence

$$
M(f_1\cdots f_l)=L_l\prod_i\bar f_i+
 L_{l-1}\sum_{|I|=4} R((f_i)_{i\in I})\prod_{i\notin I}\bar f_i
$$

for $l\ge1$, with $M(\varnothing)=1$. Here $R$ averages the product on four uniform words conditioned on XOR zero. Denote the contribution from ordered related quadruples alone by $\mathcal D(fghi)=L_3 R(f,g,h,i)$.

All functions used below depend only on weight. Expanding the indicator of zero XOR in binary characters gives

$$
R(f_1,f_2,f_3,f_4)=2^{-4m}\sum_{i=0}^m\binom mi\prod_{\ell=1}^4 \widehat f_\ell(i),
\quad
\widehat f(i)=\sum_{j=0}^m f(j)[z^j]\,(1-z)^i(1+z)^{m-i}.
$$

Indeed, the sum of the characters is $2^m$ at zero and vanishes elsewhere. The coefficient counts words by weight with their character signs. This reduces all the required expectations to short integer or rational sums.

## 3. Separate large terms from the tail

For weight $i$ use folded distance $j=\min(i,m-i)$. In a moment formula, the letters $a,b,h$ stand for indicators of $j<k$, $j=k$, $j\le k$, respectively. Outside moment formulas they stand for the corresponding counts, so $h=a+b$. Define word functions

$$
s=\operatorname{sign}(w_i)1_{j=k},\quad
t=w_i1_{j>k},\quad u=|t|,\quad v=t^2,\quad z=t^4.
$$

Let $T=\sum_x\chi_x t(R_x)$, $V=\sum_x v(R_x)$ and $Z=\sum_x z(R_x)$. The second moment below conditions on all words. The fourth averages over both words and signs.

$$
\mathbb E_\chi T^2=V,\qquad
\mathbb E T^4=M(z)+3M(vv)+\mathcal D(tttt).
$$

In the fourth moment the repeated-index terms give $3V^2-2Z$. Four distinct signs have nonzero product expectation only on a relation. On the large terms write $\xi_x=\chi_x\operatorname{sign}(w_{|R_x|})$. For $i\le k$ let $H_i$ count terms with folded distance at most $i$, and put $p_i=2^{1-m}\sum_{j=0}^i\binom mj$.

## 4. Lower certificate for 20 and 133 samples

Conditional on the words, the expected absolute sum in (1) is at least its largest absolute coefficient. Multiply the sum by that coefficient's character and average to isolate it. On $h>0$, the expected contribution from the maximum is therefore at least

$$
\sum_{i=0}^{k-1}(w_i-w_{i+1})
\left(Np_i-\binom N2 p_i^2\right)
+\sum_{l=1}^4(-1)^{l-1}M(h^l)/l!.
$$

This sums the successive differences of the coefficients against the chance that a level is occupied. We used two terms of inclusion-exclusion for $H_i>0$ and four for $h>0$. Powers inside $M$ denote repeated arguments at distinct indices.

On $h=0$ only $T$ remains. For $Y=1_{h=0}T$, Hölder gives $\mathbb E|Y|\ge(\mathbb E Y^2)^{3/2}/(\mathbb E Y^4)^{1/2}$. The following bounds suffice.

$$
\begin{aligned}
\mathbb E Y^2&\ge U=\sum_{l=0}^3(-1)^l M(vh^l)/l!,\\
\mathbb E Y^4&\le W=\sum_{l=0}^2(-1)^l
  [M(zh^l)+3M(vvh^l)]/l!+\mathcal D(uuuu).
\end{aligned}
$$

Use the degree-three lower and degree-two upper inclusion-exclusion polynomials for $1_{h=0}$ on the nonnegative quantities $V$ and $3V^2-2Z$. Tail indices cannot be among the $h$ points. For the distinct quadruples drop the indicator and take absolute values. Both $U,W$ are positive in these cases. Add $\sqrt{U^3/W}$ to the previous display for the maximum, then apply (1). The script rounds the square root down by integer arithmetic.

## 5. Upper certificate for 19 and 132 samples

Write $B(l)=l-\binom l2+\tfrac32\binom l3$. The expected absolute sum of $l$ oriented signs is at most $B(l)$. This is exact through three by independence, and $B(l)\ge l$ thereafter. Thus put

$$
B_i=Np_i-\binom N2p_i^2+\tfrac32\binom N3 p_i^3,\qquad r=w_{k-1}\ge9.
$$

By the triangle inequality, peel off the differences $w_i-w_{i+1}$ for $i<k-1$. The resulting upper bound, including a budget $rB(a)$ for the remaining large terms, has expectation

$$
\sum_{i=0}^{k-2}(w_i-w_{i+1}) B_i+r B_{k-1}.
$$

It remains to bound the increment over $rB(a)$ when the terms of magnitude one and the tail are added. Let $A$ and $C$ be the sums of oriented signs on $j<k$ and $j=k$. Conditional on the words, bound $\mathbb E_\chi |rA+C+T|-rB(a)$ by $f+gV$ from the table, plus the nonnegative corrections below.

| $a$ | $b$ | $f(a,b)$ | $g(a,b)$ |
|---:|---:|---:|---:|
| 0 | 0 | $1/8$ | 2 |
| 0 | 1 | 1 | 0 |
| 0 | 2 | $17/16$ | 1 |
| 0 | 3 | $3/2$ | 0 |
| 0 | $\ge4$ | $1+b/4$ | $1/4$ |
| 1 | $\le7$ | 0 | $1/[2(9-b)]$ |
| 1 | $\ge8$ | $b/18$ | $1/18$ |
| 2 | any | $b/2+b/36+1/8$ | $1+1/36$ |
| $\ge3$ | any | $b+1/8$ | 2 |

Here are the details of the bound.

* For $a\ge3$ use the triangle inequality and $\sqrt V\le1/8+2V$. The same square-root inequality handles $(0,0)$. At $a=0,b\ge4$ use $\sqrt{b+V}\le1+(b+V)/4$.
* For $x\ne0$, $|x+y|\le|x|+\operatorname{sign}(x)y+y^2/(2|x|)$. For $a=1,b\le7$ take $x=rA+C$. Its sign is $A$ and $|x|\ge9-b$. The mean of $|x|$ is $r$ and the linear term in $T$ averages to zero. For $b\ge8$ take $x=rA$, $y=C+T$.
* At $a=2$ the large signs agree half the time. On agreement use the same inequality with $|x|=2r$ and bound the quadratic cost by $(b+V)/36$ after averaging. The sign, extended by zero on ties, is $A/2$, so the linear term vanishes. On ties the cost is at most $b/2+\sqrt{V/2}\le b/2+1/8+V$ after averaging.
* At $a=0$, $1\le b\le3$, and $C\ne0$, use
  $|C+T|\le|C|+\operatorname{sign}(C)T+(27/128)T^4$.
  The coefficient follows by maximizing $2(x-1)/x^4$ on $x\ge1$. Charge this fourth moment once over all words. The mean of $|C|$ is $1,1,3/2$ for $b=1,2,3$. For $b=1,2$ the sign extended by zero is linear and its product with $T$ has zero mean.
* At $b=2$ a tie costs at most $1/16+V-\mathbb E_\chi[\xi_1\xi_2 T^2]$ by multiplying $|T|\le1/8+2T^2$ by $(1-\xi_1\xi_2)/2$. Only a related quadruple can contribute to the cross term. Keep its positive cost, drop the count restriction, and sum over all unordered pivot pairs and ordered tail pairs. The expectation is bounded by $(\mathcal D(bbuu)-\mathcal D(sstt))/4$. One factor of two converts the pivot pair to ordered indices. The other uses $(-x)_+=(|x|-x)/2$.
* For $b=3$ the majority sign is $(\xi_1+\xi_2+\xi_3-\xi_1\xi_2\xi_3)/2$. Only the cubic term can contribute. The same positive-part argument costs at most $(\mathcal D(bbbu)-\mathcal D(ssst))/24$, with divisor $2\cdot 2\cdot3!$.

Finally use polynomials $F\ge f$ and $G\ge g$ on the entire nonnegative integer lattice. The exact coefficient lists are **F** and **G** in [check_noise.py](check_noise.py), in the basis $\binom ai\binom bj$ ordered by increasing $i+j$ then increasing $i$. They have degrees five and four. The script verifies each slack through 12 on both axes. At 12 in either axis it checks all forward differences up to the degree, including mixed differences at the corner. The slack is polynomial in each continuing axis there. Newton's expansion in nonnegative binomial coefficients proves the inequalities beyond the grid.

For the constant polynomial terms use $\mathbb E[\binom ai\binom bj]=M(a^ib^j)/(i!j!)$. For terms multiplied by $V$ append one argument $v$. Add these two polynomial expectations, the charge $(27/128)\mathbb E T^4$ and both related-quadruple bounds to the peeled sum. Equation (1) gives the upper endpoints.

## 6. A sharp transition in clean prediction

Here is a separate result for growing dimension. It also explains what an inherited reduction in dimension can do at fixed sample size. Fix $0<\eta<1/2$. Set

$$
C=1-H_2(\eta),\qquad V=\eta(1-\eta)\log_2^2\!\frac{1-\eta}{\eta},
\qquad L=d+1 .
$$

Let $m,d$ grow. If $(mC-L)/\sqrt{mV}\to z$, then

$$
\boxed{P(m)\longrightarrow [1+\Phi(z)]/2}
$$

where $\Phi$ is the standard normal cumulative distribution function, including its limits at infinity. In particular, a fixed ratio $m/L$ below $1/C$ gives 50%. A fixed ratio above gives 100%. At $m=L/C+o(\sqrt L)$ the limit is **75%**. A change of order $\sqrt m$ in the number of unknown bits can move the learner through the transition. These are limits for random masks. The finite thresholds above require separate bounds.

The parameters $C,V$ are the capacity and dispersion of the binary symmetric channel. See [Polyanskiy, Poor and Verdú](https://people.lids.mit.edu/yp/homepage/data/finite_block.pdf) for the coding background. A bound for recovering a whole message by itself would leave open how well one could predict a single new parity. We give the argument for that prediction here.

Let $K\sim\operatorname{Bin}(m,\eta)$ count true errors and define

$$
I(k)=\log_2[2^m(1-\eta)^{m-k}\eta^k].
$$

For any $a>0$,

$$
\begin{aligned}
2P-1 &\ge \Pr[I(K)\ge L+a]-2(2^{-a}+\Pr[K\ge m/2]),\\
2P-1 &\le \Pr[I(K)>L-a]+2^{-a/2}.
\end{aligned}
$$

**Lower bound.** Report a rule's prediction if it is the unique rule with $I(k)\ge L+a$ for its number $k$ of disagreements. Otherwise guess. Conditional on the true rule and error string, each competitor with a different slope has a uniform disagreement string over the random masks. For a uniform string, $2^{I(k)}$ has mean one. Markov and a union bound over fewer than $2^L$ competitors cost at most $2^{-a}$. A competitor with the same slope and opposite offset can qualify only when $K\ge m/2$, because $I(m/2)<0$. Outside these bad events the correlation equals the indicator that the true rule qualifies. Bad events cost at most two each in correlation.

**Upper bound.** Under the uniform reference law from Section 1 assign each rule weight $2^{I(k)-L}$. The Bayes correlation is the expected absolute signed sum of these weights. The expected total weight is one. The terms with $I(k)>L-a$ contribute at most their expected mass, exactly $\Pr[I(K)>L-a]$ by changing back to the true law.

Each remaining weight is at most $2^{-a}$. At fixed transcript and masks, write the remaining weights as $v_{x,0},v_{x,1}$, using zero for a removed term. Averaging the squared signed sum over the uniform test mask gives

$$
\sum_x(v_{x,0}-v_{x,1})^2
\le 2^{-a}\sum_{x,b}v_{x,b}
$$

by character orthogonality and nonnegativity. Average over the reference law and take a square root. This proves the upper bound. Finally $I(K)$ is a sum of independent terms with mean $mC$ and variance $mV$ in total. Take $a=m^{1/4}$ and apply the central limit theorem. Both bounds converge to $\Phi(z)$ for the correlation.

**A consequence for inheritance.** Take a growing version of the switch family with $d$ free switches and $s$ additional switches supplied by a hidden affine map. The full map costs $s(d+1)$ inherited bits. Without it, $L=d+s+1$. With it, $L=d+1$. At the same $m$, the standardized position increases by $s/\sqrt{mV}$. For example, if $s/\sqrt m\to\infty$ and $mC$ is within a bounded distance of $d+1+s/2$, the same noisy evidence gives limiting accuracies of **50% without** and **100% with** the map. This prices a particular inherited representation and leaves the minimum size open.

**A finite example.** Set $m=1024$, $\eta=0.1$, $d=415$ and $s=256$. The full map takes 13 KiB. Evaluate the lower inequality with $L=416,a=16$ and the upper with $L=672,a=28$. The informed accuracy is at least **99.9871%** and the uninformed accuracy is at most **50.0153%**. These are finite binomial sums. The script compares $2^m9^{m-k}/10^m$ to the powers of two directly.

## Reproduction

Run `python3 -B check_noise.py`. The script checks the polynomial inequalities, evaluates the bounds with rational arithmetic and enumerates two small problems directly. The numerical certificate uses the specified noise rate. Equation (1) with the corresponding likelihood differences applies at any flip probability below one half.
