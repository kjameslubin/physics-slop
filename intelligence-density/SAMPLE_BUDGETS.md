# How many earlier tasks buy breadth?

[The breadth experiment](BREADTH.md) gives Teacher A 16 complete family laws. Here the teacher has to learn them. **The same breadth costs 144 to 426 completed tasks, depending on who selects the examples.** The result is for the binary affine construction with public family identities.

## Two sample counts

* $T$ counts earlier tasks from the 16 training families. One completed task reveals its entire 65-bit rule, including the eight input bits $w$, the 56 output bits $F_i(w)$ and a fresh reversal bit. The reversal contains no information about the shared law. A full task can be measured with 65 chosen binary questions. The result counts complete tasks, so it does not optimize the number of individual questions.
* $m$ counts random labeled questions about **one** fresh task in a test family. No other test tasks help. The inherited message carries at most 8,064 bits. Preparation has to reach at least 224 of the 240 test families at 90% accuracy each, with probability at least 99% over worlds and preparation. The cost of a failed preparation counts against this probability.

Each row below gives the smallest fixed budget $T$ for **every** $m$ from 11 through 56. Random inputs are independent uniform eight-bit strings. Every draw counts, including repeats. Sampling a family more often is allowed. The learner cannot inspect a task before paying for it.

| How the earlier tasks are sampled | Minimum $T$ | Upper bound on success with one fewer task, at $m=56$ | Success guaranteed at $T$ |
|---|---:|---:|---:|
| Choose both family and input | 144 | 1.1626% | 100% |
| Choose the next family after seeing earlier tasks, random input | 187 | 98.8792% | 99.1657% |
| Fix the best schedule of families in advance, random input | 316 | 98.9956% | 99.0318% |
| Random family and random input, sampled independently with replacement | 426 | 98.9865% | 99.0052% |

At 11 fresh labels, choosing the nine inputs $0,e_1,\dots,e_8$ in every family guarantees success. Taking nine **random** inputs in each family gives a success probability below $2.492\times10^{-9}$ at the same 144-task budget.

The joint bound below extends the shared interval from 49 to 56. It does not establish a transition at 57. With chosen inputs, [the full curve](EMERGENCE.md) gives the same minimum through 63. It also shows how much performance changes on the last task under both chosen and random sampling. At 10 or fewer labels even a known law falls short. At 67 labels no earlier tasks are needed. The fixed storage cap matters. At 35 labels the smallest sufficient message may be considerably smaller than at 11, even though the complete-task counts above are unchanged.

## Why incomplete training constrains every target

Use the byte layout from Breadth. A family law is a binary affine map from 8 bits to 56 bits. Pack its nine columns, including the offset, into seven bytes each. Interpolate the degree-15 polynomial separately at each byte position. Field addition is XOR. Multiplication by a nonzero field element acts invertibly on each byte.

The 16 training laws are independent uniform maps. Say a training family is **covered** if its observed input vectors $(1,w)$ have rank nine over the binary field. If all 16 are covered, recover all their maps, send them in 8,064 bits and interpolate at all 224 target sites of $P$. Accuracy is at least 94.1487% per such family with 11 labels.

Conversely, fix an entire training transcript and preparation coins. A policy can use only earlier responses and its coins. Thus every set of maps consistent with the transcript is equally likely, even under adaptive sampling. Grant the decoder the entire transcript.

If a training family is uncovered, there is a nonzero binary affine function $g$ vanishing on all its sampled inputs. Changing that family's law by

$$
F(w)\longmapsto F(w)+g(w)z,\qquad z\in\mathbb F_2^{56},
$$

preserves the complete history. Partition the consistent maps into orbits under these changes. Conditional on the orbit, $z$ is uniform. At each unseen $P$ site the interpolation coefficient of this training family is nonzero. It is a product of nonzero factors since all sites are distinct. The target law therefore changes by $g(w)Lz$ with $L$ invertible. On at least half the possible $w$, its output ranges over all 56-bit strings. For a $Q$ target the same uncertainty holds on every input by varying its independent offset.

