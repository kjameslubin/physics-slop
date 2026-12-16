# Can a small hint before an experiment beat complete knowledge afterward?

*16 December 2026 · [Guide](INDEX.md)*

Imagine a sensor that can make one noisy measurement at a time. The learner controls where the sensor points. The teacher knows which direction matters. The task is to identify the sign of a fresh signal. That sign is independent of everything the teacher has ever seen.

| Knowledge supplied | Mean accuracy with 4,096 measurements |
|---|---:|
| Exact direction after the measurements, even with adaptive measurement choices | At most **53.125%** |
| 1,024 bits about the direction before the measurements | At least **94.4558%** |

The teacher could send the same hint before each of a million independent tasks. It contains zero information about their entire vector of correct answers. Its value comes from changing what the next observation reveals.

This comparison uses a continuous noisy experiment. There are no parity labels, prerequisite sets or pass thresholds. The observer's sensing budget is essential. An instrument that measures all coordinates simultaneously at the same cost would give a different problem.

## The experiment

Draw a unit vector $u$ uniformly from the sphere in $d$ dimensions. The environment keeps $u$ fixed. Each new task has a fresh independent sign $B\in\{-1,+1\}$ with equal probabilities. On step $i$ choose a vector $a_i$ with norm at most one using the inherited message, coins, and previous observations. Receive one real number

$$
Y_i=B\langle a_i,u\rangle+Z_i,\qquad Z_i\stackrel{\rm iid}{\sim}N(0,1).
$$

After $m$ observations, estimate $B$. The score averages over directions, tasks, observations and coins. A fresh learner cannot consult earlier test tasks. The inherited state and the number of observations are priced. The idealized sensor, arithmetic, working memory and policy are public or free.

For the finite comparison take $d=2^{20}$, $G=1024$ and $m=4096$. The first learner gets no hint until all measurements are complete. The second gets no additional information afterward.

### Complete information supplied late

Under a reference experiment $Q$, give the learner independent pure noise on every step. Keep the same latent $u,B$ and include them and the policy's random tape in the joint distribution. Under $Q$, the probes are independent of $u$. The chain rule for relative entropy between the reference and real experiment $P$, in natural units, gives

$$
D(Q\Vert P)=\frac12\sum_i\mathbb E_Q\langle a_i,u\rangle^2\le\frac m{2d}.
$$

In the reference experiment every decision has success one half, even when $u$ is supplied after the last measurement. The total variation bound $\mathrm{TV}(Q,P)\le\sqrt{D(Q\Vert P)/2}$ therefore gives

$$
P_{\rm late}\le \tfrac12+\tfrac12\sqrt{m/d}.
$$

This includes every strategy that changes its probes during the experiment. The data can influence probes, but under the reference distribution they contain no direction information.

### A simple 128-byte instruction supplied early

Send the signs of the first $G$ coordinates of $u$. Use the same unit probe on each step, with those signs divided by $\sqrt G$ on the indicated coordinates and zero elsewhere. Predict the sign of the sum of the observations. Write $\Phi$ for the standard normal distribution function. Conditional success is $\Phi(H)$, where

$$
H=\sqrt{m/G}\sum_{j=1}^G|u_j|,\qquad x=\sqrt{2mG/(\pi d)} .
$$

Write a standard normal vector as $Ru$ with length $R$ independent of $u$. Since $\mathbb E R\le\sqrt d$, $\mathbb E H\ge x$. Also $\mathbb E H^2=(m/d)(1+(G-1)2/\pi)$ by expanding the square and using $\mathbb E R^2=d$. Consequently $\mathbb E(H-x)^2\le (m/d)(1-2/\pi)$. Taylor's inequality with $|\Phi''|\le1/\sqrt{2\pi e}$ yields

$$
P_{\rm early}\ge \Phi(x)-\frac{m(1-2/\pi)}{2d\sqrt{2\pi e}}
=0.94455809198\ldots .
$$

This is a constructive bound, not a fitted curve. The signs give an explicit probe without a large dictionary of possible directions.

## How much can training, memory and new evidence substitute for one another?

