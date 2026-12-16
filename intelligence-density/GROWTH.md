# How much cheaper can a machine become if we spend more to discover it?

*Research note · 16 December 2026 · Fixed capability, variable operating cost*

The unit of deployment matters. A small inherited program can build a large machine. A large machine can touch very little of its memory per answer. These three quantities can move in different directions.

Two calculations give different answers to the proposed law $C^*(T,p)=C_{\min}(p)+aT^{-\alpha}$.

1. In a standard empirical model of language-model training, the formula follows locally. The exponent equals the **data exponent** under specified assumptions.
2. In an exactly solvable decision problem, one round of search gives exponent 1, two rounds give 2, and fully sequential search gives exponential improvement in the rate of expensive calls. Once we charge for reading the grown machine, its storage can limit that improvement.

The second calculation gives a lower bound for every measurable encoding and a matching order of growth. It concerns one comparison task. The exponent is not an estimate for brains or neural models.

## What the biological analogy suggests measuring

In [Shuvaev et al., Fig. 3 and accompanying text](https://zadorlab.cshl.edu/wp-content/uploads/sites/59/2024/09/shuvaev-et-al-2024-Encoding-innate-ability-through-a-genomic-bottleneck-.pdf), small networks generated the weights of a nine-layer CIFAR-10 network. The 92-fold reduction compares parameter counts in the inherited and expanded representations. The generated model started at 76% accuracy against 10% for random initialization and 89% after full training. The authors found a head start on CIFAR-10. Subsequent learning proceeded at a similar rate. On SVHN the benefit depended on which layers transferred. Some early layers helped, while the last two hurt. No 92-fold reduction in inference energy follows from this experiment.

The often cited [roughly 20 watts](https://www.ncbi.nlm.nih.gov/books/NBK28194/) measures whole-brain metabolic power. To compare two machines at fixed capability we also need task frequency, latency and idle consumption. Power alone does not specify energy per correct answer.

Use these budgets before collapsing them to a single cost.

| Stage | Charge |
|---|---|
| Discovery $T$ | All runs, failed candidates, teacher training, evaluations, architecture search |
| Inheritance $G$ | Bits transmitted to build a new instance, including any specialized decoder or generator |
| Development $D$ | Construction, expansion, writes, local compilation and setup |
| Lifetime learning $L$ | Experience and adaptation work after construction |
| Adult capacity $M$ | Resident state and separately reported peak working memory |
| Operation $C$ | Expected cost per decision, including reads, compute, retries and any external evaluator |

Choose the learning protocol **before** drawing a hidden law or future project. Otherwise a protocol can contain the desired answer at the start. Freeze the input distribution and what the learner can observe. Specify a success target and a deadline. Minimize $C$ at fixed $(T,G,D,L,M)$ and fixed capability. A claim about size should minimize $M$ or $G$ at a specified $C$. The choice of objective changes the optimum.

If one discovery effort serves $A$ adults, each answering $Q$ questions, a useful second objective in common energy units is

$$
C_{\rm total/answer}= C + \frac{D+L_{\rm work}}{Q} + \frac{T}{AQ}.
$$

Charge storage and idle power where applicable. This accounting explains why spending a great deal on discovery can be rational when the result will be deployed many times.

## 1. Inverting a familiar empirical loss model

Assume a fixed family of dense models with parameter count $N$, training tokens $D_{\rm tok}$, training compute $T=\kappa N D_{\rm tok}$, and loss

$$
\mathcal L=E+A N^{-a}+B D_{\rm tok}^{-b}.
$$

This is the form of [Hoffmann et al., Eq. 10](https://arxiv.org/pdf/2203.15556#page=25). Fix target loss $E+\delta$ with $\delta>0$. The smallest feasible continuous model is the smaller root of

$$
A N^{-a}+B(\kappa N/T)^b=\delta
$$

when feasible. Its infinite-data limit in this model is $N_0=(A/\delta)^{1/a}$. Write $y=N/N_0$ and $z=B(\kappa N_0/T)^b/\delta$. Then $y^{-a}+zy^b=1$. At $z=0,y=1$ the derivative with respect to $y$ is $-a$. Implicit differentiation gives $dy/dz=1/a$ there. Therefore

$$
N^*(T)=N_0+\frac{B N_0(\kappa N_0)^b}{a\delta}T^{-b}+O(T^{-2b}).
$$

If inference cost is locally proportional to $N$ or has a smooth positive derivative at $N_0$, the cost above the limit has exponent $b$. The original fit used $b=0.28$. Under that fit, multiplying training compute by ten would multiply the **remaining excess** by approximately 0.525. If the limit were 100 units and cost were 110, the first-order estimate would be 105.25.

This is conditional algebra. [A replication attempt](https://arxiv.org/abs/2404.10102) found different fitted parameters. [Sardana et al.](https://proceedings.mlr.press/v235/sardana24a.html) examine inference demand and overtraining. [Busbridge et al.](https://proceedings.mlr.press/v267/busbridge25a.html) study compute allocation in distillation. The inversion assumes the fitted form continues into the high-data regime, uses one successful training run, and targets loss. It does not estimate a floor for verified coding tasks. If architectures change, the envelope of several curves can have kinks and different limits. The cost of looking for those architectures must enter $T$.

## 2. A search problem with an exact solution

A slow reference program accepts a scalar input $x$ exactly when $x\ge\theta$. The hidden cutoff $\theta$ and each future input are independent uniform draws on $[0,1]$. Draw the cutoff **once** and keep it for every stage. The learner knows the rule family but has no direct access to the cutoff.

* Discovery can run $T$ tests against the reference program in at most $r$ rounds. Test positions within a round are fixed before its results arrive. Later rounds can depend on earlier results. The budget applies on every search path.
* A child receives at most $G$ bits from discovery. It can make $L$ additional sequential lifetime tests on the same cutoff. It constructs at most $M$ bits of adult state.
* A new question arrives after the adult state is fixed. The adult can answer directly or call the reference at extra cost. No information from one deployment question carries over to the next.

The budget counts calls to the reference. The number of floating-point operations per call is unspecified. The learner may freely choose test positions. The fixed development procedure, arithmetic, input access, addressing and initial writes are free. Neither a real-valued test position nor any external state may carry learned information to the child or adult outside the stated bit budgets. The model assumes that the reference is available and that its cost and latency are acceptable on the questions routed to it.

### Search capacity

Write $T=qr+s$, $0\le s<r$, and define

$$
H_r(T)=(q+1)^{r-s}(q+2)^s,\qquad
J=2^L\min(2^G,H_r(T)),\qquad K=\min(2^M,J).
$$

The optimum can distinguish at most $K$ final states. It can implement $K$ equal intervals of cutoff values.

**Proof.** One batch of $t$ ordered comparisons has at most $t+1$ possible outcomes. The maximum number of leaves satisfies $H_r(T)=\max_{0\le t\le T}(t+1)H_{r-1}(T-t)$ with $H_0(T)=1$. Moving one test from a round with at least two more tests than another increases the product. Balanced rounds attain the displayed formula. A tree with this capacity can distinguish any prescribed ordered partition up to that size. Assign each branch a consecutive block of target cells no larger than its remaining capacity and test the boundaries. Combine up to $2^L$ consecutive cells within each inherited message, then refine by binary search. The adult stores the final index. Expansion alone cannot increase the number of distinguishable states.

This uses the standard ordering idea behind [search in rounds](https://arxiv.org/abs/2012.00738). The next step applies the resulting partition to the cost of future decisions.

### Exact result when the expensive call dominates

Let $p$ be the minimum average accuracy. First count only the fraction $F$ of questions requiring an expensive call. Calls always give the correct answer. A fixed baseline cost $C_0$ and surcharge $\Delta$ give $C=C_0+\Delta F$. The optimum is

$$
\boxed{F^*(p)=\left[\frac{1}{K}-2\sqrt{\frac{1-p}{K}}\right]_+}
$$

where $[u]_+=\max(0,u)$. Thus perfect answers require a fraction $1/K$ of expensive calls. For any fixed $p<1$ they become unnecessary once $K\ge1/[4(1-p)]$. At 99% accuracy, 25 states suffice.

**Proof for arbitrary encodings.** Fix independent random coins. A state corresponds to a measurable subset $S$ of cutoff values with length $w$. Conditional on that state the cutoff is uniform on $S$. The future input lands in $S$ with probability $w$. Given that it does, its rank within $S$ is uniform on $[0,1]$, even if $S$ is disconnected. For rank $u$ the best direct answer errs with probability $\min(u,1-u)$. If the conditional call rate is $f$, the best possible use of those calls inside $S$ removes the middle fraction $\min(f/w,1)$ of ranks. Integrating the remaining two triangles gives a conditional error of at least $(w-f)_+^2/(4w)$. Outside $S$ we have given the learner zero error for free.

Let $W$ be the length of the random occupied state, with the coins included in the conditioning. Then $a=\mathbb E W\ge1/K$ because each partition has $\sum w^2\ge1/K$. Cauchy–Schwarz gives average error at least $(a-F)_+^2/(4a)$. This expression increases with $a$ when $a>F$. Solving for $F$ gives the lower bound. Equal contiguous intervals, a direct answer outside the interval and calls on the central part inside it attain equality for the minimum call rate.

The case of perfect accuracy resembles the rate of cache misses. Allowing a small error changes the qualitative behavior. A curve may meet its floor at a finite budget.

### Same task, different exponent

Set $p=1$, $L=0$ and allow sufficient inherited and adult bits.

| Feedback available during discovery | Optimal expensive-call rate | At $T=12$ |
|---|---:|---:|
| One batch | $1/(T+1)$ | 7.6923% |
| Two balanced batches | $1/H_2(T)$ | 2.0408% |
| Three balanced batches | $1/H_3(T)$ | 0.8000% |
| After every test | $2^{-T}$ | 0.0244% |

At fixed $r$ the rate is asymptotic to $(r/T)^r$. The task, number of tests and required accuracy are the same. Twelve sequential tests permit 4,096 distinct outcomes. Twelve simultaneous tests permit only 13. This is a comparison at fixed total work. Sequential tests can take more wall time.

With $G=8$ inherited bits, 12 sequential discovery tests and no further observations, growing any amount of adult memory cannot get below $1/256$. Four lifetime tests can recover the missing factor of 16, provided $M\ge12$. This statement depends on the cutoff remaining the same.

## 3. The operating cost of the grown machine

Now require **zero error almost surely** and charge one unit for each adult memory bit read. A reference call adds $\Delta>2$ units. The decoder may choose addresses adaptively from $x$ and prior reads, and can call the reference immediately. Let $R$ be the number of reads before the answer or call. The new objective is $C=\mathbb E R+\Delta F$. Keep $J$ from Section 2. For $M\ge1$,

$$
\boxed{C^*-\tfrac54=\Theta_{\Delta}\left(\frac{1}{M+1}+\frac1J\right).}
$$

Here the constants depend on the fixed price of a call. The floor $5/4$ refers to this continuous task and this cost model in the limit of unbounded information and storage. It is not the floor with fixed $G,L,M$.

### Lower bound, allowing nonlinear storage and adaptive access

Fix the coins and input $x$. The label changes when $\theta$ passes $x$. A decision that uses no reads must call the reference except on a null set of inputs. A decision that stops after the first read with a direct answer on **both** branches would need that bit to encode precisely the split at $x$, up to complementation and null sets. Each bit can do this for at most one $x$. Finitely many such exceptional points have probability zero.

Thus at most one branch can finish directly after one read. Its probability is at most $u=\max(x,1-x)$. This already gives cost at least $2-\mathbb E u=5/4$ since every other path costs at least two units.

There is also a finite-memory penalty. For each of the $M$ bits take the larger of its two branch probabilities over the hidden cutoff. Add $1/2$ to this list as a free option. The mass of a branch that stops directly is at most the largest list entry no greater than $u$, denoted by $l(u)$. Smaller branches have mass at most $1/2$. The input makes $u$ uniform on $[1/2,1]$. The list creates at most $M+1$ gaps with lengths $h_i$ totaling $1/2$. Integrating with density two gives

$$
\mathbb E[u-l(u)]=\sum_i h_i^2\ge\frac{1}{4(M+1)}.
$$

A path that uses the reference costs at least $\Delta$ and hence pays at least $\Delta-2$ beyond the two units already counted. Apply $F\ge1/J$ from Section 2. The result, also valid after averaging over coins, is

$$
C\ge\tfrac54+\frac{1}{4(M+1)}+\frac{\Delta-2}{J}.
$$

### Construction

Let $b$ be the largest power of two at most $\min(M+1,J)$. For $b\ge2$ identify the cutoff cell $i$ in $b$ equally spaced cells. Development writes $b-1$ binary flags, one for each internal boundary $t$, indicating $i<t$. This representation is called a thermometer code.

If the query is in cell $j$ (numbered from zero), read the boundary flag that can certify the more likely side first. In an interior cell this resolves the case $i<j$ or the case $i>j$, whichever has more cells. If it fails, read the other boundary. In an end cell one flag suffices. Call the reference only for $i=j$.

The probability of a second read for an interior cell is $\min(j+1,b-j)/b$. Sum over the interior cells and add the first read. The result is

$$
\mathbb E R=\tfrac54+\frac{1}{2b}-\frac{2}{b^2},\qquad F=1/b.
$$

This proves the upper bound since $b>\min(M+1,J)/2$. When $b=1$ always call the reference. The encoder uses $\log_2 b$ bits of learned information. The adult uses $b-1$ bits. No new information appears during expansion.

### An exponent limited by three resources

For fixed $r$, take $G=\lfloor\gamma\log_2 T\rfloor$, $L=\lfloor\ell\log_2 T\rfloor$ and $M=\lfloor T^\mu\rfloor$ with nonnegative exponents. Then the theorem gives the exact order

$$
C^*-\tfrac54=\Theta_{\Delta}(T^{-\alpha}),\qquad
\alpha=\min\{\mu,\ell+\min(\gamma,r)\}.
$$

If the inherited and lifetime budgets allow it, doubling the number of feedback rounds from one to two can change the exponent. If adult storage grows only as $T^{1/2}$, both designs are limited to exponent $1/2$. If $M$ grows as $\log T$ and the information term decays polynomially, the excess decays only as $1/\log T$. For fixed zero exponent the result says the gap to the **unconstrained** floor stays bounded away from zero. It does not estimate the rate of approach to a different constrained floor.

This is one reason to measure adult size, inherited size and active work individually. At perfect performance a total cost within $\epsilon$ of $5/4$ requires $M+1=\Omega(1/\epsilon)$ adult bits, yet only $\Theta(\log(1/\epsilon))$ learned bits are needed if the search capacity is sufficient. The construction matches both orders simultaneously at fixed $\Delta$.

**What if a few errors are permitted?** [The positive-error extension](ERROR.md) fixes the cost target and varies the mean error allowance $\varepsilon$. Reaching $5/4$ takes capacity $\min(M+1,J)$ of order $\varepsilon^{-1/3}$. Reaching any fixed cost in $[1,5/4)$ takes order $1/\varepsilon$. With unlimited finite budgets the cost tends to one as positive error vanishes. Requiring perfect answers from the outset gives $5/4$.

## 4. How much should development expand?

Represent $K=2^k$ equally likely cutoff cells using $k$ learned bits. Turn the first $h$ bits into $b-1$ boundary flags with $b=2^h$. Keep the other $k-h$ bits as binary digits. Use the preceding strategy to compare the coarse cells. If they agree, compare the remaining bits most significant first until they differ. Call the reference only if the full cells agree.

The coarse cells match with probability $1/b$. Conditional on this event, each additional binary comparison has probability $1/2$ of ending the search. Thus

$$
M=b-1+k-h,\quad
\mathbb E R=\tfrac54+\frac{5}{2b}-\frac{2}{b^2}-\frac{2}{K},\quad F=1/K.
$$

For $k=12$, each layout answers perfectly with the same reference-call rate of $1/4096$.

| Bits expanded $h$ | Adult bits | Mean bit reads | Worst bit reads |
|---:|---:|---:|---:|
| 1 | 12 | 1.999512 | 12 |
| 4 | 23 | 1.397949 | 10 |
| 6 | 69 | 1.288086 | 8 |
| 12 | 4,095 | 1.250122 | 2 |

The last 4,026 bits save about 0.038 reads per decision on average. If writing each additional bit costs one read-equivalent, and all other setup and idle costs are equal, the 69-to-4,095 expansion needs roughly 106,000 decisions to repay the extra writes. A strict per-query deadline could favor the largest layout sooner. This example charges each read equally and ignores address selection costs, word size and cache effects. It is not a hardware benchmark.

For growing $k$ take $b$ a power of two near $\sqrt k$. Then $M=k+O(\sqrt k)$ and $\mathbb E R=5/4+O(1/\sqrt k)$ while keeping $F=2^{-k}$. A vanishing fractional increase in the number of stored bits is sufficient to approach the limiting mean read cost. The denominator in the $1/M$ bound reflects a faster rate of approach when more expansion is allowed.

## 5. A falsifiable PGI experiment

Use the same fresh, independently graded projects for all candidates. Fix the target accuracy per task family and a latency limit. Give a fast local program the choice of answering or invoking an expensive reference. Measure the reference's actual error, including correlated mistakes. A reference model cannot be assumed exact. One first task can use a deterministic ledger evaluator as the reference.

1. Train or search over small inherited programs at several total budgets. Include failed attempts, data generation and teacher work. Keep a separate set of projects for choosing which candidates to retain.
2. At each budget, expand each retained program into several adult layouts. Compare direct evaluation, partial precomputation and a fully materialized representation. Record inherited bytes, setup cost, peak memory, energy per question, latency and calls to the reference.
3. For each budget report the cheapest system meeting the target with uncertainty on held-out projects. An observed winner is an upper bound on the optimum. Test a power law with a floor against exponential decay, a plateau and changes of regime on larger budgets held out from fitting.

Two effects can then be distinguished. A better generator may move the size versus work curve at fixed capability. More expansion of the same generator may only select a different point on that curve.

## Checks and limits

Run `python3 -B check_growth.py`. It verifies the search recurrence on 990 budget pairs, enumerates all 4,140 partitions of eight equal intervals at three call prices, checks each first-bit function on that grid, and compares all pairs of cells for 45 grown layouts through 512 cells. It also checks the local loss expansion numerically. For the four 4,096-cell layouts it also compares the formulas to an independent count over coarse cells and the binary comparison tree. These finite checks cannot establish publication priority or estimate a scaling exponent for AI. No model training was performed.

Related work includes [active learning with abstention](https://ieeexplore.ieee.org/abstract/document/9435772/), [scaling laws conditioned on architecture](https://proceedings.iclr.cc/paper_files/paper/2026/hash/dd2eb5250696753ea37141bbd89bb569-Abstract-Conference.html) and [AlphaDev's search for sorting programs](https://www.nature.com/articles/s41586-023-06004-9). The threshold problem counts informative queries. The general problem of allocating literal training FLOPs across unsuccessful architectures, development and deployment remains open here.
