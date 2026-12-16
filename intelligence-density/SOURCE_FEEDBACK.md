# How much is the decision to move on worth?

The [emergence result](EMERGENCE.md) distinguishes a jump in accuracy from a jump caused by a scoring threshold. Here is a third comparison. Keep the prediction task, available memory and number of earlier tasks fixed. Vary only the rule for selecting the next source.

Use 16 sources, 187 completed earlier tasks, 8,064 inherited bits and 11 labels on each new task. Every earlier input is an independent uniform eight-bit string. The learner can never choose that string. Score mean accuracy on the same 224 linked families.

| Who selects the next source? | Mean accuracy |
|---|---:|
| Uniform random draw | 50.435% |
| Fixed schedule, balanced as evenly as possible | 62.720% |
| Any schedule fixed before the data arrive | At most 63.531% |
| Move on when the current source is fully determined | At least 93.780% |

**Feedback gains more than 30.24 percentage points over every fixed schedule.** The scheduler needs only a signal that tells it whether to stay or move on. The learner computes that signal from the inputs alone. It does not need a test score or the true hidden map. All four rows use the same sampling budget, though they generally collect different examples. The first two rows are rounded to three decimal places.

## Why a fixed schedule has a ceiling

Each source hides an affine rule from 8 to 56 bits. Each test rule requires an invertible contribution from every source. Let $W_i$ be the affine span of the inputs observed at source $i$ and $W$ their intersection. At a fresh hidden input $w$ in $W$, all the contributions are known. Outside $W$, one unknown contribution suffices to make the 56-bit output uniform, even given the complete history. This is the [common-span argument](EMERGENCE.md#how-well-can-the-learner-predict-before-it-passes).

Give the decoder the true $w$ for free. If it lies outside $W$, after canceling the reversal there are ten random equations on 56 unknown bits. At most a fraction $2^{10-56}$ of fresh test masks lie in their span. Other answers are fair coins. If $p$ is the chance of membership in $W$, mean accuracy is at most

$$
p+(1-p)(1/2+2^{-47}).
$$

Let $q_t$ be the probability that one particular point belongs to the span of $t$ random inputs in one source. Then $q_0=0$. For $t>0$, subtract the first input. If the remaining differences have rank $r$, the span contains $2^r$ points out of 256. Symmetry gives $q_t=\mathbb E[2^r]/256$.

For any fixed allocation $t_1,\ldots,t_{16}$, independent sampling gives $p=\prod_i q_{t_i}$. The maximum follows from a finite recursion with $D(0,0)=1$ and $D(0,t)=0$ for positive $t$.

$$
D(a,t)=\max_{0\le s\le t} D(a-1,t-s)q_s.
$$

The result is $D(16,187)=0.270610750759\ldots$, attained by five counts of 11 and eleven counts of 12. This maximizes coverage of a point. We do not assume it maximizes accuracy. The resulting accuracy ceiling is 63.53054%, rounded up. Randomizing a fixed schedule cannot improve that ceiling.

The first two rows of the table use the exact conditional accuracies $A_j(11)$ from Emergence. For the random schedule use the [stream count](TRANSITION.md#computing-the-entire-mean-curve). For fixed counts, the chance that a specified affine subspace lies in every span is the product of the individual probabilities. Count contained subspaces and solve for the distribution of the common dimension, using the same triangular equations. With the [reserved prefix](TRANSITION.md#computing-the-entire-mean-curve) the 8,064-bit limit can change these full-history scores by at most $2^{-828}$.

## What one feedback signal buys

Stay at each source until its augmented inputs $(1,w)$ have rank nine. The first point always raises rank. At rank $r$ from 1 to 8, the next point raises it with probability $1-2^{r-1}/256$. Summing the independent waiting times over all 16 sources gives probability 0.991657499086 of finishing by 187 tasks. See [Sample budgets](SAMPLE_BUDGETS.md#computing-coverage).

Send all the maps on success and any fixed map collection otherwise. On each new task choose a rule consistent with that collection and the fresh examples before the test question arrives. Guess if none exists. A wrong switch vector still agrees with the true answer on half the uniform test masks. A correct vector fixes the reversal from the first label. Thus the fallback scores at least one half without spending an extra bit on a success flag. Success gives 94.14877595% accuracy. Weighting these outcomes gives the stated lower bound.

## What happens as the number of sources grows?

Use [Transition's growing environment](TRANSITION.md#a-limit-with-the-same-inherited-size-and-the-same-test-worlds). Split the sources among 16 public groups and add the maps within each group. The 16 sums have the same joint law for every number $k$ of sources. Keep the test distribution, the successor's memory and the number of fresh labels fixed. The teacher can use temporary storage. The following locations refer to the limit as $k$ grows.

| Sampling policy | Scale for reaching full predictive performance |
|---|---:|
| Uniform random source | $2k\ln k$ |
| Best schedule fixed in advance | $k\log_2 k$ |
| Feedback on source selection | $10.6027838\ldots k$ |

**Fixed schedule.** For a given point $w$, take any affine hyperplane excluding it. At source $i$ the chance that all $t_i$ samples lie in that hyperplane is $2^{-t_i}$. Thus the probability that the common span is nonempty is at most
$$
256\prod_i(1-2^{-t_i})\le 256\exp(-k2^{-T/k}),
$$
using convexity. Below $(1-\epsilon)k\log_2 k$ this tends to zero, so even a full-history decoder approaches the unknown-map score. Above $(1+\epsilon)k\log_2 k$, a balanced allocation covers all sources except with probability at most $510k2^{-\lfloor T/k\rfloor}$ by a union bound over hyperplanes. This tends to zero. A fixed schedule improves the constant relative to uniform draws, but still needs the logarithmic factor.

**Feedback.** The mean waiting time for a complete source is
$$
\mu_9=1+\sum_{r=1}^8 (1-2^{r-9})^{-1}=10.6027838\ldots.
$$
Pre-draw an independent stream for each source. Every policy needs the prefix ending at full rank at each source to achieve full coverage. The feedback policy uses exactly these prefixes. The law of large numbers therefore gives full coverage with probability tending to one above $(\mu_9+\epsilon)k$. Below $(\mu_9-\epsilon)k$, full coverage has vanishing probability. The conditional optimum with any incomplete source is at most 73.4967%, since the common span has at most 128 points. This bounds the jump in optimal mean performance without any pass threshold.

### The intermediate steps

Fix an affine set of augmented dimension $j$ (ordinary dimension $j-1$). The mean number of samples at one source before its span contains that set is
$$
\mu_j=\sum_{r=0}^{8}\frac{1-N(r,j)/N(9,j)}{1-p_r},
\qquad p_0=0,\quad p_r=2^{r-9}\ (r>0),
$$
where $N(r,j)$ is the contained-subspace count from Transition. At rank $r$, the current span is uniform and contains the target with probability $N(r,j)/N(9,j)$. If it does not, the expected time spent at this rank is $1/(1-p_r)$.

For $T/k$ tending to a constant strictly between successive means $\mu_j$ and $\mu_{j+1}$, the best mean accuracy tends to $A_j(11)$. The learner can target one fixed set and stop at each source as soon as it is covered. Send the 16 group sums on a prescribed basis of that set, using $16\cdot56j$ bits. If the budget runs out, send zeros. Conversely, the number of candidate sets is finite and independent of $k$. The law of large numbers on the pre-drawn streams and a union bound exclude simultaneous coverage of any larger set, even if chosen after seeing the data. This bounds every adaptive policy. The same argument gives $A_0$ below $\mu_1=9$ and $A_9$ above $\mu_9$. No assertion is made exactly at a boundary.

The last two means are 10.5988622 and 10.6027838. Between them, optimal limiting accuracy is 73.4967%. Above the latter it is 94.1488%. Distinguishing these nearby thresholds can require very large $k$. The 16-source comparison at the top uses finite calculations.

## Scope

Run `python3 -B check_source_feedback.py`. It checks the finite bounds and enumerates small instances of the span and waiting-time calculations. The large-environment claims follow from the argument above. The experiment gives the system a known algebraic test for sufficient evidence. In practical engineering the hard question is how to learn or construct such a test, and how often it gives the wrong signal.
