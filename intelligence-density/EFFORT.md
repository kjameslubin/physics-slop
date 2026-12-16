# How much search does discovery need?

*16 December 2026 · Training time in the [two-check experiment](JOINT.md#protocol)*

The learner must find 32 special fields in each of two sets of 512. Each training project reveals one parity per set. A fresh project still gets a two-bit summary and one raw input read per question. The target is 90% mean accuracy.

| Training protocol | Projects sufficient | Guaranteed accuracy | Main work per check |
|---|---:|---:|---|
| Random inputs, exhaustive | 170 | 90.15% | Up to $\binom{512}{32}$ subsets |
| Random inputs, reduced linear systems | 256 | 95.25% | At most $512^4$ systems |
| Same | 320 | 99.21% | At most $512^3$ systems |
| Same | 384 | 99.21% | At most $512^2$ systems |
| Same | 448 | 98.25% | At most $512$ systems |
| Chosen inputs, adaptive | **248** | **90.19%** | Subset tests and binary searches |

Only the first row is a proved minimum for its protocol. The other rows are constructions. Their accuracy guarantees are rounded down. The fourth power means over 68 billion linear systems. A polynomial bound alone says little about practical cost.

Solving a dense system with 512 unknowns suggests a training count around 512. It supplies no lower bound for a learner that knows the solution has weight 32. The [170-project proof](DISCOVERY.md#why-170-projects-suffice) leaves the computational complexity of reaching that count open.

## More work per random training set

Write $g=32$, $n=g^2/2=512$, and $H=\binom ng$. Group the fields by their observed flip strings, as in Discovery. The two destination sets are identified unless the strings coincide. For either set the learner now has $m$ random linear equations in the $n$ unknown indicators of the opposite source. The true solution has exactly $g$ ones.

Choose $d=m-6$ columns uniformly without replacement. Set every other coordinate to zero and solve on those $d$ columns. Accept a unique solution of weight $g$ if it satisfies all equations. Repeat with independent column choices up to $R$ times, reusing the same data. If the search fails, guess. Every proposed check can be evaluated during preprocessing and stored in one bit.

For one check the failure probability is bounded by

$$
\left(1-\frac{\binom dg}{\binom ng}\right)^R + 2^{-6}+H2^{-m}.
$$

* The first term is the chance no trial includes the true support.
* Consider the first trial that includes it, whether or not the algorithm recognizes this trial. Conditional on the hidden law, that trial index depends only on the sampled column sets. Its $m$ by $d$ matrix is therefore still uniform before conditioning on the flip strings. Any nonzero vector is in its kernel with probability $2^{-m}$. A union bound gives rank failure below $2^{d-m}$.
* The two flip strings coincide with probability $2^{-m}$. Each of the $H-1$ false supports satisfies all equations with the same probability. Count these possibilities without conditioning on successful grouping.

One may sample trial indices in advance in the canonical order of each true set for this analysis. On successful grouping this has exactly the law of the implemented algorithm. No independence of the rank events across trials is needed. A wrong parity agrees with the true parity half the time on fresh fair inputs. Thus half the failure bound suffices for mean error. Each check serves half the questions, so their failure probabilities are averaged.

With $R=n^a$ for fixed $a$, ordinary elimination gives a polynomial work bound $O(n^{a+3})$ for $m\le n$. This explicit method saves a limited number of samples asymptotically. For $d=n-c(n/g)\ln n+O(1)$ with fixed $c>0$, the inclusion probability is

$$
\prod_{i=0}^{g-1}\left(1-\frac{n-d}{n-i}\right)=n^{-c+o(1)} .
$$

Indeed, the sum of the fractions is $c\ln n+o(1)$ and the sum of their squares is $O((\ln n)^2/g)=o(1)$. Any $a>c$ makes the first failure term vanish. At a fixed fraction $d/n<1$, the inclusion probability is at most $(d/n)^g$. This limitation concerns this sampling method only.

## Chosen projects reach the leading information bound efficiently

**Theorem.** As even $g$ grows, polynomial work and at most $\log_2\binom ng+O(g)$ adaptively chosen complete projects suffice for 90% accuracy. The leading term matches the lower bound $\log_2\binom ng+2\log_2(0.8)$ from [Joint](JOINT.md#two-checks-even-with-chosen-training-inputs).

First use five random projects. With probability $31/32$ their flip strings separate the two sets. Thereafter an input with ones on a chosen subset measures the parity of the number of special fields in it. The two tests run **in the same project**, since their input sets are disjoint and both output strings are observed. Each side can choose its own next test.

When $r$ special fields remain among $n_r=n-g+r$ candidates, draw a uniform subset of size $b$, a power of two. Repeat until its count is odd. Bisect this subset, testing one half and keeping whichever half has odd count. After $\log_2 b$ further tests this finds one special field with certainty. Remove only that field and repeat with new random subsets. An even count can hide several special fields, so never discard an entire even subset.

Take $b$ to be the largest power of two at most $n_r/(2r)$. For $g\ge4$ this is at least one. The number $X$ of special fields in a draw has mean $\lambda=rb/n_r\in(1/4,1/2]$. Its second factorial moment is $r(r-1)b(b-1)/(n_r(n_r-1))\le\lambda^2$. Hence

$$
\Pr(X\text{ odd})\ge\Pr(X=1)\ge\mathbb E[X-X(X-1)]
\ge\lambda-\lambda^2\ge3/16.
$$

This holds for every remaining set, including after earlier adaptive tests. The expected number of subset draws is at most $16g/3$. Stop each side after $40g$ such draws. By Markov's inequality its failure probability is at most $2/15$. Its binary searches require at most

$$
\sum_{r=1}^g \log_2(n_r/r)=\log_2\binom ng
$$

additional tests. Including the initial split, each check is recovered with probability at least $(31/32)(13/15)>0.8$. Guess any unfinished check. This proves the claim with a worst-case project budget. Generating each test and reading all labels costs polynomial work. The procedure uses sequential feedback.

### Finite count for 32 special fields

Use these subset sizes in the same algorithm. With one field left, ordinary binary search takes at most nine tests.

| Remaining $r$ | 27–32 | 14–26 | 7–13 | 4–6 | 2–3 |
|---|---:|---:|---:|---:|---:|
| Subset size $b$ | 8 | 16 | 32 | 64 | 128 |

Let $P_r(t)$ be the chance of finishing one side in $t$ tests after the split, with $r$ remaining. Reserve nine tests for the last field, so $P_1(t)=1\{t\ge9\}$. Put $P_r(t)=0$ for $t\le0$. With $h=\log_2 b$ the exact recursion for the budgeted procedure is

$$
p_r=\frac{\sum_{i\ \mathrm{odd}}\binom ri\binom{480}{b-i}}{\binom{480+r}b},
\qquad
P_r(t)=(1-p_r)P_r(t-1)+p_rP_{r-1}(t-1-h).
$$

It gives $P_{32}(243)>0.8298$. Including the five initial projects, accuracy is at least $(1+(31/32)P_{32}(243))/2>90.19\%$. The scoring rule needs the requested side to finish. It does not require both sides to finish together.

Run `python3 -B check_effort.py` to check the guarantees. It uses rational bounds for the random trials, rounds the recurrence outwards at every step and tests bisection on all odd subsets for a small instance. The large searches were not executed.
