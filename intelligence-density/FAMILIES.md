# Can a learner name the rule and give the answer?

*16 December 2026 · A companion to [Wrong priors](SHIFT.md)*

With four possible families, 13 random labels can give the following optimal scores, attained by the same learner.

| Criterion | Probability |
|---|---:|
| Correct family | 91.1919% |
| Correct answer | 94.1336% |
| Both correct on the same task | **89.7296%** |

At a joint 90% target, a fourteenth label is necessary. The distinction matters when a system must choose the right domain and then act within it.

## Why the number of families is insufficient

Keep the 8-bit task input, 56-bit affine output, uniform 64-bit questions and fresh reversal from [Meta](META.md#the-experiment). The family is now hidden and drawn uniformly from $C$ possibilities. The learner sees $m$ random questions and labels, then predicts the family name and the next answer.

Consider the distinct maps $F_0(w)=0$ and $F_1(w)=w_1 e_1$. Half the time they agree. Even seeing the entire task rule leaves best identification at 75%. With the two constant maps $0$ and $e_1$ the graphs are disjoint and identification tends to certainty. Both catalogs have two families. The exact cost also depends on what the encoder sees and what the learner knows in advance.

For any fixed catalog and $m\ge1$, subtract the first label to remove the reversal. Fix the remaining $t=m-1$ observation masks $H$ and the fresh difference mask $q$. For each transcript $y$, count the candidate pairs (family, input) by family $i$ and test answer $b$, obtaining counts $n_{y,i,b}$. Overlapping graphs count with multiplicity. The optimal joint score is
$$
\frac{1}{256C}\mathbb E_{H,q}\sum_y\max_{i,b} n_{y,i,b}.
$$
For identification alone sum over $b$ before maximizing. For prediction alone sum over $i$ first. For a prior on catalogs and an encoder, replace counts by their conditional means given the message, then average over messages. Maximizing over partitions of a finite catalog prior into at most $2^G$ cells gives an exact finite optimization. A shared random seed cannot beat the best fixed seed for this mean criterion.

## A disjoint catalog with exact thresholds

Take $C=2^c$ and let a uniform hidden tag $z$ of $c$ bits choose the family. Its switch vector is
$$
X=(w,z,L(w,z)),\qquad w\in\mathbb F_2^8,
$$
where $L$ is one affine map from $8+c$ to $56-c$ bits. Each family is a different map $w\mapsto(z,L(w,z))$. The tag is a hidden part of the answer rule. It is **not** supplied as an input to the learner.

First give the learner $L$. Subtract its offset and reduce the masks. The coefficient of each original free variable includes its own independent uniform mask bit, so the new masks are uniform in dimension $8+c$. A version retaining only some complete output rows leaves $d=8+k$ free local coordinates if $k$ rows are omitted. For the omitted rows we assume independent uniform coefficients and offsets, as in Meta. Their outputs in one new task are independent uniform bits.

Let $h$ be the rank of the $t$ observations on the $d$ local coordinates. Let $r$ be the full rank after adding the $c$ tag columns. Conditional on the masks, every compatible tag has $2^{d-h}$ solutions. There are $2^{c+h-r}$ equally likely tags. Write $v=2^{r-h-c}$. The three exact optima are
$$
P_{\rm id}=\mathbb E v,\quad
P_{\rm ans}=\frac{1+\mathbb E\,2^{r-d-c}}2,\quad
P_{\rm joint}=\mathbb E\left[v\,\frac{1+2^{h-d}}2\right].
$$
The joint rule chooses a compatible tag, then makes the best prediction conditional on that tag. The test is determined within a tag precisely when its local mask annihilates the local kernel. This event has probability $2^{h-d}$ and is common to all compatible tags. If determined across all tags, their answers agree. Otherwise the unconditional answer is fair. This proves simultaneous attainment. Compute the ranks by adding the $d$ local columns first, then $c$ more. At rank $j$ the next column fails to increase rank with probability $2^{j-t}$. With no labels the optimal joint score is $1/(2C)$.

| Families | Labels for 90% identification | Labels for 90% prediction | Labels for 90% joint | Index bits if names shuffled |
|---:|---:|---:|---:|---:|
| 2 | 12 | 12 | 12 | 1 |
| 4 | 13 | 13 | 14 | 5 |
| 8 | 15 | 14 | 15 | 16 |
| 16 | 16 | 15 | 16 | 45 |
| 256 | 20 | 19 | 20 | 1,684 |

The first three columns use the complete map and the public tag names. The fourth charges a separate naming convention.

## Two ways to charge inheritance

**Known map, unknown names.** Give the learner $L$ and give the encoder an arbitrary permutation assigning names to tags. Require 90% joint accuracy in every family for every assignment. The exact feasible region is
$$
m\ge m_{\rm joint}(c),\qquad G\ge\lceil\log_2(C!)\rceil.
$$
Below the label threshold even the average fails with perfect naming information. Above it, uniform selection among compatible tags with fair tie breaking gives the same accuracy for every true tag by translation symmetry. The permutation index suffices. A message cannot succeed under two assignments that disagree at a tag. The task distribution for that tag would be identical, and two incompatible names cannot each get probability 90%. Thus all permutations require distinct messages. This is a worst-case guarantee. [Routing](ROUTING.md) instead gives a name at test time and asks the learner to use the law assigned to it.

**Unknown map, public names.** Draw $L$ uniformly and allow an arbitrary $G$-bit description. Score the mean over maps, tags and tasks. The complete map takes $(9+c)(56-c)$ bits. For 256 families the following bounds apply.

| Fresh labels | Necessary bits | Sufficient bits |
|---:|---:|---:|
| 19 | Impossible | Impossible |
| 20 | 751 | 816 |
| 24 | 683 | 748 |
| 32 | 547 | 612 |
| 48 | 275 | 340 |
| 60 | 71 | 136 |
| 66 | 1 | 34 |
| 67 | 1 | 17 |
| 68 | 0 | 0 |

For the lower bounds, joint success implies prediction success. Apply [Meta's arbitrary-message bound](META.md#lower-bound-for-arbitrary-messages) with input dimension 16 and output dimension 48. Without a message the full switch vector is uniform and the rank calculation with $d=56,c=8$ rules out 67 labels. For the upper bounds omit $m-20$ rows until none remain. Each saved row is 17 inherited bits. The joint formula certifies the score. Exact optimality of this row encoding among arbitrary compressed messages is open here.

Run `python3 -B check_families.py`. The script counts all raw observation and prediction transcripts for 12 small instances, including the reversal, then verifies the thresholds and size bounds with rational arithmetic.
