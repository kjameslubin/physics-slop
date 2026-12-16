# When does solving one problem make the next one easier to learn?

*16 December 2026 · [Two problems](SELECTION.md) · [Guide](INDEX.md)*

A correct component can serve two purposes. The learner can reuse it in an answer. It can also hold that component fixed to find out which of the remaining choices failed a test. In the second role it changes the information available for learning.

Here is one comparison in which the final exam, the hidden choices, the memory limit, and the entire original set of practice problems stay fixed.

| With 96 inherited bits | Original practice problems | Add six practice problems |
|---|---:|---:|
| Available types of practice problem | 43,435 | 43,441 |
| Verdict per trial | 1 bit | 1 bit |
| Possible new exam questions | 130,305 | 130,305 |
| Trials to reach 90% mean exam success | More than $2^{56}$ | At most 2,181,843,385,860 |
| Mean exam score at the smaller trial budget | At most 75.001% | 100% |

The ratio exceeds **33,000**. The six additions supply no answers and no extra inherited bits. They let the learner use information it already has to get a more useful verdict. The large counts illustrate a power of the alphabet size. They are not time estimates for real machines.

## Experiment

There are $n$ components. Each has an independent uniform choice $X_v$ from an alphabet of size $q$. Each practice problem specifies a subset $e$ of components. The learner supplies a proposed value for every member. A verifier returns one if and only if all are correct. Every trial counts. A problem can be tried many times. Let $H$ be the public set of allowed subsets, with every component present at least once.

The teacher knows $X$ and sends one of $K=2^G$ possible messages. Practice follows. The final test gives no feedback. The main theorem requires recovery of all $n$ values. For the table we weaken this to the mean score on a **uniform unordered pair**, requiring both values. Practice always uses triples. A learner can never submit a pair during practice.

Working memory, planning, and the program are free. Keeping the final answers in a table costs $n\log_2 q$ bits when $q$ is a power of two. Both systems have that space. There is no feedback channel other than checking a proposed solution. This is improvement by active practice with a fixed external verifier. It makes no claim about the improvement of source code without outside evidence.

## A general tradeoff between inherited memory and practice

Fix $H$ as $q$ grows. For any sequence of problems covering all components, let $k_i$ count the components appearing for the first time in problem $i$. Discard steps with zero new components. For $\alpha\ge0$ define

$$
C_H(\alpha)=\min_{\text{covering orders}}\ \sum_i (k_i-\alpha)_+,\qquad
(x)_+=\max(x,0).
$$

**Theorem.** For a trial budget of at most $q^{\alpha+o(1)}$ and any fixed positive probability of recovering every value, the least leading coefficient of $G$ in units of $\log_2 q$ is $C_H(\alpha)$. The upper bound works in every world. Below this coefficient by a fixed amount, the chance of complete recovery tends to zero. Arbitrary functions of the whole world are allowed in memory. Practice can depend on every previous verdict.

**Construction.** Follow a minimizing order. Partition the $q^{k_i}$ tuples of new values into bins of at most $\lfloor q^\alpha\rfloor$ each. Inherit the true bin index at each step. The previously learned components complete the rest of the proposed answer. Test the candidates in the bin. There are at most $n$ steps, so $nq^\alpha$ trials and $C_H(\alpha)\log_2 q+O_H(1)$ bits suffice.

**Why failures and clever encodings cannot beat the exponent.** Fix random tapes. Append at most $|H|$ trials to the actual run to submit every restriction of the learner's final proposed solution. If the full solution is correct, the successful trials now cover every component. Write $L=t+|H|$.

For the proof, let an observer maintain a set of exposed values. At each trial let $k$ count the components outside that set. If $k\le\alpha$, the observer exposes the whole scope even on failure. If $k>\alpha$, the observer exposes the scope only on success. Record just the indices of those latter successes. There are at most $n$. The learner still receives just the verdict.

Fix one proposed message and one proposed list of $h$ such indices. Simulate the algorithm on an independent uniform world without conditioning on the proposed message or on any earlier failure.

1. At a trial with $k\le\alpha$, expose its remaining values to the simulator. Add them permanently to the exposed set and return the true verdict.
2. At a trial with $k>\alpha$, return a failure unless its index is listed. At a listed index require the proposed answer to be correct. Only then add the new values. If a listed index has $k\le\alpha$ or if any requirement fails, reject the simulation.

An actual successful run has a consistent list and hence a matching simulation. The simulation may also accept extra runs because an unlisted failure is forced. This only enlarges the upper bound.

At each required success the $k$ unexposed symbols are independent uniform, as no forced failure inspected them. The conditional probability is at most $q^{-k}$. The enlarged set grows only by whole problem scopes. On every path ending in coverage, the sum of the $k$ at listed steps is at least $C_H(\alpha)+h\alpha$. To justify multiplying bounds with varying $k$, force the fresh values at each required success to equal the guesses and weight that branch by $q^{-k}$. Average over all other draws. A conflict with an exposed value has weight zero.

