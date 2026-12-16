# What does one error in a million buy?

*16 December 2026 · The cutoff problem from [Growth, Section 3](GROWTH.md#3-the-operating-cost-of-the-grown-machine)*

Suppose a machine can always ask an expensive program for the correct answer. Each bit it reads from its own memory costs one unit. We can ask how much memory the machine needs to meet a fixed operating budget as its permitted error $\varepsilon$ falls.

| Mean cost allowed | Required capacity as $\varepsilon\downarrow0$ |
|---|---:|
| 1.30 | Bounded |
| **1.25** | $\Theta(\varepsilon^{-1/3})$ |
| 1.20 | $\Theta(\varepsilon^{-1})$ |
| 1.00 | $\Theta(\varepsilon^{-1})$ |
| 0.99 | Impossible below error 0.000025 |

The capacity in this table is the smaller of two quantities. One is the number of adult memory bits plus one. The other is the number of states that discovery, inheritance and lifetime experience can distinguish. Reducing allowable error by a factor of 1,000 multiplies the cube-root term by 10 and the reciprocal term by 1,000. The bounds leave constant factors open.

**The mechanism.** At perfect accuracy, a finite table can settle almost no question on both branches of its first bit read. With a small error allowance, one bit can settle a narrow interval of questions. Doubling the width doubles the savings and quadruples the error. The learner can distribute this error across many intervals.

## Model and result

Draw a hidden cutoff $\theta$ and an independent question $x$ uniformly on $[0,1]$. The answer is $1\{\theta\le x\}$. The adult gets $M$ bits of memory, fixed before the question. It can read bits adaptively. A perfect reference call costs $\Delta>2$ extra units. Let $C=\mathbb E R+\Delta F$, where $R$ counts bit reads and $F$ is the probability of a call. The accuracy constraint is **mean** error at most $\varepsilon$, taken over both draws and independent coins. Each query starts from the same prepared memory. Address selection and arithmetic are free.

As in [Growth, Section 2](GROWTH.md#search-capacity), before writing memory the learner can distinguish at most $J$ states of the cutoff. It can implement any ordered partition into at most $J$ intervals. In that model $J=2^L\min(2^G,H_r(T))$. The lower bounds allow arbitrary measurable partitions, nonlinear memory bits and randomized decisions. All learned information must pass through memory. Write

$$
N=\min(M+1,J),\qquad C^*(M,J,\varepsilon)=\inf C.
$$

**Theorem.** Fix $\Delta>2$. Uniformly for $0\le\delta\le1/4$ and sufficiently small $\varepsilon>0$, the required capacity has the following orders.

$$
\begin{array}{c|c}
\text{Cost target} & \text{Required }N\\ \hline
C\le5/4+\delta & \displaystyle\Theta_\Delta\!\left(\frac{1}{\delta+\varepsilon^{1/3}}\right)\\[6pt]
C\le5/4-\delta & \displaystyle\Theta_\Delta\!\left(\varepsilon^{-1/3}+\frac{\delta^2}{\varepsilon}\right)
\end{array}
$$

Each row gives a necessary bound on **both** resources. A sufficiently large constant times the stated quantity for both suffices. With adequate discovery and no lifetime tests, the construction only needs $\lceil\log_2 b\rceil$ inherited bits for $b$ states and $b-1$ adult bits.

The limiting cost also changes abruptly at zero error.

$$
\inf_{M,J<\infty} C^*(M,J,\varepsilon)=
\begin{cases}
5/4 & \varepsilon=0,\\
[1-2\sqrt\varepsilon]_+ & \varepsilon>0 .
\end{cases}
$$

In particular, the order of limits matters. Make error vanish at each finite capacity and then grow capacity, and the limiting cost is $5/4$. Grow capacity first and then make error vanish, and it is $1$.

## Construction

Take any even $2\le b\le N$. Learn the cell containing $\theta$ among $b$ equal cells. Store the $b-1$ flags $1\{\theta\le j/b\}$ for internal boundaries. The endpoints have known answers almost surely. The exact policy in Growth reads the more useful adjacent flag first, then the other if necessary. It calls the reference if $x$ and $\theta$ occupy the same cell. Its cost is

$$
C_0(b)=\frac54+\frac{\Delta+1/2}{b}-\frac{2}{b^2}.
$$

Change only the treatment of questions within distance $w\le1/(2b)$ of a boundary, including the endpoints. Give the boundary's answer at once. This takes one read at an internal boundary and none at an endpoint. For a question at distance $v$ from that boundary the probability of error is exactly $v$. The $2b$ half intervals therefore cost $bw^2$ in error. The exact policy has constant expected cost within each query cell. We replace the same fraction $z=2bw$ of every cell, so

$$
\boxed{\Pr(\mathrm{error})=\frac{z^2}{4b},\qquad
C=(1-z)C_0(b)+z(1-1/b),\qquad F=(1-z)/b.}
$$

For example, at $\Delta=4$ take $b=512$ and $w=1/25000$. With 9 learned bits expanded to 511 flags the error is $0.0000008192$. The cost is below $1.25$. This is a feasible layout, with no optimality claim for its size.

Choose $z=\min(1,2\sqrt{b\varepsilon})$. At saturation the cost is below one. Otherwise

$$
C\le5/4+(\Delta+1/2)/b-\tfrac12\sqrt{b\varepsilon}.
$$

To reach $5/4$, balance $1/b$ against $\sqrt{b\varepsilon}$. This gives $b$ of order $\varepsilon^{-1/3}$. For $5/4+\delta$ we may also use the exact policy with $b$ of order $1/\delta$, taking the cheaper option. For $5/4-\delta$, take $b$ large enough that a quarter of $\sqrt{b\varepsilon}$ covers the finite-size term and another quarter covers $\delta$. Rounding up to an even integer changes only constants.

## Lower bound for arbitrary machines

Fix all coins. For each $x$ let $e(x)$ be error averaged over $\theta$. Classify the **decision tree for this question** into three cases.

* $Z$ gives a direct answer with no reads.
* $D$ reads one bit and gives a direct answer on both branches.
* $S$ contains everything else, including an immediate reference call.

Write $z,d,s$ for their probabilities over questions and coins. These are probabilities of trees, so a tree that answers on one branch and continues on the other belongs entirely to $S$.

### How many questions admit a cheap answer?

For any fixed prediction function of $\theta$ with positive-answer probability $a$, the error at $x$ is at least $|x-a|$. This follows by comparing the probabilities of the two events. For $k$ possible values of $a$, the measure of questions within distance $v$ of the list is at most $2kv$. On a set of length $h$, integration of $(h-2kv)_+$ over $v\ge0$ gives total error at least $h^2/(4k)$.

For zero reads the only choices are the endpoints 0 and 1. Their neighborhoods have total length at most $2v$, giving error at least $z^2/4$. For $D$ there are at most $2M+2$ prediction functions, one bit or its complement, or a constant. We can also grant the decoder the entire learned state. The best answer for each state switches once as $x$ crosses its conditional median. Thus the best full-state rule uses at most $J+1$ distinct prediction functions of $\theta$ across all $x$. Applying the bound separately to both lists and averaging over coins by convexity gives

$$
\varepsilon\ \ge\ z^2/4+d^2/(8N).
$$

### The remaining trees pay for finite memory

Put $u=\max(x,1-x)$. In an $S$ tree, at most one branch can give a direct answer after one read. Write $p$ for its mass, or zero if there is no such branch. Expected cost at $x$ is at least $2-p$ plus $(\Delta-2)$ times its call probability. Even if the early branch makes errors, $p\le u+e(x)$, so

$$
u-p\ \ge\ |u-p|-2e(x).
$$

For each bit list the larger of its branch masses. Include $1/2$. If $p\ge1/2$ it is in this list. If $p<1/2$, the point $1/2$ is at least as close to $u$. Since $u$ has density two, a distance-$v$ neighborhood of this list covers at most $4(M+1)v$ of the questions. Integration on $S$ gives a penalty of at least $s^2/[8(M+1)]$ before the error term, again by convexity over coins.

The baseline $2-u$ averages $5/4$. The most a $Z$ tree can save against it is $3/2$, and the most a $D$ tree can save is $1/2$. Thus

$$
C\ \ge\ \frac54-\frac32z-\frac12d-2\varepsilon
+\frac{s^2}{8(M+1)}+(\Delta-2)F.
$$

The [call-rate bound](GROWTH.md#exact-result-when-the-expensive-call-dominates) gives $F\ge[1/J-2\sqrt{\varepsilon/J}]_+$. Use $s^2\ge1-2(z+d)$ and the bounds on $z,d$. For constants $c_\Delta,A_\Delta>0$ this yields

$$
\boxed{C\ \ge\ 5/4+c_\Delta/N-A_\Delta\sqrt{N\varepsilon}.}
$$

For example, one can take $c_\Delta=\min(1/8,\Delta-2)$ and $A_\Delta=8+2\Delta$ for $\varepsilon\le1/4$. For the higher cost target either $\delta$ or the square-root term must cover at least half of $c_\Delta/N$. For the lower target the square-root term must cover both $c_\Delta/N$ and $\delta$. This proves the two rows of the theorem.

## Why the limiting cost jumps

Every tree outside $Z$ costs at least one. Hence $C\ge1-z\ge1-2\sqrt\varepsilon$. For $0<\varepsilon<1/4$, guess on the two endpoint intervals of length $a<\sqrt\varepsilon$ each. This uses error $a^2$. Place $m$ flags at the midpoints of $m$ equal cells covering the remaining interval. Reading one flag there uses error $(1-2a)^2/(4m)$. With $m+1$ distinguishable cutoff states, finite $m$ suffices for any such $a$. Take $a$ up to $\sqrt\varepsilon$. For $\varepsilon\ge1/4$, guessing everywhere suffices. The zero-error case follows from Growth or the bounds above.

At each fixed finite capacity, the lower bound retains the $5/4$ term as error tends to zero. The exact construction approaches $5/4$ as both budgets grow. For positive error the approach to the new limit is also quantifiable. For fixed $0<\varepsilon<1/4$ let $h=1-2\sqrt\varepsilon$. Then

$$
C^*(M,J,\varepsilon)-h=\Theta_{\varepsilon,\Delta}(1/N).
$$

For the upper bound take $m=N-1$ and $a=\sqrt{\varepsilon-1/(4m)}$ for sufficiently large $N$. For the lower bound put $g=C-h$. Since $C\ge1-z$, the error left outside $Z$ is at most $\varepsilon-z^2/4\le\sqrt\varepsilon\,g$. If $d\ge h/2$, the direct-answer bound gives $g\ge h^2/(32N\sqrt\varepsilon)$. Otherwise $s\ge h/2$. The cost on $S$ above one is at least $1-u-e(x)$ pointwise. Its integral is at least $s^2/4-\sqrt\varepsilon\,g$, by the same endpoint argument. This gives $(1+\sqrt\varepsilon)g\ge h^2/16$.

The jump depends on the continuous input distribution, bit reads, free addressing and mean error. On a finite grid a finite flag table can encode every split exactly. The theorem does not impose the same jump on other machines.

Run `python3 -B check_error.py` for exact finite checks of the construction and lower-bound ingredients.