### A probability bound, including lucky guesses

For one site, let $U$ be the inputs on which the output ranges freely. For each possible 64-bit vector $(w,y)$ let $f(w,y)$ be the mean signed correlation (twice accuracy minus one) of a fixed decoder for that vector. Average over the random reversal, labels, test and inference coins. For $m\ge 1$ the bound holds **jointly over inputs**.

$$
\sum_{w,y} f(w,y)^2 \le 2^{m-1}.
$$

Fix the first label and all training masks. This label is fair and independent of the vector. After subtracting that label there are at most $2^{m-1}$ transcripts. For each transcript the candidate test answers are distinct orthogonal parity functions of a uniform difference mask. The sum of squared correlations with one predictor is at most one. Restrict to candidates consistent with that transcript and sum over transcripts. Averaging the fixed quantities preserves the inequality by convexity.

If a family scores 90%, its mean correlation is at least 0.8. Even granting perfect answers off $U$, its mean correlation on $U$ must be at least 0.6. Each passing value of $z$ therefore costs at least $0.6^2 |U|$ of this sum of squares. The vectors for different pairs $(w,z)$ with $w\in U$ are distinct, since the first eight coordinates give $w$ and $L$ is invertible. Divide by $2^{56}$ possible values of $z$ and use $|U|\ge 128$. Thus the conditional probability of passing this site is at most

$$
\eta_m=\frac{2^{m-1}}{0.6^2\cdot128\cdot2^{56}}=\frac{25}{9}2^{m-64}.
$$

Using the joint sum recovers a factor of 128 compared with a separate bound for each $w$. For a general target $p>3/4$, replace $0.6$ by $4p-3$. The same bound holds after averaging over orbits. The expected number of passing families divided by 224 bounds the chance of reaching 224. No independence across test families is needed.

Write $C_T$ for the largest probability of covering all 16 training families. For $m\ge11$, the optimal probability of reaching 224 satisfies

$$
\boxed{ C_T\le P^*(T,m)\le C_T+(1-C_T)\min\left(1,\frac{240}{224}\frac{25}{9}2^{m-64}\right). }
$$

At 11 labels the conditional correction is below $3.31\times10^{-16}$. At 56 it is below 0.011626. The two bounds certify the same minimum integer budget in every row of the table.

## Computing coverage

For one family after $k$ random inputs the full-rank probability is zero for $k<9$. Otherwise subtract the first input from the others. Full rank of the resulting matrix gives

$$
s(k)=\prod_{i=0}^7(1-2^{i-(k-1)}).
$$

**Chosen inputs.** Each task contributes at most one rank increment. The nine specified inputs attain the minimum at every site.

**Adaptive family selection.** Pre-draw a separate infinite stream for each site. Every policy must take at least the prefix ending at full rank from each stream to cover all sites. Finishing each site before moving on attains this sum on every draw. Within a site the first point always helps. At augmented rank $j$ from 1 to 8, the next point increases rank with probability $1-2^{j-1}/256$. The script propagates these waiting times through all 144 increments.

**Fixed schedule.** The success probability factors over the sites. Since $s(k+1)/s(k)$ decreases for $k\ge9$, moving a task from a larger count to a smaller count improves the product when they differ by two or more. The optimum balances counts within one. At 316 tasks, 12 sites get 20 each and four get 19.

**Random sites.** Let $A_h(t)$ count successful ordered streams of $t$ site-input pairs on $h$ sites. Start with $A_1(t)=256^t s(t)$. Interleave two independent sets of sites in all possible ways.

$$
A_{2h}(t)=\sum_{j=0}^t\binom tj A_h(j)A_h(t-j),
\qquad C_T=\frac{A_{16}(T)}{4096^T}.
$$

Run `python3 -B check_sample_budgets.py`. The script uses integer counts and rational comparisons. It separately bounds random-site coverage using probabilities of one and two missing sites, enumerates small streams, and checks the adaptive policy against direct optimization on small systems. These statements assume the public polynomial structure, aligned output bytes and the observation protocol above. They do not imply a general scaling law for neural networks.
