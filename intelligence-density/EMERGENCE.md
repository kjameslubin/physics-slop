# When can one more training task change what a learner can do?

*16 December 2026 · [Guide](INDEX.md) · [Breadth](BREADTH.md) · [Two sample counts](SAMPLE_BUDGETS.md)*

Give the learner **8,064 bits** at every stage. Give it 11 labels on each fresh task. Count how many of 240 unseen families it can reach at 90% accuracy with 99% reliability. Two experiments give the same jump in this count.

| Earlier tasks | Budget $T$ | Reliable breadth | Best mean accuracy on the 224 linked families | Gain in percentage points |
|---|---:|---:|---:|---:|
| Learner chooses family and input | 143 → 144 | 0 → 224 | 73.49668% → 94.14878% | **20.65210** |
| Independent uniform family and input | 425 → 426 | 0 → 224 | 93.93210% → 93.93867% | **0.00657** |

In the first experiment, the last observation completes a calculation that every target needs. In the second, the probability of a complete set of observations passes 99%. The random learner already exceeds 90% **mean** accuracy at 326 tasks. The count alone cannot tell these mechanisms apart.

In the chosen experiment the same last task cuts the minimum number of fresh labels from **64 to 11**. It also reduces optimal predictive log loss from **0.633 to 0.117 bits per answer**. No pass threshold enters this last calculation.

## Specify the experiment

