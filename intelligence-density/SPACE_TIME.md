# When can more training make the deployed machine smaller?

*16 December 2026 · One rule, three budgets*

A box contains 64 switches. Each is secretly on or off. A test names any subset. The box says whether an odd number of the selected switches are on. A learner sees random labeled tests, then builds a machine that must answer a fresh test on its own.

**At 90% average accuracy, four extra examples save about 0.30 EiB of deployed storage if a decision can read only one bit. With 64 bit reads, the same four examples save zero bytes.** The smallest machine already fits in eight bytes.

This large difference is an illustration of an access constraint. A machine that can fetch a 64-bit word in one instruction could retrieve the entire rule at once. The calculations count single-bit accesses and make no claim about CPU latency.

## The experiment

Draw a uniform hidden vector $x$ of $n$ bits once. The $m$ training masks and the test mask $q$ are independent uniform $n$-bit strings. Labels are $q\cdot x$ modulo two, including the empty mask. Average over the rule, data, test and any independent randomness.

The learner writes a $B$-bit array before it sees the test. All learned information must pass through this array. A fixed decoder receives the test mask and may read at most $t$ array bits, choosing addresses adaptively. There is no reference call. Computation and address selection are free. Initially training workspace and table construction are unrestricted. The last section charges peak memory for a one-pass learner.

### One bit read at 90%

| Labeled tests | Best accuracy without a read limit | Minimum fraction of the full table |
|---:|---:|---:|
| 65 | 88.968% | Impossible |
| 66 | 94.129% | 85.952% |
| 67 | 96.971% | 77.732% |
| 68 | 98.462% | 73.807% |
| 70 | 99.611% | 70.941% |
| Rule supplied | 100% | 70.000% |

The full table is $2^{64}$ bits, or 2 EiB. Each reported fraction is pinned down to within two **bits** before rounding. No large table was allocated. The extra examples trade fewer mistakes from uncertain training evidence for more mistakes from compression.

### Vary the number of reads at 66 labeled tests

| Worst-case bit reads | Necessary storage | Sufficient storage |
|---:|---:|---:|
| 1 | 1.719 EiB | 1.720 EiB |
| 2 | 579 MiB | 1 GiB |
| 4 | 15.83 KiB | 32 KiB |
| 8 | 114.25 bytes | 255 bytes |
| 16 | 14.125 bytes | 30 bytes |
| 64 | 8 bytes | 8 bytes |

The bounds are rounded outwards. The first row uses the sharper result below. For the other rows, the lower bounds even allow the trainer to know the true rule. The constructions use only the training examples. For eight reads, split the switches into eight groups of eight. Store the answers to all 255 nonempty subsets inside each group. To answer a question, read one entry per nonempty group and XOR the results.

## Why 66 tests suffice but 65 do not

Let $N=2^n$. The training masks span a binary subspace $U$. A test in this span is known exactly by adding training labels. A test outside it is a fair coin conditional on the training data. A consistent solution of the linear equations attains the best possible mean accuracy

$$
p_{\max}=\frac12+\frac{\mathbb E |U|}{2N}.
$$

Starting at dimension zero, a new row keeps dimension $d$ with probability $2^d/N$ and increases it by one otherwise. This finite recurrence gives the second column. Storing any consistent solution takes $n$ bits. Extra observations cannot reduce this at 90% if $t=n$, by the dimension bound below.

## The one-read result

Write $a,b,c$ for the probabilities that $U$ contains a specified independent list of one, two or three masks, respectively. Conditional on dimension $d$, the probability for a list of length $j$ is

$$
\prod_{i=0}^{j-1}\frac{2^d-2^i}{N-2^i}.
$$

Average over the recurrence above. The zero mask costs no storage. Score by total correlation over the $N$ masks, so the target is $0.8N$. With no compression the available total is $1+(N-1)a$. Put

$$
A=1+(N-1)a-0.8N,\qquad d_* = 2b-\tfrac43 c.
$$

For the feasible rows in the first table, the minimum number of bits satisfies

$$
\left\lceil N-1-A/d_*\right\rceil\le B^*
\le N-1-3\left\lfloor A/(3d_*)\right\rfloor.
$$

The interval contains at most three integers. The following proof also specifies the numerical inequalities needed to use the formula on other instances.

**Construction.** Identify a mask with its binary vector. Partition masks into cosets of one fixed two-dimensional subspace. Leave the coset containing zero out of the grouping. In each other coset the four distinct nonzero masks sum to zero and any three are independent. Their four true signs $(-1)^{q\cdot x}$ multiply to $+1$. Reverse one designated sign. Store the majority of the adjusted signs whose masks belong to $U$, breaking ties arbitrarily. Reverse the designated sign again when answering its question.

There can be $k=0,1,2,4$ known masks in this group. Relative to storing each separately, the expected correlation loss for these cases is $0,0,1,2$. For two known masks their signs are independent over the random rule. For four, three adjusted signs always agree. Each of the six pairs is known with probability $b$, and the whole group with probability $c$. Thus the loss is $6b-4c=3d_*$ for three saved bits. Use as many of these groups as the slack $A$ permits and store all remaining nonzero answers separately. The script checks that enough cosets exist.

**Why no other encoding saves materially more.** Fix random coins. Each nonconstant one-read prediction must equal the bit it reads or its inverse. Group questions by address. A group of $h$ nonzero masks saves $h-1$ bits. For any fixed orientations $s_q\in\{-1,1\}$ its optimum expected correlation is