Now charge the teacher for learning the direction. It gets $T$ independent calibration records $u+N_j$ with $N_j\sim N(0,I_d)$. Each is a **full vector**. For example, these can be past tasks with known signs and $d$ separate coordinate measurements per task. Count $dT$ scalar readings if comparing physical measurement costs. The learner gets just $G$ bits about the calibration data before its $m$ scalar measurements. Define

$$
r^2=\frac{T}{T+d},\qquad \tau_d=\frac{mG}{d}\,r^2 .
$$

For a teacher given $u$ exactly take $r=1$. Let $P^*$ maximize mean success over all encoders and adaptive learners. Suppose $d\to\infty$, $G\to\infty$, $G=o(d)$ and $Gr^2\to\infty$. If $\tau_d\to\tau$ then

$$
\boxed{P^*\longrightarrow \Phi\!\left(\sqrt{2\ln(2)\,\tau}\right).}
$$

Interpret the right side as one for $\tau=\infty$. A single repeated probe attains the limit. Even giving the decoder the exact direction and the full calibration record **after** its measurements cannot improve the limiting value. This conclusion is specific to this regime and this signal model.

In particular the fresh budget for 90% accuracy is asymptotic to

$$
m_{.9}\sim \frac{\Phi^{-1}(.9)^2}{2\ln2}\frac dG\left(1+\frac dT\right)
\approx 1.18472\,\frac dG\left(1+\frac dT\right).
$$

When $T\ll d$ in this regime, doubling either memory or calibration experience halves the required new evidence at leading order. When $T\gg d$ the gain from further calibration goes to zero. There is no single power of training experience across those regimes.

### Proof, part 1. The direction available to the teacher

Let $v$ be the direction of the sample mean, or $u$ for the fully informed teacher. It is marginally uniform. Write $u=s v+\sqrt{1-s^2}\,w$. Conditional on the teacher's data and $s$, the residual $w$ is uniform on the unit sphere perpendicular to $v$. The likelihood of the records depends on $u$ only through the sample mean. In the calibrated case $s$ has the distribution

$$
\frac{\sqrt{T}+Z}{\sqrt{(\sqrt T+Z)^2+V}},\qquad
Z\sim N(0,1),\quad V\sim\chi^2_{d-1}
$$

with independent variables. The assumptions imply $T\to\infty$, so $s/r\to1$ in probability. For an exact teacher the residual vanishes.

### Part 2. A short description with an efficient encoder

Choose integers $b\to\infty$ with $b=o(G)$ and $2^b\le d/G$, for example the integer part of $\min(\sqrt G,\log_2(d/G))$. Use $L=\lfloor G/b\rfloor$ disjoint blocks of $2^b$ coordinates. In each block send the index of the largest signed coordinate of $v$. Use a probe $a$ with value $1/\sqrt L$ at the selected coordinates and zero elsewhere. The selection takes at most $d$ coordinate inspections once $v$ is available. No exponential table in $G$ is required.

Write $v$ as a standard normal vector divided by its length. In a block the maximum of $2^b$ independent normals divided by $\sqrt{2b\ln 2}$ converges to one in mean absolute deviation. For the upper tail use the union bound and the Gaussian tail. Below $(1-\epsilon)\sqrt{2b\ln 2}$ the expected number of exceedances diverges by integrating the normal density over a following interval of length $1/\sqrt b$. Independence then bounds the chance of no exceedance. Integrating the upper tail for the maximum absolute value gives a bounded normalized second moment, which suffices for mean convergence.

The mean of the normalized block maxima therefore converges to one in probability. The full normal length divided by $\sqrt d$ also converges to one. Hence

$$
\frac{\langle a,v\rangle}{\sqrt{2G\ln(2)/d}}\to1,\qquad
\frac{\langle a,u\rangle}{r\sqrt{2G\ln(2)/d}}\to1
$$

in probability. For the second statement the residual projection has conditional second moment at most $1/(d-1)$, negligible since $Gr^2\to\infty$. Repeating this probe and taking the sign of the sum attains the claimed limit.

### Part 3. What an adaptive observer can collect under pure noise

Assume $\tau$ finite and $m\ge1$. In the reference experiment, fix the measurement noise sequence and all independent coins. Every possible inherited message $z$ now determines a positive semidefinite matrix