Summing over messages and lists gives the finite bound

$$
\Pr(\text{full recovery})\le K q^{-C_H(\alpha)}
\sum_{h=0}^n {L\choose h} q^{-h\alpha}.
$$

The sum is $q^{o(1)}$ at the stated budget. This also explains why a negative verdict cannot be treated as an independent bit about the solution. ∎

At $\alpha=1$ each practice problem with just one new component is affordable. The minimum cost $C_H(1)$ equals the minimum number of initially known components from which repeated completion of one missing component can reach all the others. For one direction, give the learner $k_i-1$ new values at each step of an optimal order in advance. For the reverse direction, start with a minimum such set and perform its completion order, adding any remaining scopes at the end. Each step charges at most the number of initially supplied components it touches for the first time. This is the familiar spreading-set problem for triples. The theorem above also covers fractional information across components and noninteger trial exponents.

## Two ways to organize the same amount of practice

Use $n=2^d-1$ for $d\ge4$. Each of the following designs has $M=n(n-1)/6$ triples. Each component occurs $(n-1)/2$ times. Every pair occurs together exactly once. These are Steiner triple systems. The public incidence designs differ. The hidden component values have no algebraic relations.

**Projective design.** Label the components by the nonzero binary vectors of length $d$. Each triple is $\{u,v,u+v\}$ for $u\ne v$. Linear algebra is used only to specify which problems are available. It gives no way to compute the third answer from the first two.

**Cyclic construction.** Write $s=2^{d-1}-1$. Split the components into $s$ old points and $s+1$ new points. Use a projective triple system on the old points. Label the old points by residues modulo $s$. Separately label the new points by the same residues plus $\infty$. For each old $i$, add triples consisting of that point and one pair from the matching

$$
\{\infty,i\},\qquad \{i+x,i-x\},\quad 1\le x\le(s-1)/2 .
$$

Each old point pairs every new point exactly once. Two finite new points have a unique midpoint modulo odd $s$. This proves the required pair counts. With old points 0, 1 and new point $\infty$ known, all new points can be learned one at a time. The two matchings form a single cycle. Starting at $\infty$ and alternating them gives $0,2,-2,4,-4,\ldots,1,\infty$ modulo $s$. Then use each pair $\{\infty,i\}$ to learn the corresponding old point.

For $1\le\alpha\le2$ the **exact leading costs** are

| Design | $C_H(\alpha)$ | With three symbols of advice, least trial exponent |
|---|---:|---:|
| Projective | $(3-\alpha)+(d-2)(2-\alpha)$ | $2-2/(d-1)$ |
| Cyclic | $(3-\alpha)+(2-\alpha)$ | $1$ |

**Proof.** In the projective case the first triple adds two dimensions. A later triple adding one dimension has at least two new points. A triple adding two has three. Its cost $3-\alpha$ is at least $2(2-\alpha)$ in this range. Conversely start with a line, extend by one basis direction at a time using a line through an old point, then fill its span by one-point completions. In the cyclic case the first two distinct triples must add at least three and two points, respectively. Take the two triples through new $\infty$ and old 0 and 1. The cycle then completes everything. For $\alpha<1$ every covering order costs strictly more than its cost at 1 because at least one step has positive size. ∎