$$
\mathbb E\left|\sum_{q\text{ in group}\cap U}s_q(-1)^{q\cdot x}\right|.
$$

This follows by choosing the stored bit to maximize the sum of posterior correlations. Unknown signs have zero posterior mean. Unread constant guesses cost $a$ in correlation per bit saved. Below, $k$ counts the known masks in a group. Condition on the training masks, leaving $x$ uniform. The sum has second moment $k$ by orthogonality.

| Group size | Lower bound on loss per bit saved | Reason |
|---|---:|---|
| 2 | $b$ | Loss 1 if both are known |
| 3 | $3b/4$ | For $k\le3$ loss is at least $\binom{k}{2}/2$ |
| 4, zero sum | $d_*$ | The construction has the best possible orientation |
| 4, other | $(4a-3/2)/3$ | Expected absolute sum is at most $3/2$ |
| 5 | $(5a-2)/4$ | Expected absolute sum is at most 2 |
| $h\ge6$ | $(ha-\sqrt{ha})/(h-1)$ | Cauchy–Schwarz |

For $k=3$ the absolute sum is 1 or 3 and its second moment is 3, so the mean is $3/2$. For four known masks with nonzero total, they are independent or one is independent of the other three. Adding that last fair sign to an odd sum preserves its expected absolute value. For five known masks use $|z|\le(z^2+3)/4$ for odd integers $z$. The last row increases with $h$ for $a\le1$, by differentiation. The script checks every competing bound, including $h=6$, against $d_*$ with exact arithmetic. Thus the total number of saved bits cannot exceed $A/d_*$.

## A general space versus access bound

Let $\beta=2p-1>0$. For every $1\le t\le n$,

$$
\sum_{j=0}^{t}\binom{B}{j}\ge\beta^2 2^n.
$$

Fix the training masks and all independent coins, averaging over the hidden rule. Every output is computed by a depth-$t$ decision tree in the stored bits, hence lies in the span of their monomials of degree at most $t$. The $N$ target parities are orthonormal functions of $x$. Their squared projection lengths sum to at most the stated dimension. Each prediction has norm one. Cauchy–Schwarz bounds mean correlation by $\sqrt{\mathrm{dimension}/N}$, uniformly in the fixed quantities.

For $p=0.9$ this implies $B\ge n$ since $2^{n-1}<0.64\cdot 2^n$. The usual binomial bound gives $B\ge(t/e)(0.64\cdot2^n)^{1/t}$. Conversely, split any consistent solution into $t$ balanced blocks. For $n=kt+r$ with $0\le r<t$, the block tables use $(t+r)2^k-t$ bits. Thus whenever 90% is feasible,

$$
B^*(n,t)=\Theta\left(t\,2^{n/t}\right).
$$

This order hides the finite dependence on training data exposed by the first table. Related work studies inner products in the bit-probe model, including [Chen, Grigorescu and de Wolf, Appendix A](https://homepages.cwi.nl/~rdewolf/publ/other/cgw13_sicompfinal.pdf).

## When the learner and executor share one memory limit

Count peak mutable bits across training, construction and execution. Permit a single pass of independent random examples. For $n+3\le m=2^{o(n)}$, at 90% accuracy the required peak memory is

$$
\Theta\left(\max\{n^2,\ t\,2^{n/t}\}\right).
$$

The training term follows from [Raz, Fast Learning Requires Good Memory, Theorems 1 and 2](https://arxiv.org/abs/1602.05161). His result concerns recovery of the hidden rule. To apply it to prediction, fix coins to get at least 90% mean accuracy. With probability at least 60% over rule and data, the final predictor has accuracy strictly above 75% on fresh masks. At most one parity can be this close to a given predictor, since different parities disagree on half the masks. Label each terminal state with that parity if one exists. This gives constant-probability recovery without increasing the width of the branching program. The proof allows arbitrary terminal labels. It does not require the learner to find the closest parity efficiently.

For the upper bound, streaming elimination keeps $O(n^2)$ bits. After $n+3$ samples the probability of a deficient span is at most $(2^n-1)2^{-n-3}<1/8$ by a union bound over nonzero null vectors. A consistent solution therefore exceeds 90% mean accuracy. Build the block tables after discarding the equations.

With exponentially many random examples, keep a running record of labels for the $n$ individual switches whenever those singleton masks happen to appear. After $\lceil 2^n\ln(10n)\rceil$ samples the probability of missing any switch is at most $1/10$. This needs $O(n)$ work bits. If the learner can choose the tests, just ask for the $n$ singletons. In either case peak memory falls to $\Theta(t\,2^{n/t})$.

The crossover occurs when $u=n/t$ solves $2^u/u\approx n$, or $u=\log_2 n+\log_2\log_2 n+O(1)$. With few reads, the deployed table dominates. With many reads, the temporary cost of discovering the rule can dominate. The quadratic lower bound is asymptotic and does not assert a particular RAM requirement at 64 switches.

## Verification

Run `python3 -B check_space_time.py`. It computes the 64-switch bounds with rational arithmetic, independently enumerates all 4,096 four-test designs and 2,186 signed query groups in dimension three, and checks every block-table answer at all six read limits in dimension six. The finite tests check the calculations. No neural model was trained and publication novelty has not been established.
