# Can random training cause a sharp change at fixed model size?

*16 December 2026 · [Chosen examples](EMERGENCE.md) · [Sampling costs](SAMPLE_BUDGETS.md) · [Guide](INDEX.md)*

Yes, in a precise sense. We can keep **the same 8,064 inherited bits, the same distribution of all 240 test families, and the same 11 fresh labels** as the training environment grows. Below a critical amount of random experience the best prediction on a linked family is essentially chance. Above it the best accuracy is 94.15%. This holds without imposing a 90% score or a 99% reliability requirement.

Two qualifications matter. The discontinuity is a limit of experiments with increasingly many sources of evidence. For the original 16 sources the mean curve is smooth on the scale of one random task. The fixed size is the state sent to the learner. The teacher can use growing temporary memory. The relationship between the sources is public.

## What happens with the original 16 sources?

Each prior task samples its family and its eight-bit input independently and uniformly with replacement. Give the encoder all earlier tasks, each with its entire rule. Use the [same scoring protocol](EMERGENCE.md#specify-the-experiment). The first probability column measures performance on a uniform linked family averaged over training. The second measures how often the data determine every training law.

| Prior tasks $T$ | Best mean accuracy at $m=11$ | Full coverage |
|---:|---:|---:|
| 144 | 50.00005% | <0.00001% |
| 192 | 50.77087% | 0.02171% |
| 224 | 57.94702% | 3.28889% |
| 256 | 71.62408% | 24.33234% |
| 288 | 83.00193% | 55.93936% |
| 316 | 88.75792% | 76.88765% |
| 325 | 89.93966% | 81.63077% |
| 326 | 90.05514% | 82.10292% |
| 352 | 92.19915% | 91.16554% |
| 384 | 93.39342% | 96.48836% |
| 425 | 93.93210% | 98.97449% |
| 426 | 93.93867% | 99.00527% |

At 11 labels the [probability bound](SAMPLE_BUDGETS.md#a-probability-bound-including-lucky-guesses) puts the conditional probability of even one pass without full coverage below $240(25/9)2^{-53}$. At 425 tasks the total is still below 99%. At 426 full coverage alone suffices for all 224 linked passes. No training history can reliably add a pass from the independent group. Thus reliable breadth jumps from **0 to 224** in one step while best mean accuracy changes by **0.00657 percentage points**. For the adaptive family and fixed family schedules the corresponding jumps are at 187 and 316 tasks.

### Computing the entire mean curve

For a fixed training history let $J$ be the augmented dimension of the intersection of the 16 input spans. The empty set has $J=0$. The [conditional accuracy](EMERGENCE.md#accuracy-and-predictive-log-loss) with the full history is $A_J(m)$. We can count the distribution of $J$ without sampling.

Let $N(j,l)$ count the affine subspaces of dimension $l-1$ inside one of dimension $j-1$. Set $N(j,0)=1$ and $N(j,l)=0$ for $l>j$. For $1\le l\le j$,

$$
N(j,l)=2^{j-l}\prod_{i=0}^{l-2}\frac{2^{j-1}-2^i}{2^{l-1}-2^i}.
$$

Count ordered independent directions, divide by the number of bases of the smaller space and count translates. For one source, let $a_j(t)$ count ordered input streams with augmented rank $j$. Initially $a_0(0)=1$. At positive rank $j$, exactly $2^{j-1}$ inputs preserve rank and all other inputs raise it by one. The first draw always raises rank.

Fix a particular subspace of augmented dimension $l$. Let $B_{h,l}(t)$ count streams of length $t$ on $h$ sources whose common span contains this subspace. Symmetry and interleaving give

$$
B_{1,l}(t)=\sum_j a_j(t)N(j,l)/N(9,l),\qquad
B_{2h,l}(t)=\sum_{i=0}^t\binom ti B_{h,l}(i)B_{h,l}(t-i).
$$

Let $c_j$ count streams with $J=j$ on 16 sources. Count all pairs of a stream and a contained subspace. Then solve from $l=9$ down to zero.

$$
\sum_{j\ge l} N(j,l)c_j=N(9,l) B_{16,l}(T),\qquad
\bar A(T,m)=\sum_j \frac{c_j}{4096^T}A_j(m).
$$

**Why the memory cap still holds.** The full-history value $\bar A$ is an upper bound. For $J<9$ encode $J$ in four bits, a basis of at most eight input points in 64 bits and their 16 sets of outputs in at most $8\cdot16\cdot56$ bits. Use a reserved prefix of 828 zeros and pad as needed. This fits in 8,064 bits. These data let the learner reconstruct the common domain and all required values there. For $J=9$ send the raw 8,064 bits. Full maps are uniform conditional on complete coverage. They collide with the reserved prefix with probability $2^{-828}$. Even if every collision costs one full unit of accuracy,

$$
\bar A(T,m)-2^{-828}\le A^*_{8064}(T,m)\le\bar A(T,m).
$$

The two bounds give the same displayed digits and the same first crossing of 90% at $T=326$. A separate encoder can use all messages for full maps when maximizing reliable breadth.

## A limit with the same inherited size and the same test worlds

Replace each of the 16 original sources by a nonempty group $I_a$ of independent uniform affine maps. There are $k$ sources in total. The effective map of group $a$ is the binary sum

$$
F_a=\sum_{i\in I_a} H_i.
$$

The 16 sums are independent uniform affine maps **for every partition and every $k$**. Use them for the same polynomial interpolation and keep the same 16 independent test laws. Training samples one uniform source $i$ and one uniform $w$ and reveals $(w,H_i(w),b)$ with its public source name. The encoder knows the partition. The successor only needs the 16 sums. Its algorithm and its 8,064-bit storage can be identical for all $k$. The evidence interface and prior work space can grow.

Write $T=\lfloor 2xk\ln k\rfloor$ for fixed $x>0$. Keep $m=11$. Let $A^*_k$ and $L^*_k$ be the optimal mean accuracy and predictive log loss on the linked group with this storage cap. With $A_j,L_j$ as in [the finite calculation](EMERGENCE.md#accuracy-and-predictive-log-loss),

$$
\boxed{\lim_{k\to\infty}(A^*_k,L^*_k)=
\begin{cases}
(A_0(11),L_0(11)) & 0<x<1,\\
(A_9(11),L_9(11)) & x>1.
\end{cases}}
$$

These limits are approximately $(50\%,1.000)$ and $(94.15\%,0.117)$. Reliable breadth at 90% and 99% is eventually zero below and 224 above. No claim at $x=1$ is needed.

### A stronger statement about what training reveals

Suppose the group sizes satisfy $|I_a|=k^{\beta_a+o(1)}$. Here $0\le\beta_a\le1$ and at least one exponent equals one. For $x$ distinct from all the exponents, the mutual information between the entire training record $D_{1:T}$ and the vector of all future laws $\mathcal F$ obeys

$$
\boxed{\lim_{k\to\infty}I(D_{1:T};\mathcal F)=504\,\#\{a:\beta_a<x\}\quad\text{bits}.}
$$

The same limit holds for the maximum information in an 8,064-bit message. The learner can therefore retain 7,560 useful bits or essentially zero and still have the same near-chance accuracy before the transition.

**Proof for small groups.** A deficient input span is contained in some affine hyperplane of eight-bit space. There are $2(2^8-1)=510$ such hyperplanes. For a given source and hyperplane, each draw has probability $1/(2k)$ of landing at that source outside the hyperplane. Thus

$$
\Pr(\text{some deficient source in group }a)
\le 510 |I_a|(1-1/(2k))^T
= k^{\beta_a-x+o(1)}.
$$

For $\beta_a<x$ the entire group is recovered with probability tending to one.

**Proof for large groups.** Fix one affine bit $g$ from the nine functions $w_1,\ldots,w_8,1+w_1$. Each is balanced, and together they span the space of affine bits. Count sources in group $a$ at which no sampled input has $g(w)=1$. The mean count is $|I_a|(1-1/(2k))^T=k^{\beta_a-x+o(1)}$. For distinct sources the joint probability of missing both is $(1-1/k)^T\le(1-1/(2k))^{2T}$. The variance is at most the mean. For $\beta_a>x$ the mean diverges, so with probability tending to one there is a missing source for each of the nine functions.

At such a source we may add $g(w)z$ for arbitrary 56-bit $z$ without changing the record. We can add all nine changes, even when the same source serves more than once. This lets the group sum vary by every affine map. The posterior on the sum is uniform. Distinct groups have independent posteriors. All these good events depend only on the sampled source names and inputs.

The linked test maps jointly determine the 16 sums. Conditional entropy of those sums is bounded by 8,064 bits. On the good event it is 504 bits per large group and zero per small group. This proves the information limit. Sending the small groups' recovered sums in fixed slots attains the same limit since their error probability tends to zero. For example, conditional entropy of their true values given the message is at most one binary error entropy plus 8,064 times the error probability.

**Prediction.** Below $x=1$ at least one group stays uniform with high probability. The same missing-source proof works without power assumptions by taking a largest group of size at least $k/16$. Each individual linked map then has a uniform posterior because its coefficient is invertible. Even with the entire record the learner can do no better there than the unknown-map Bayes rule. Ignoring training achieves that limit. Above $x=1$ the union bound applies to all $k$ sources. Send the exact sums on success. They give the known-map optimum, which also bounds any learner with more information. For log loss, on every prediction mix the known-map forecast with a fair forecast of weight $\sqrt{\delta_k}$, where $\delta_k$ is a vanishing upper bound on the chance of incomplete coverage. On success the extra cost is at most $-\log_2(1-\sqrt{\delta_k})$. Failure contributes at most $\delta_k\log_2(2/\sqrt{\delta_k})$. Both tend to zero. The same argument on the low side uses a forecast that ignores training.

For breadth, the uniform posterior of one missing sum bounds the chance of any linked pass by the same [correlation argument](SAMPLE_BUDGETS.md#a-probability-bound-including-lucky-guesses). The independent group always obeys that bound. Full recovery above the transition suffices for all 224 linked passes. ∎

**Two environments.** In 16 equal groups, the message can carry asymptotically zero information about future laws for $0<x<1$. In 15 singleton groups and one group of size $k-15$, it can carry 7,560 bits throughout the same interval. In both cases the record determines a fraction tending to one of all underlying source maps. Indeed the expected deficient fraction is at most $510k^{-x+o(1)}$. Information about the training environment, information about the future, and success on an individual future task are three different curves.

### How narrow is the transition?

For fixed real $c$ put $T=\lfloor2k(\ln(510k)+c)\rfloor$. Let $Z$ count pairs of a source and a hyperplane containing all its observed inputs. Full recovery is $Z=0$. For fixed positive integer $r$, the contribution to the falling factorial moment $\mathbb E[(Z)_r]$ from distinct sources is

$$
(k)_r510^r(1-r/(2k))^T\ \longrightarrow\ e^{-rc}.
$$

For $b<r$ distinct sources, at least one source must lie in two different hyperplanes. Their intersection contains at most one quarter of the inputs. Those terms contribute at most $O(k^b)(1-(b/2+1/4)/k)^T=o(1)$. The limiting factorial moments are Poisson with mean $e^{-c}$. Equivalently, apply the alternating inclusion-exclusion bounds at each fixed order and then let the order grow. Hence

$$
\Pr(\text{full coverage})\longrightarrow \exp(-e^{-c}).
$$

This is a coverage result. For reaching 224 it gives a lower bound. The upper bound differs by at most $(240/224)(25/9)2^{-53}$ at 11 labels. The width in $T$ between fixed coverage quantiles is of order $k$, while the location is of order $k\ln k$. The relative width vanishes.

## When does another example become more valuable?

There is a distribution-free test for an increase in the value of the next random observation under Bayes log loss. Here the learner can use the whole history. Let $Y$ be the next answer and $Z$ the fresh context, including the family, fresh examples and question. Write $H_T=(Z,D_{1:T})$. Suppose the next two earlier-task observations $U,V$ are exchangeable conditional on $(H_T,Y)$, as in independent sampling given a hidden world. Let $\ell_T=H(Y\mid H_T)$ and $\Delta_T=\ell_T-\ell_{T+1}$. The entropy chain rule gives

$$
\Delta_T=I(Y;U\mid H_T),\qquad
\boxed{\Delta_{T+1}-\Delta_T=
I(U;V\mid H_T,Y)-I(U;V\mid H_T).}
$$

To see this, subtract $I(Y;V\mid H_T)$ from $I(Y;V\mid H_T,U)$ and expand both by the entropy of $V$. The next sample becomes more valuable exactly when knowing the answer increases the conditional dependence between the two observations. If the observations are independent given the answer and context, gains cannot increase. This criterion concerns expected log loss. It does not assume the teacher selects observations, and it need not hold after a memory bottleneck.

## Relation to scaling laws

An aggregate curve can conceal individual transitions. Suppose component $i$ has evaluation weight $w_i$ and a drop in loss $d_i$ at budget $\tau_i$. Under a fixed learning protocol with additive losses,

$$
L(T)-L_\infty=\sum_{i:\tau_i>T}w_i d_i.
$$

For example, if total weighted drops at integer $s\ge1$ are $a(s^{-\alpha}-(s+1)^{-\alpha})$, the sum is exactly $a(T+1)^{-\alpha}$. A finite collection gives a truncated version. This identity explains what must be measured to infer an exponent from jumps. It does not predict the distribution of their locations.

[Related work on metric choice](https://papers.neurips.cc/paper_files/paper/2023/hash/adc98a266f45005c403b8311ca7e8bd7-Abstract-Conference.html) studies apparent emergence under discontinuous scoring. [Michaud and colleagues](https://arxiv.org/abs/2303.13506) propose a model linking discrete skills and power-law loss. [Reeves, Xu and Zadik](https://proceedings.mlr.press/v99/reeves19a.html) prove an information-theoretic transition in sparse regression. These are related mechanisms in different settings. The calculation here supplies an example with a fixed-size inherited state and a prescribed family structure. It leaves open the cost of discovering the structure and whether neural training has these dynamics.

Run `python3 -B check_emergence.py` for finite counts, cross-checks against small enumerations and the separate full-coverage recurrence. The limits above follow from the proofs.