The geometric threshold at $\alpha=1$ has prior theory. See [Nagy and Szemerédi on spreading sets](https://arxiv.org/abs/2103.00922) and [doubling constructions for triple systems](https://people.smp.uq.edu.au/DianeDonovan/research/doub-trip.pdf). The information bound explains exactly how reductions in inherited bits change the exponent of practice effort in this verifier model.

### Six extra problems and the finite exam bound

Use the projective design with $d=9$, $q=2^{32}$ and $K=q^3$. For an upper bound give the learner $X_{e_1},X_{e_2},X_{e_3}$ at three basis points. Add the six practice problems $\{e_1,e_2,e_i\}$ for $4\le i\le9$. Each costs at most $q-1$ trials. Now every basis point is known. Use the original triples to fill the rest by increasing Hamming weight. Total cost is at most $(511-3)(q-1)$.

Six is minimal for the **linear trial exponent and complete recovery** at this advice size. In any covering order, a projective triple increases rank by at most $(k_i-1)_+$. Any other triple increases it by at most $k_i$. Thus $r$ extra triples give $C_H(1)\ge d-r$. Three symbols require $r\ge d-3$. The sharp finite comparison below is against the original design.

To bound **mean pair performance** in the original design, give the simulator every value in the span of all successful triples as soon as that span grows. Record the times at which a positive verdict raises the rank. A gain of $l$ dimensions requires at least $l+1$ guesses outside the previous span. The first gain is two. There can be at most $d-1$ recorded indices. Simulate as in the theorem, using true verdicts inside the span and forced failures elsewhere except at the listed indices. A fixed list reaching full rank with $h$ gains costs at least $d+h$ independent matches. Therefore after $L$ trials,

$$
\Pr(\text{full rank})\le K\sum_{h=1}^{d-1}{L\choose h}q^{-(d+h)} .
$$

To convert an exam predictor into guesses for individual components, draw a uniform partner separately for each component. Keep that component's part of the predicted pair. The expected fraction $f$ correct is at least the pair score. Append one trial on every original triple with those guesses. This makes $L=t+M$. A fraction at least $1-3(1-f)$ of the triples must pass by regularity, with $f$ here the realized fraction of correct components. If $f>3/4$, more than a quarter pass. A proper subspace contains at most $255\cdot254/6$ triples, less than a quarter of $M$. Thus

$$
\text{mean pair score}\le\tfrac34+\tfrac14 K
\sum_{h=1}^{d-1}{t+M\choose h}q^{-(d+h)} .
$$

At $t=2^{56}$ the sum including $K$ is below $0.000024802$. This proves the table for any encoding of the 96 bits. Under identical inheritance of three whole basis values the separation still holds. The lower bound permits a better encoding if one exists.

## When can the learner practice in parallel?

Give the learner the same arbitrary message, but require it to submit **all** its trials before receiving any verdicts. For full recovery in a fixed triple system with three symbols of advice, the optimal exponent $\alpha_{\rm batch}$ satisfies

$$
\boxed{2-\frac{7.5}{n}\le\alpha_{\rm batch}\le2-\frac{4}{n-1}.}
$$

For $n=511$ the lower bound is 1.98532. The cyclic system needs exponent 1 with feedback. Even a perfect advance choice of all trials cannot obtain the adaptive exponent there.

**Lower bound.** Fix random tapes and a successful cell defined by the message and the subset of scopes on which at least one trial is correct. There are at most $K2^M$ cells. If recovery succeeds with constant probability, one cell contains at least $q^{n-3-o(1)}$ successful worlds. Draw a uniform world from this cell. Let $U$ be the union of its successful scopes. The coordinates in $U$ determine the entire response vector, since all other scopes had only failures. They therefore determine the recovered world within the cell.

Put the coordinates of $U$ first in any order. Write $a_v$ for each conditional entropy given earlier coordinates, in units of $\log_2 q$. Then $0\le a_v\le1$, $a_v=0$ outside $U$, and $\sum_v a_v\ge n-3-o(1)$. On any successful triple the three values lie in a list of at most $t$ candidates. The sum of the three $a_v$ is at most $\log_q t$ by conditioning. Put $b_v=1-a_v$ and $\delta=2-\log_q t$. We may assume $0\le\delta\le1$ for the proof, padding budgets below exponent one.

For each $v\in U$ choose one successful triple $\{v,i,j\}$. Then $b_i b_j\ge b_i+b_j-1\ge\delta-b_v$. For $v$ outside $U$, $\delta-b_v\le0$. The pairs $\{i,j\}$ used by different $v$ are distinct because each pair occurs exactly once. Thus

$$
n\delta-\sum_v b_v\le \sum_{i<j} b_i b_j
\le \tfrac12(\sum_v b_v)^2\le 4.5+o(1).
$$

**Upper bound.** Store one central value. The triples through it divide the remaining points into disjoint pairs. Distribute the other two symbols of advice equally among those pairs as partial bin indices. Submit all candidates for each pair simultaneously. Rounding costs only a constant factor for fixed $n$. All exponents here take $q$ to infinity first.

## What if even the component names are hidden?

In the cyclic experiment, shuffle the names of the $M$ practice problems. Do not tell the learner which components each uses. Keep a common ordering of the $n$ components. Each answer tuple lists its three values in increasing order of component index. The learner inherits just the three starting values. Repeatedly try two known values in any two positions of any problem, with an arbitrary candidate for the remaining position. Store each successful new value. Whenever the spreading process could advance, this exhaustive search can advance too. At most $n$ rounds of $6Mn^2q$ trials suffice. When all values are known, try the finitely many tuples of known values at every scope.

With probability at least $1-\binom n2/q$ all values are distinct. In that event the order of each pair appears in exactly one correctly recovered triple. Sorting by these comparisons identifies the index of every value, and hence solves all unseen pairs. This preserves exponent one at fixed $n$. It costs a large factor depending on $n$. The public common ordering and equality of repeated values still carry structure. Without a grounding convention an arbitrary permutation of all component names would be unidentifiable.

## Limits

The learner has a perfect external verdict, independent symbols and a unique accepted tuple for each problem. If the verifier identifies each wrong component, all systems here need at most order $nq$ trials without inherited advice. If the verdict is independently flipped with a fixed rate below half, repetition changes the efficient upper bounds by logarithmic factors and preserves the exponents. Multiple equally valid implementations with incompatible combinations are an important open case.

Run `python3 -B check_practice.py` for incidence checks, exhaustive small orders, the finite inequalities, and a small instance with hidden problem names.