$$
M_z=m^{-1}\sum_{i=1}^m a_i(z)a_i(z)^\top,\qquad \operatorname{tr} M_z\le1.
$$

There are at most $2^G$ such matrices. They are independent of the direction before message selection. For a standard normal vector $g$, a fixed such matrix $M$ and $0<\lambda<1/2$,

$$
\mathbb E e^{\lambda g^\top M g}
=\prod_j(1-2\lambda\lambda_j(M))^{-1/2}
\le (1-2\lambda)^{-1/2}.
$$

The product before inversion is at least one minus the sum of the subtracted terms. Use $\lambda=(1-1/G)/2$ and a union bound over the matrices. At any threshold $(1+\epsilon)2G\ln2$ the probability that any quadratic form exceeds it tends to zero. Normalize by the common length of $g$ to obtain, with high probability,

$$
\max_z v^\top M_z v\le(1+\epsilon)\,2G\ln(2)/d
$$

for each fixed $\epsilon>0$ after adjusting the slack. For the actual message the residual satisfies $\mathbb E[w^\top M_z w\mid\text{teacher data},s,\text{noise and coins}]\le1/(d-1)$. This uses the actual selected matrix only, since the teacher cannot see $w$ beyond its calibration data. By the triangle inequality for the seminorm induced by $M_z$ and $Gr^2\to\infty$, the total squared signal

$$
E=\sum_i\langle a_i,u\rangle^2
$$

exceeds any fixed $C>2\ln(2)\tau$ with probability tending to zero under the reference experiment. At $\tau=0$ the same argument works for every $C>0$.

### Part 4. Why the reference bound also limits real observations

A bound under pure noise alone would leave a gap. A learner could try to discover the direction from early real observations. Stop before the first probe that would send $E$ above $C$, and use zero signal from then on. For this upper bound the stopping rule may use the true direction. Conditional on the latent data and either sign, the likelihood ratio of the stopped history relative to pure noise is

$$
\Lambda=\exp\left(B\sum_i c_iY_i-\tfrac12\sum_i c_i^2\right)
$$

where $c_i$ are the predictable, stopped signal coefficients. Under pure noise $\mathbb E\Lambda^2\le e^C$. To see this, factor out $\exp(\sum c_i^2)$ and integrate the exponential with doubled coefficients one normal increment at a time. By Cauchy–Schwarz the chance of stopping under the true process tends to zero. The original and stopped processes agree up to that decision, so their possible difference in accuracy vanishes.

Give the decoder all latent calibration information and $u$. Add one more observation of coefficient $\sqrt{C-\sum_i c_i^2}$. This can only help. Now the total squared coefficient is exactly $C$. The log likelihood ratio between the two signs is $2\sum_i c_i Y_i$ including the last observation. Conditional on the sign, the sum has distribution $N(BC,C)$ even for adaptive choices. Indeed $\exp(i t\sum c_i Z_i+t^2\sum c_i^2/2)$ has mean one by successive conditional expectation. Since $\sum c_i^2=C$, this is the normal characteristic function argument.

The best possible success is therefore $\Phi(\sqrt C)$. Let $C$ decrease to $2\ln(2)\tau$. Together with the construction this proves the claim. The case $\tau=\infty$ needs only the construction. ∎

## What to keep

The useful quantity here is how much additional evidence one bit of inheritance lets the learner extract per fresh measurement. The finite comparison is robust to the decoder's late knowledge. It does not imply that directing attention is always more valuable than retaining answers. It depends on the allowed measurement interface.

There is close prior work. [Santipach and Honig](https://arxiv.org/abs/0908.2277) analyze joint training and limited feedback for beamforming. [Hadar and Shayevitz](https://arxiv.org/abs/1805.12472) use extremes to communicate Gaussian correlations efficiently. [Arias-Castro, Candès and Davenport](https://arxiv.org/abs/1111.4646) analyze limits of adaptive linear measurements. The question treated here is the binary decision with an inherited message, an adaptive observer, and a late disclosure of the exact environment as an upper bound. This is not a claim of priority.

Run `python3 -B check_sensing.py` for the constants and independent numerical checks. The limit follows from the proof, not from the numerical examples.