Use the first teacher in [Breadth](BREADTH.md#build-the-same-240-targets-for-both-teachers). A world has 16 independent uniform affine maps $F_i$ from eight bits to 56 bits. Each has nine columns including the offset. Each of the 224 linked test maps is a known linear combination of the 16 maps. Interpolation at an unseen site gives 16 nonzero coefficients. Multiplication by each coefficient acts separately and invertibly on each of seven output bytes. The remaining 16 test maps are independent uniform maps, independent of the training laws. Call the two test groups $P$ and $Q$.

* One of the $T$ earlier tasks gives the whole rule $(w,F_i(w),b)$. The bit $b$ is a fresh fair reversal. The sampling policy specifies who chooses $i,w$.
* The learner inherits at most $G$ bits. The protocol, $T$, family names, combination coefficients and algorithms are public. Temporary memory and computation are free.
* A test names one family with map $F$. A fresh uniform $w$ and fair $b$ are hidden. Each of $m$ independent uniform 64-bit questions $q$ comes with its answer $q\cdot(w,F(w))+b$ over the binary field. Predict the answer to another such question. Nothing passes between test tasks.

Let $p_j$ be the mean accuracy in family $j$ for a fixed world and prepared learner. Average over the fresh task, labels, query and private inference coins. For a fixed sampling protocol and reliability $\rho$ define

$$
R^*(G,T,m,p)=\max_{\text{allowed policies, encoders, decoders}}\max\left\{
h:\Pr\left(\#\{j:p_j\ge p\}\ge h\right)\ge\rho\right\}.
$$

The outer probability includes the world, earlier data and preparation coins. The successful subset can vary across worlds. Here $\rho=0.99$. The mean accuracy and log loss in this note average over worlds and a uniform member of $P$. They are separate objectives. A small mean error need not imply a large reliable breadth.

## A sufficient condition for a large jump

Allow any number $k$ of independent training maps of the same size. Let $S_j$ list the sources with nonzero coefficients for test map $j$. Every listed coefficient must be invertible on outputs. Allow additional independent test maps that training can never supply. Let $N$ count all test families. Assume chosen inputs, $G\ge504k$, $p>3/4$, $m\ge1$, and

$$
\text{known-map accuracy at }m\ \ge p,\qquad
N\eta_m<\rho,\qquad \eta_m=\frac{2^{m-64}}{(4p-3)^2}.
$$

Then **the exact breadth is a count of completed sets of prerequisites**.

$$
\boxed{R^*(G,T,m,p)=
\max_{A\subseteq\{1,\ldots,k\},\ 9|A|\le T}
\#\{j\text{ linked}:S_j\subseteq A\}.}
$$

**Proof.** Use $0,e_1,\ldots,e_8$ in every source in $A$. The nine outputs give its entire map. Thus every target counted on the right can use its exact map. Conversely, condition on any training history and preparation coins, including those of an adaptive policy. At most $\lfloor T/9\rfloor$ sources have nine independent augmented inputs $(1,w)$. Every other source admits a change $F_i(w)\mapsto F_i(w)+g(w)z$ that preserves all observations. Here $g$ is a nonzero affine bit that vanishes on the observed inputs and $z$ ranges over 56 bits. This variation remains uniform within each orbit of consistent maps.

For each target using that source, at least half its inputs now have a freely varying output. The [joint correlation bound](SAMPLE_BUDGETS.md#a-probability-bound-including-lucky-guesses) gives conditional probability at most $\eta_m$ of passing. Vary the offset for each independent target. A union bound excludes even one extra pass at reliability $\rho$. This works for arbitrary nonlinear encoders, even if the predictor receives all training data. ∎

The largest possible one-task increase is at most the largest number of targets that use a single source. Remove one source from the best new set to see this. A large increase requires many targets to become solvable together. For the polynomial example every linked target needs the same 16 sources. At $m=11$ the bound gives a single jump of 224 at $T=144$. The same conclusion holds for $11\le m\le54$ at $p=0.9$.

### Change the dependencies and keep the amount of information

Pair the 16 independent sources. From each pair form 28 targets $F_{2i-1}+aF_{2i}$ with distinct nonzero byte multipliers $a$. Two distinct rows within a pair are linearly independent. Two rows span the pair. The groups use disjoint sources.

| Property | Polynomial targets | Paired targets |
|---|---:|---:|
| Linked target maps | 224 | 224 |
| Entropy of all linked maps | 8,064 bits | 8,064 bits |
| Joint law of any two distinct source or linked maps | Independent uniform | Independent uniform |
| Information acquired in $T\le144$ independent basis measurements | $56T$ bits | $56T$ bits |
| Optimal reliable breadth at 11 labels | $224\,\mathbf 1_{\{T\ge144\}}$ | $28\min(8,\lfloor T/18\rfloor)$ |

Both protocols can acquire 56 independent bits per task. To maximize breadth in the paired case, finish one pair at a time. At $T=143$ this gives 196 families. The polynomial learner has zero reliable breadth. The difference lies in which computations need the same missing evidence. The polynomial example has stronger higher-order independence.

### What changes if we cut the inherited size?

At $p=0.9$ and $11\le m\le54$ in the polynomial case, for **any** $G$,

$$
R^*(G,T,m,p)=\mathbf 1_{\{T\ge144\}}\,R^*(G,\infty,m,p).
$$

Before 144, even the complete history cannot reliably supply one family. At 144, the encoder knows all 16 maps and can simulate any longer training history. No further training on those sources can reveal anything about $Q$. This separates the location of the jump from its height. At $m=11$ the [message bounds](BREADTH.md) give these exact heights.

| $G$ in bits | 504 | 2,016 | 4,032 | 7,056 | 8,064 |
|---|---:|---:|---:|---:|---:|
| Breadth from 144 tasks onward | 1 | 4 | 8 | 14 | 224 |

For $1\le h\le14$, storing $h$ whole target maps suffices and the lower bound for $h+1$ exceeds $504h$. The proof does not determine every intermediate height.

## How well can the learner predict before it passes?

Fix a transcript. Let $W_i$ be the affine span of the inputs observed at source $i$, empty if none were observed. The domain on which the data determine one linked map is exactly

$$
W=\bigcap_{i\in S_j} W_i.
$$

On $W$ combine the known outputs. Outside $W$ at least one required source has a uniform unknown output. Its invertible coefficient makes the sum uniform. Conditioning on an adaptive transcript leaves the maps independent and uniform among their individual completions. At a fixed transcript each decision is already determined by the preceding observations and coins. Only the distribution at a single fresh input is needed.

Set $J=0$ for an empty intersection and $J=1+\dim W$ otherwise. All 224 polynomial targets have the same $W$. For chosen training,

$$
\boxed{\max J=J(T)=\min(9,\lfloor T/16\rfloor).}
$$

Each source needs at least $J$ observations. To attain the bound, measure the same basis input at all 16 sources before starting the next one. Store the 56 output bits of each completed task in a predetermined slot. Leave unused slots zero. The memory always has 8,064 bits. Its mutual information with the linked maps is $56\min(T,144)$ bits since all basis outputs are independent and the linked maps determine the sources.

Let $A_j(m)$ and $L_j(m)$ be the optimal mean accuracy and log loss for common dimension $j$. Accuracy increases weakly with $j$ and loss decreases weakly. One can discard a basis point. Thus the same schedule optimizes both quantities at every $T$ for $G=8064$. It also attains the breadth and fresh-label bounds below. Rounding hides a small advantage above chance at $T=0$.

| $T$ | Information in bits | $A_{J(T)}(11)$ | $L_{J(T)}(11)$ in bits | $R^*$ at 11 | Least $m$ for 224 |
|---:|---:|---:|---:|---:|---:|
| 0 | 0 | 50.0000% | 1.0000 | 0 | 67 |
| 16 | 896 | 50.1953% | 0.9974 | 0 | 67 |
| 32 | 1,792 | 50.3904% | 0.9948 | 0 | 67 |
| 48 | 2,688 | 50.7801% | 0.9896 | 0 | 67 |
| 64 | 3,584 | 51.5572% | 0.9791 | 0 | 67 |
| 80 | 4,480 | 53.1022% | 0.9580 | 0 | 66 |
| 96 | 5,376 | 56.1561% | 0.9151 | 0 | 66 |
| 112 | 6,272 | 62.1213% | 0.8261 | 0 | 66 |
| 128 | 7,168 | 73.4967% | 0.6325 | 0 | 64 |
| 143 | 8,008 | 73.4967% | 0.6325 | 0 | 64 |
| 144 | 8,064 | 94.1488% | 0.1170 | 224 | 11 |

One more independent observation at the last source doubles the common domain from 128 inputs to 256. The last 56 bits have the same entropy as the first 56. Their predictive value depends on what has already been learned.

### Accuracy and predictive log loss

For $j>0$ write $r=j-1$ and $\lambda=2^{r-8}$. Subtract any known affine extension on $W$ and translate $W$ to a linear space. These coordinate changes preserve the uniform question distribution after adjusting labels. The posterior of the single switch vector is

$$
U(V_2)-\lambda U(V_1)+\lambda U(V_0),\qquad
V_0=W\times\{0\}\subseteq V_1=W\times\mathbb F_2^{56}
\subseteq V_2=\mathbb F_2^{64}.
$$

The first label cancels the unknown reversal. For $t=m-1$ independent difference masks let $h_i$ be their rank on $V_i$, $n_i=\dim V_i$, $s_i=2^{h_i-n_i}$. The [nested-space calculation](META.md#the-exact-calculation) gives

$$
A_j(m)=\tfrac12+\tfrac12\mathbb E[
s_2+2\lambda(1-2^{h_0-h_1})(s_1-s_2)+\lambda(s_0-s_1)].
$$

For log loss let $D_j(t)$ be the entropy in bits of $t$ difference labels conditional on their masks and the earlier data, averaged over masks. At fixed ranks the image has the following probabilities per label string. Strings outside the largest image have zero probability.

| Number of strings | Probability each |
|---:|---:|
| $2^{h_2}-2^{h_1}$ | $u_2=2^{-h_2}$ |
| $2^{h_1}-2^{h_0}$ | $u_1=u_2-\lambda 2^{-h_1}$ |
| $2^{h_0}$ | $u_0=u_1+\lambda 2^{-h_0}$ |

Sum $-u\log_2u$ with these multiplicities and take the expectation. Adding columns in groups of $r,56,8-r$ generates the ranks. Each column preserves rank $h$ with probability $2^{h-t}$. For $j=0$ the vector is uniform, so $D_0(t)$ is the expected full-space rank and $A_0(m)=(1+\mathbb E s_2)/2$. By the chain rule, for $m\ge1$,

$$
L_j(m)=D_j(m)-D_j(m-1).
$$

At $m=0$ accuracy is one half and loss is one bit. At $j=9$ only eight unknown input bits remain after cancellation.

The Bayes accuracy with fair ties is the same for **every** true affine target map agreeing on $W$. Two such maps differ by an affine $\Delta$ equal to zero on $W$. The invertible change $(w,y)\mapsto(w,y+\Delta(w))$ preserves this posterior and sends one map to the other. It sends uniform masks to uniform masks with known label adjustments. Thus the average calculation also gives a per-world construction.

## The exact exchange between earlier tasks and fresh labels

For $G=8064$, chosen training, $p=0.9$, $\rho=0.99$ and at least 224 passes, the minimum budgets are

| Available fresh labels $m$ | 0–10 | 11–63 | 64–65 | 66 | 67 or more |
|---|---:|---:|---:|---:|---:|
| Least earlier tasks $T$ | Impossible | 144 | 128 | 80 | 0 |

**Achievability.** The four finite entries follow from $A_9(11)=0.941488$, $A_8(64)=0.902580$, $A_5(66)=0.902984$ and $A_0(67)=0.941286$ to six places. Even an exact map gives $A_9(10)=0.890009$.

**Necessity.** A mean below 90% alone does not prove this claim. The learner can trade failures on some linked families for lucky successes on independent families. We must exclude that trade at 99% reliability.

Condition on any earlier transcript and preparation coins. Always honor answers forced by the fresh difference masks. This can only improve performance. A question is forced with probability $b=2A_0(m)-1$ irrespective of the true switch vector. Thus every family scores at least $b$. If $D$ linked families fail and $J\le j$, comparison of the lower and upper bounds on the expected sum of their scores gives

$$
\mathbb E D\ \ge\ 224\,\frac{0.9-A_j(m)}{0.9-b}.
$$

For one independent family its score is the average over 256 inputs $w$ of functions of $F(w)$ taking values in $[b,1]$. Evaluations at distinct inputs are pairwise independent under a uniform affine map. The mean is at most $P_0=A_0(m)$ and the variance at most $v=(1-P_0)^2/256$. The one-sided variance inequality gives pass probability at most $v/(v+(0.9-P_0)^2)<0.31$ in each row below.

The number $Z$ of independent passes is therefore stochastically bounded above by $B\sim\mathrm{Binomial}(16,0.31)$, independently of $D$ conditional on the history. The probability of falling short of 224 is

$$
\Pr(D>Z)\ \ge\ \mathbb E D\min_{1\le a\le224}\frac{\Pr(B<a)}a
=\mathbb E D\,(0.69)^{16}.
$$

The minimum is an exact finite comparison of binomial sums. The three rows suffice by monotonicity in both budgets.

| Largest $T$ excluded | $j$ | $m$ | $A_j(m)$ | Lower bound on $\mathbb E D$ | Failure probability at least |
|---:|---:|---:|---:|---:|---:|
| 143 | 8 | 63 | 84.7420% | 17.336 | 4.57% |
| 127 | 7 | 65 | 88.7902% | 9.355 | 2.46% |
| 79 | 4 | 66 | 89.6452% | 6.587 | 1.73% |

All exceed the permitted 1% failure rate. The proof allows any amount of temporary storage and any encoder.

## What if examples arrive at random?

[Random training and scaling](TRANSITION.md) derives the second row of the opening table and a limiting discontinuity for random training. It also gives a test for increasing returns to evidence that does not use a pass threshold.

Run `python3 -B check_emergence.py` from this directory. The [checks](check_emergence.py) enumerate small histories, verify the two dependence patterns over all 65,536 subsets, compute exact rank and probability bounds, and compare the entropy formula with direct enumeration. The logarithms use floating point. The threshold comparisons use rational arithmetic.
