# What is the name of a task worth?

[The breadth result](BREADTH.md) gives the learner a public rule connecting each family name to a polynomial evaluation site. Change one thing. Shuffle the 224 target names for Teacher A's polynomial $P$ by a uniform permutation independent of the world. Keep the assignment hidden from both the teacher and the learner. They still know the full list of possible sites and how to calculate each law. Keep the 16 unrelated $Q$ targets out of the score.

**The minimum goes from 11 to 18 random labels per new task.** Both figures require at least 90% accuracy in each of the 224 families simultaneously with probability at least 99% over worlds and preparation. The teacher can send the same 8,064 bits in both cases. No test history carries over. A fixed but unknown permutation gives the learner no advantage over seeing a fresh anonymous family on its first encounter.

| Fresh labels with hidden assignment | Result |
|---:|---|
| 11 | Mean accuracy below 56.682%, even given the whole polynomial |
| 17 | Mean accuracy below 87.696%, which rules out the simultaneous target |
| 18 | Accuracy above 90.757% in every family in at least 99.975% of worlds |

The first two rows average over a uniform target and the world. The last row is a simultaneous guarantee. These are bounds, not estimates of the optimal accuracy at each label count. The visible-site baseline follows from the eight-dimensional rank calculation in [Inheritance](INHERITANCE.md).

## What must the learner distinguish?

Teacher A's 16 observed values determine $P$. For each of the 224 possible sites $i$, the learner can compute the corresponding affine map $F_i$ and list its 256 switch vectors $(w,F_i(w))$. There are $N=57,344$ indexed candidates. Given the polynomial and the displayed name, each is equally likely before the fresh labels. This uses the independence of the permutation and the fact that the learner has seen no cross-task evidence about it.

Distinct sites have independent uniform affine maps. A duplicate vector requires the same $w$ and the same 56-bit value. A union bound puts the chance of any duplicate below $9$ in $10^{11}$, since it is at most $\binom{224}{2}256/2^{56}$. Charge this event as failure where necessary.

Subtract the first label from the rest and from the test. The fair reversal is gone, leaving $t=m-1$ independent uniform linear measurements and a fresh uniform question. Each false candidate survives if its difference from the truth is annihilated by every measurement.

## Why 11 and 17 fail

Fix distinct candidates. With 11 labels there are at most $2^{10}$ possible difference transcripts for any fixed masks. In a transcript containing $k$ candidates, the expected absolute sum of their test signs is at most $\sqrt k$ by orthogonality. Sum over transcripts and divide by $N$. Accuracy is at most $(1+\sqrt{2^{10}/N})/2$, plus the duplicate probability.

Write $F$ for the number of false survivors and $u=2^{-t}$. Distinct nonzero binary differences are pairwise independent under random measurements. Hence

$$
a=\mathbb EF=(N-1)u,\qquad b=\mathbb E\binom F2=\binom{N-1}{2}u^2.
$$

At least one false candidate survives with probability at least $a-b$. Conditional on the transcript, survivors have equal posterior weights. Even if an oracle reveals the true candidate together with a uniformly chosen other survivor, in random order, the two disagree on half the new questions. Conditional error is therefore at least one quarter whenever a false candidate survives. At 17 labels the resulting upper bound on mean accuracy is 87.6952%, rounded up. A 99% chance that all families achieve 90% would require a mean of at least 89.1%.

## Why 18 suffice on all sites together

Use the survivor if unique. For two survivors break ties fairly. For three take a majority. Otherwise guess. Fix the world, true site and switch vector. When one or two wrong candidates survive, the fresh-question error is one quarter. In the two-false case, the two disagreement bits are independent. For three or more false survivors the error is one half. Put $c=\mathbb E\binom F3$. By inclusion and exclusion,

$$
\mathrm{error}=\tfrac14[\Pr(F\ge1)+\Pr(F\ge3)]\le(a-b+2c)/4.
$$

A triple of distinct false differences has rank three unless its XOR is zero. Each dependent triple corresponds to four distinct candidates, including the truth, with zero XOR. Let $D$ count these triples for the fixed truth. Then

$$
c=\binom{N-1}{3}u^3+D(u^2-u^3).
$$

**Within one site** the 256 vectors form an affine space. There are exactly $255\cdot254/6$ dependent triples for each truth. Two other distinct points force the fourth, and each unordered triple is counted six times.

**Across sites** let $Z$ count all unordered zero-XOR quadruples using at least two sites. Any three indexed candidates fix the fourth input $w$ and leave at most 224 choices of its site. Each quadruple is counted four ways. For any such cross-site quadruple with distinct indices, some site contributes one or two of the points. Its output contribution is a uniform 56-bit string independent of the other sites, even for two points because their inputs differ. At most four maps are involved, so the independence property from Breadth suffices. Thus

$$
\mathbb EZ\le \binom N3\frac{224}{4\cdot2^{56}}<0.02443.
$$

By Markov's inequality and the duplicate bound, with probability above 99.975% the points are distinct and $Z\le100$. In each such world **every** truth has $D\le255\cdot254/6+100$. Substituting $t=17$ gives accuracy above 90.757% for each truth. This is sufficient for every family and every permutation. The procedure may enumerate all 57,344 candidates. No claim is made about optimal execution cost.

## What to test

Score the same new tasks with meaningful names and again after an unknown random renaming. Also run a third condition in which the learner can accumulate evidence about the names across tasks. The second condition prices identification from a single task. The third measures whether the learner can recover a useful assignment and reuse it. The seven-label difference applies only to this construction.

Run `python3 -B check_hidden_sites.py`. It checks the bounds using exact rational arithmetic and enumerates all 4,369 measurement histories up to length three on a small example, with six possible truths and 16 test masks. This is an extension of the counting argument in [Discovery](DISCOVERY.md).
