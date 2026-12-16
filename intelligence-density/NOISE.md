# What changes when one label in ten is wrong?

[Guide](INDEX.md) · [Exact sample proof](NOISE_PARITY.md) · [Finite checks](check_noise.py)

One bad observation can affect a single answer, every answer that uses a shared check, or the choice of a rule. The budgets for those three errors differ.

**The same 1,024 noisy labels can give at most 50.0153% accuracy to one learner and at least 99.9871% to another.** Both start at chance. The second inherits a 13 KiB description of how the task is generated. The [finite example and limit](NOISE_PARITY.md#6-a-sharp-transition-in-clean-prediction) explain why a shared rule can make such a large difference.

| Experiment | Clean evidence | Independent 10% errors |
|---|---:|---:|
| Best mean accuracy on unseen pairs of a long chain | 100% | Tends to 50% |
| Best mean accuracy on unseen pairs of a star, known convention | 100% | 82% |
| Probability of identifying a hidden convention from one triangle | 100% | 75.6% |
| Minimum stored bits for 90% mean accuracy, two checks / 32 checks | 2 / 20 | 2 / 32 |
| Minimum fresh labels for 90% mean accuracy, inherited / uninformed | 11 / 67 | **20 / 133** |

In the graph and parity experiments the noise affects training labels. In the storage experiment each stored bit flips independently **once per project**. The original fields remain clean. We score the true answers throughout. For an independently corrupted test label, accuracy becomes $\eta+(1-2\eta)P$ when clean accuracy is $P$. At 10% noise this reaches 90% only for a perfect clean predictor. With finitely many noisy parity examples both offsets always have positive posterior probability.

Write $\rho=1-2\eta$ for $0<\eta<1/2$. Define the error of a majority of $l$ independent votes with error $p$ by

$$
e_l(p)=\Pr[\operatorname{Bin}(l,p)>l/2]+\tfrac12\Pr[\operatorname{Bin}(l,p)=l/2],
\qquad u_l(p)=1-2e_l(p).
$$

Use a fair coin for a tie. Thus $e_0=1/2$ and $e_{2j}=e_{2j-1}$ for $j\ge1$, by conditioning on a uniformly deleted vote. Numerical results below use $\eta=1/10$.

## 1. Which cycles buy accuracy?

### A star is optimal among forests

Use the fixed, simple graph and uniform unseen pair of [the comparison experiment](README.md#2-what-can-the-observations-tell-us). First take the convention as known. Hidden instrument signs $X_i$ are independent fair signs. On edge $ij$ observe $X_iX_j E_{ij}$ with independent error signs of mean $\rho$. Allow the learner to keep and use all observations.

In a tree, the root sign and the clean edge products are independent fair signs. They specify every vertex sign and conversely. Thus even after seeing all noisy products, the errors on tree edges still have their original joint distribution. For vertices at distance $l$, the Bayes prediction multiplies the observed signs on the path. Its accuracy is exactly $(1+\rho^l)/2$. Cross-component answers remain fair.

Every unseen pair in a forest has distance at least two or is disconnected. The star attains the resulting ceiling on every unseen pair. For $n\ge3$,

$$
P_{\rm star}=\tfrac12(1+\rho^2),\qquad
P_{\rm chain}=\tfrac12+\frac{\sum_{l=2}^{n-1}(n-l)\rho^l}{2\binom{n-1}2}.
$$

At zero noise both equal one. At fixed positive noise the numerator is at most $n\rho^2/(1-\rho)$, so the chain tends to chance. At $n=100$ and 10% noise it gives 53.1004%, against **82%** for the star. Beating the star with distinct comparisons requires a cycle.

For **one designated unseen pair** with known convention, two independent cycles are necessary and sufficient for 90% at this noise rate. With only one cycle, a pair either has a unique path or two routes around the cycle between its attachment points. Any common tree segments contribute their own independent errors. On the cycle the two arc products are independent noisy votes conditional on the true product. The more reliable one wins disagreements, so the shorter route is optimal. Its total length is at least two. For sufficiency take three internally disjoint two-edge paths. Each votes with error $0.18$ and majority gives $1-e_3(0.18)=91.4464\%$.

### The convention needs an odd cycle

Now each clean label is $S X_i X_j$, as in [the hidden convention experiment](README.md#5-what-if-the-learner-has-to-infer-a-rule). The sign $S$ is independent and fair. In a bipartite graph changing $S$ and reversing the signs on one side preserves every observation. A star gives exactly 50% on unseen leaf pairs. On any cycle of length $l$ the product of observations is $S^l$ times the product of its errors. For an odd cycle this gives a vote for $S$ with error $(1-\rho^l)/2$.

A triangle therefore chooses the wrong convention with probability **24.4%**. A wrong convention reverses every prediction that uses it if we keep the local estimates fixed. Actual prediction errors can cancel. For the original design that replaces spoke $(1,n)$ by edge $(2,3)$, the exact best unseen accuracy is

$$
P_{\rm swap}=\frac12+
\frac{\binom{n-4}2\rho^5+2(n-4)\rho^3}{2\binom{n-1}2}.
$$

The clean training labels are independent fair signs. Each pair of ordinary leaves uses the three triangle labels and two spokes. For a pair joining vertex 2 or 3 to an ordinary leaf, a repeated label cancels, leaving three factors. Pairs involving the isolated vertex are fair. At $n=100$ the result falls from 98.9796% to **66.4144%**.

### How many votes protect the shared sign?

Take $s$ triangles sharing only their center, with any additional tree edges. The triangle products are conditionally independent. They contain all information about $S$. To see this, keep two spokes per triangle in a spanning tree. Its labels are uniform independently of $S$ and all errors. The spokes and cycle products recover the full data. Thus the exact best success is $1-e_s(0.244)$.

| Triangles | 1 | 3 | 5 | 17 | 19 |
|---|---:|---:|---:|---:|---:|
| Correct $S$ | 75.6000% | 85.0446% | 90.2711% | 98.9496% | 99.2574% |

**Five** are necessary and sufficient for 90%, **19** for 99% in this design. These are also the best counts among independent votes from separate odd cycles. Longer cycles have noisier votes, which one can simulate by degrading triangle votes.

Graph cycle rank $r=m-n+c$ counts edges outside a spanning forest, with $m$ edges and $c$ components. It does not count independent noise samples. For any graph, reveal the forest errors to the learner. Each remaining edge then supplies either an independent direct vote about $S$ with error $\eta$, or no information, according to the parity of its fundamental cycle. Thus $1-e_r(\eta)$ bounds success from above. At least **five** independent cycles in the graph-theoretic sense are necessary for 99% at 10% noise. On the other hand, take any number of triangles sharing a common edge and otherwise disjoint. All cycle products depend on $S$ through the same $S E_{\rm common}$. A spanning tree using that common edge gives the same sufficiency argument. Success is at most **90%** however many triangles are added.

### Protecting both parts of an answer

Even perfect knowledge of $S$ leaves two ordinary singly attached leaves at 82%. Extra cycles elsewhere cannot remove errors on their spokes.

For a designated pair give it $t$ internally disjoint two-edge paths. Attach $s$ separate triangles at one endpoint and use no other edges. The path products measure $X_iX_j$, and the triangles measure $S$. Within each path or triangle the other observations are independent fair coordinates given its product and the latent signs of interest. The two targets are independent. Their posterior means multiply. This gives the exact optimum

$$
P(t,s)=\tfrac12[1+u_t(0.18)u_s(0.244)],\qquad r=t-1+s.
$$

* For 90% mean accuracy alone the minimum rank in this design is **13**. The pairs $(t,s)=(5,9)$ and $(7,7)$ both work.
* If $S$ must also be correct with probability at least 99%, the minimum rank is **21**. Three paths and 19 triangles give **90.8308%** accuracy. The script enumerates every pair of counts through each claimed minimum.

### A bound for the original uniform test

For a single graph evaluated on **all unseen pairs**, a constant number of cycles cannot give 90% as $n$ grows. At 10% noise every fixed simple design with a nonempty test set satisfies

$$
2P_{\rm unseen}-1\le
\frac{(0.8n+0.288r)^2}{n(n-1)-2m}. \tag{1}
$$

Give the convention away. Delete vertices of degree zero or one repeatedly to get the 2-core. Outside the core assign each vertex weight $0.8$. Inside it use weight $u_d(0.1)$ for its **core** degree $d$.

For two nonadjacent core vertices reveal all other core signs. Each unknown sign then has independent noisy copies, one per incident core edge. Attached trees add no evidence about core signs. The optimal correlation for the product with this extra information equals the product of the two weights. For an outside vertex, the path to its attachment contributes at most $0.8$ in correlation. For two outside vertices on different attachments, the remaining correlation is at most one. For a core endpoint distinct from the other endpoint's attachment, revealing the attachment and all other core signs gives the bound for that endpoint. Within one attached tree, including its root, an unseen path has length at least two. Disconnected pairs have zero correlation. These cases bound each unseen correlation by the product of the assigned weights.

Now $u_d(0.1)\le0.8+0.144(d-2)$ for $d\ge2$. Check $d=2,3$ directly, and the right side exceeds one thereafter. The sum of excess core degrees is at most $2r$, since peeling preserves rank. Sum over ordered unseen pairs and bound by the square of the total weight. This proves (1).

Since $m\le n-1+r$, at $n=100$ at least **28** cycles are necessary. Asymptotically 90% requires

$$
\liminf r/n\ \ge\ (\sqrt{0.8}-0.8)/0.288=0.327872\ldots.
$$

For a simultaneous upper bound, use three hubs with all three hub edges. Join each of the other $n-3$ vertices to every hub. For $n\ge41$ add 19 disjoint leaf pairs. Each pair forms a triangle with the first hub. Use these triangles for one common estimate of $S$. All unseen pairs are leaf pairs. Use the majority of the three two-edge paths for their local products. The two estimates can share noise, so use a union bound. **Every unseen pair** has accuracy at least

$$
1-e_3(0.18)-e_{19}(0.244)>90.7037\%.
$$

The sign succeeds with probability 99.2574%. At $n=100$ this uses 313 edges, rank **214**. Thus the uniform-test requirement costs order $n$ cycles. The interval **28 to 214** brackets the minimum at 100 vertices. The exact counts for separate paths and triangles concern a different test.

## 2. How much protection does a reused bit need?

Use the [two workloads](REUSE.md#the-two-workloads) with 32 groups of 32 fair bits. Each answer is its own field XOR a check from another group. The check is that group's parity. In one workload two checks each serve 512 questions. In the other, 32 checks each serve 32. Let $h=2$ or $32$. A learner sees the project, writes $B$ bits, and receives those bits after independent flips. Each question permits the whole received summary and one clean original field. That address may depend on the summary and question. Computation is free.

Write $A$ for the fraction correct over the 1,024 questions for a fixed project and received state. Average any private per-question coins inside $A$. Reliability is $\Pr(A\ge0.9)$ over projects, preparation and storage faults. A recovered check is held fixed across all its uses. Public randomness, if any, is fixed for a project.

| At 10% stored-bit noise | Two checks | 32 checks |
|---|---:|---:|
| Minimum bits for $\mathbb E A\ge0.9$ | **2** | **32** |
| Reliability at one stored bit per check | 81% | 60.03059% |
| Chance of losing at least half the answers at that size | 19% | $1.2421\times10^{-8}$ or less |
| Minimum bits for 99% reliability with separate repetition | **14** | **102** |
| Minimum bits for 99% reliability with arbitrary coding | **11** | **57 to 72** |

The listed upper bounds for reliability also reach the mean target. Reuse improves the chance of passing the 90% threshold here, while increasing the chance of a severe failure. With one unprotected copy per check both workloads lose 102.4 answers on average.

### Mean accuracy for any code

For one stored copy of each check the count of wrong checks has law $\operatorname{Bin}(h,\eta)$. The fraction of wrong answers is that count divided by $h$. To see why fewer bits cannot reach the same mean at 10% noise, compare the real channel to a reference experiment in which the received string is uniform independently of the project. Keep all other operations unchanged.

Select one random question per check. In the reference experiment the $h$ error bits are jointly uniform. Indeed, freeze the received string, question choices and decoder coins. Even given the at most $h$ raw fields read, the selected true answers are independent fair bits. Each single answer uses 33 fields. Any XOR of two or more selected answers contains at least 62 fields, since each selected check is distinct and at most one selected field cancels per group. This is the rank argument in [Reuse](REUSE.md#a-lower-bound-that-allows-any-choice-of-field).

The relative entropy in bits between the full experiments is $B[1-H_2(\eta)]$, where $H_2$ is binary entropy. Passing to the error vector can only decrease it. The relative entropy of the error vector to uniform equals $h$ minus its entropy. Subadditivity and concavity bound that entropy above by $hH_2(1-\mathbb E A)$. Hence

$$
B[1-H_2(\eta)]\ge h[1-H_2(1-\mathbb E A)].
$$

At $\eta=0.1$ and mean accuracy at least 90%, $B\ge h$. Storing the checks attains equality. In particular the clean 20-bit lossy code for 32 checks cannot retain its original mean performance through this channel.

### Separate copies or independent estimates

Allocate $l_i$ copies to each check in advance. Decode each by majority once, with independent fair ties and guesses for omitted checks. If one can obtain independent noisy estimates of a check before storage, the same calculation prices **observations**. After voting, $h$ clean bits hold the decisions. For example a noisy answer XOR its own clean field provides one such estimate. Copying an already mistaken estimate cannot correct that mistake. A noisy stored bit that flips anew on every read would give a different law for $A$.

Set $p_i=e_{l_i}(\eta)$. Reliability is the sum of the coefficients of degrees 0 through $\lfloor h/10\rfloor$ in

$$
\prod_{i=1}^h(1-p_i+p_i z).
$$

Even positive counts can be reduced by one. For the remaining positive odd counts $l<j-2$, moving two copies from $j$ to $l$ weakly increases the chance both checks are right and decreases the chance both are wrong. The script checks these two rational inequalities for **every** such pair through 102. This improves the distribution of the number wrong for any fixed outcomes on the other checks. For each possible number of omitted checks, balance the rest as evenly as odd counts allow. This finite argument covers all smaller budgets. Extra bits may be ignored.

| Checks | Best reliability with one fewer bit | First allocation to pass | Reliability | Mean |
|---:|---:|---|---:|---:|
| 2 | 98.873535% | 7 each | 99.455144% | 99.7272% |
| 32 | 98.986710% | 29 triples and 3 groups of five | 99.064888% | 97.38225% |

Thus each shared check needs seven copies in the best two-check allocation. The 32-check system can tolerate three wrong decisions. It uses just over three copies per check.

### Two shared checks cost exactly 11 bits with joint coding

Encode the two checks and their XOR with multiplicities 3, 4 and 4. Choose the nearest of the four possible words. Both checks are right with probability **0.99256172688**. Getting even one wrong loses at least half the answers.

Could a more general decoder use its one field read to avoid recovering both checks? Fix a possible received string $y$ and any public coins. Use signs in this paragraph, so the correct answer is $X_i P_g$ on the 512 questions $I_g$ using check $P_g$. Let $f_i(X)$ be the expected signed output on question $i$ at fixed $y$. Set

$$
L_g=\sum_{i\in I_g} X_i f_i(X).
$$

A pass requires $P_gL_g\ge512-2(0.1)(1024)=307.2$ for **both** groups. Guess the checks from $y$ alone by the signs of $\mathbb E_X L_g$ under the original uniform project law, breaking zero ties by a fixed sign. On a pass, a wrong guess implies a one-sided deviation of at least 307.2 from that mean.

For deterministic probes each summand is constant, a signed $X_i$, or a signed $X_iX_j$. Discard constants and draw edges from $i$ to $j$, using a fixed $+1$ vertex for a single sign. Each vertex has at most one outgoing edge. Each undirected component therefore has at most one cycle, including possible parallel pairs. Removing one edge per cycle splits all edges between two forests. Within a forest the products are independent fair signs, even if one root is fixed. Cauchy–Schwarz on the two exponential moments and $\cosh x\le e^{x^2/2}$ give

$$
\mathbb E_X e^{\lambda(L_g-\mathbb E_X L_g)}\le e^{512\lambda^2}.
$$

A randomized probe is a mixture of deterministic probes. Jensen gives the same centered bound. Exponential Markov bounds either specified tail by $\exp[-307.2^2/(4\cdot512)]=e^{-46.08}<2^{-60}$. At ten bits, union over all $2^{10}$ candidate strings and two checks **before** the encoder chooses. The pass probability exceeds the success of the checks-only guess by at most $2^{11}2^{-60}$.

The two true checks are independent and uniform. Conditioned on them the project encoder is a randomized encoder for four messages. For any fixed decoder one best word per message suffices. For four words $c_i$ of length $B$, optimal success is

$$
\frac{1}{4\cdot10^B}\sum_{y\in\{0,1\}^B}9^{B-\min_i d_H(y,c_i)}.
$$

Complementing a column and permuting positions preserve the value. A constant column can be replaced with an informative column since the decoder could ignore it. Up to complementation there are four singleton cuts and three two-against-two cuts. Enumerate their multiplicities, sorting the singleton counts by relabeling messages. The exact maximum at ten bits is **0.9872048016**. Even the deviation allowance leaves this below 99%. The 11-bit construction proves the matching upper bound.

### Thirty-two checks with arbitrary coding

Here the global minimum remains open. The following bounds apply even when local computation is free.

**At least 57 bits.** Let $D$ count wrong answers on the 32 randomly selected questions in the reference experiment. Then $D$ is binomial with parameters $32,1/2$. Given a project and received state, $\mathbb E[D]=32(1-A)$. On a pass this is at most 3.2. Conditional Jensen applied to $(4-D)_+$ gives

$$
\Pr_{\rm ref}(A\ge0.9)\le
\frac{\sum_{i=0}^3(4-i)\binom{32}i}{0.8\cdot2^{32}}=\frac{7565}{2^{32}}.
$$

The ratio of real to reference probability for a noise pattern of weight $i$ is $2^B9^{B-i}/10^B$. To maximize real mass at this reference budget, fill noise patterns in order of increasing weight, allowing part of the final weight class. At $B=56$ the resulting upper bound is 0.985719667 or less. Shorter codes can be padded.

**At most 72 bits.** Pick $2^{23}$ independent uniform 32-bit centers. Use the index of the nearest center. For radii two and three, the expected fractions of uncovered source words are at most $e^{-529/512}$ and $e^{-5489/512}$ by the ball volumes. Since

$$
e^{-529/512}/0.5+e^{-5489/512}/0.0004<1,
$$

Markov and a union bound give a fixed set with at most half outside radius two and at most 0.0004 outside radius three.

Send the index using a random binary linear map from 23 to 72 bits and nearest-word decoding with uniform ties. Each nonzero difference maps to a uniform string. At error weight $i$ a competitor costs one if closer and at most one half in the union bound if tied. With $V_j=\sum_{l=0}^j\binom{72}l$ and $V_{-1}=0$, the expected error is at most

$$
\mathbb E_{i\sim\operatorname{Bin}(72,0.1)}
\min\left(1,(2^{23}-1)\frac{V_{i-1}+\binom{72}i/2}{2^{72}}\right).
$$

Linearity makes success identical for every index. Thus some fixed map has success $c>0.990414$. On correct receipt and a source distance at most three, at least 29 of 32 checks are correct. Reliability is at least $c(1-0.0004)>0.990018$. The mean is at least $c[1-(2+0.5)/32-0.0004]>0.9126$, charging all answers as lost on channel failure or distance above three. The large table of centers is fixed and free under this model. This is an existence bound on project bits.

## 3. What inheritance buys under label noise

In [Inheritance](INHERITANCE.md) and [Meta](META.md) a fresh fair eight-bit vector $w$ specifies the other 56 switches as $Aw+c$. A fresh fair bit $b$ reverses all answers. Give the informed learner the **correct** 504-bit map. The learner removes $v^Tc$ from a noisy label and uses mask $u+A^Tv$, which is uniform because $u$ is uniform. Without earlier knowledge, the random $c$ makes all 64 switches uniform in a single lifetime. The reduced problem in either case is

$$
y_i=q_i^Tx+b+e_i\pmod2,\qquad e_i\ \text{independent Bernoulli}(\eta).
$$

The prior on $x,b$ is uniform. Each training mask and the new test mask is independent and uniform. We do not charge for learning a noisy map in an earlier generation.

| Slope dimension | Noiseless labels for 90% | Noisy labels for 90% | Full affine rules |
|---:|---:|---:|---:|
| 8, inherited | 11 | **20** | 512 |
| 64, uninformed | 67 | **133** | $2^{65}$ |

**Why the old elimination step fails.** At zero noise, subtract label one from each subsequent label and the test. The remaining random equations admit Gaussian elimination. For positive noise the new errors are $e_i\oplus e_1$. Each has probability $2\eta(1-\eta)$ and distinct errors have covariance $\eta(1-\eta)(1-2\eta)^2$ by conditioning on $e_1$. At 10% these numbers are 0.18 and 0.0576. The test offset correction also contains $e_1$. Keep $b$ in the likelihood or integrate out the shared uncertainty exactly.

**What was proved.** The [finite sample proof](NOISE_PARITY.md) bounds the best prediction of one clean test answer. For each affine rule count its training disagreements $j$ and give it weight $9^{m-j}$. Sum weights by predicted test answer. Taking the larger sum is Bayes optimal. Maximum likelihood for a complete rule instead selects a single largest weight. Both can scan the same list. At 132 uninformed labels, the accuracy upper bound is **89.99717%**. At 133 the lower bound is **90.05226%**. All four comparisons with 90% use rational inequalities. No simulation or independent-rule approximation enters the thresholds.

### Where prediction changes sharply

Let $L$ count all unknown bits, including the offset. Each noisy label has channel capacity $C=1-H_2(\eta)$ bits. As $L$ grows, the best accuracy tends to 50% at fixed $m/L<1/C$ and 100% at fixed $m/L>1/C$. At $m=L/C+o(\sqrt L)$ it tends to **75%**.

For a finite comparison take 415 free switches and 256 determined by the shared affine map. The map reduces $L$ from 672 to 416 at a cost of $256\cdot416=106{,}496$ bits, or 13 KiB. With 1,024 labels, 10% noise and no limit on computation, the two accuracy bounds differ by more than **49.97 percentage points**. The [proof](NOISE_PARITY.md#6-a-sharp-transition-in-clean-prediction) bounds prediction directly, even when the complete rule is uncertain.

### A computational separation we can prove

Allow unlimited work on the masks. Given the training masks and test mask, choose **any one XOR of observed labels**, with an optional constant. This includes the usual prediction obtained by expressing the test mask in a basis of training rows. Let $j$ be the number of chosen rows. Averaging the hidden offset and slope kills the correlation unless $j$ is odd and the chosen masks XOR to the test mask. On a match the largest correlation is $\rho^j$.

For fixed training masks at most $\binom mj$ test masks have a representation using $j$ rows. Allocate the $2^d$ possible test masks to odd sizes $1,3,5,\ldots$ in that order, giving each size at most $\binom mj$ masks. Let $a_j$ be the resulting counts. This optimistic allocation maximizes correlation even if some subsets really lead to the same mask. Thus

$$
P_{\rm one\ XOR}\le\frac12+\frac{1}{2^{d+1}}\sum_{j\ \rm odd}a_j\rho^j.
$$

With inheritance and 20 labels the upper bound is **76.725%**. Without inheritance and with 133 labels it is **51.779%**. Bayes clears 90% in both cases. At zero noise this class of methods is optimal. At any fixed positive noise and $m=O(d)$ its best accuracy tends to 50%. For each fixed $J$, at most a polynomial in $d$ of the $2^d$ masks can use $J$ or fewer rows. The remaining correlations are at most $\rho^{J+1}$. First take $d$ large, then take $J$ large.

### What remains conditional

The uninformed task is affine Learning Parity with Noise (LPN) with 64 random mask bits and one constant coordinate. An exhaustive scan has $2^{56}$ times as many candidates as in the inherited task. Pairing the two offsets halves both counts. The counts describe a method. They do not establish a lower bound on running time.

The connection to standard LPN recovery can be made precise. Given ordinary LPN samples, add the same random fair offset to all labels. Suppose a reusable predictor has mean clean error at most 0.1. By Markov, with probability at least one half the fitted predictor has error at most 0.2 on uniform masks. For this predictor query a fresh uniform $q$ and $q+e_j$, where $e_j$ here denotes the $j$th coordinate vector. The XOR of the predicted answers recovers switch $j$ with probability at least 0.6 by a union bound. Repeat independently and take majorities. A logarithmic number of repetitions per coordinate suffices for constant overall success by the binomial tail bound and a union bound. This reduction uses no additional training labels. It links efficient prediction in the growing family to efficient recovery.

[Blum, Kalai and Wasserman](https://arxiv.org/abs/cs/0010022) gave a subexponential algorithm for noisy parity. [Garg, Kothari, Liu and Raz](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.APPROX/RANDOM.2021.60) prove a memory–sample lower bound for learning from a stream. Neither comparison proves an unrestricted exponential time requirement at 133 labels. The loss of optimality for single-XOR prediction, the exact sample thresholds and the size of the direct search are separate results.

## Verification

Run `python3 -B check_noise.py` from this directory. The script uses the Python standard library. It checks small graphs by enumeration, the majority and cycle counts, all repetition allocations after balancing, the four-message codes, the general coding bounds, the offset covariance, the clean rank recurrence, the single-XOR bound and the Bayes certificates. Printed decimals are for display. Pass and fail decisions use integers or fractions.
