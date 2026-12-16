# How much does it cost to know which rule applies?

*16 December 2026 · A change to the [breadth experiment](BREADTH.md)*

Give the learner a catalog of 224 rules. Each rule describes how to learn a whole family of new tasks. Randomly shuffle the names on the catalog. How much does that cost?

| Information available to the learner | Fresh examples needed for 90% |
|---|---:|
| No information about the rule at this name | 67 |
| All 224 rules, with their names removed | **18** |
| All 224 rules, with the correct names | **11** |

The middle result is exact for this catalog distribution. The first row uses the uninformed learner in [Inheritance](INHERITANCE.md#exact-accuracy), with no catalog. The rows give the minimum for **mean** accuracy on an isolated task.

There is also a sharp storage result. With the catalog supplied for free, how many additional bits must the learner inherit to reach 90% after 11 labels on **every** family, with probability at least 99% over the catalog and the name assignment?

**Exactly 1,431 bits.** A complete index costs $\lceil\log_2(224!)\rceil=1,431$ bits. Even an arbitrary compressed message and a learner that only needs 90% accuracy require the same number.

The critical calculation is that with 11 labels, even ambiguity between **two** ordinary entries reduces the best possible mean accuracy from 94.1488% to 89.8622%. The gap below 90% is small. The exact result depends on the threshold.

## What changes

Take the first 224 test families in [Breadth](BREADTH.md#build-the-same-240-targets-for-both-teachers), those governed by $P$. The 16 independent $Q$ families are outside this experiment. Replace the public site identifiers by opaque names, assigned by one uniform random permutation independent of $P$.

The catalog supplies the 224 maps $F_i(w)=A_iw+c_i$ in site order. A task draws uniform $w$ on eight bits and an independent fair reversal bit $b$. Its answer on a uniform 64-bit question $q$ is $q\cdot(w,F_i(w))+b$ modulo two. With $m$ examples, subtract the first label from the others and from the requested answer. Conditional on the first question, this leaves $t=m-1$ independent uniform binary linear observations and one independent uniform test of the vector $(w,F_i(w))$. The first label is fair and conveys nothing about that vector.

An episode starts with a single name. With no index the learner has no observations of the random naming from any other episode. When an index is permitted, the encoder knows the permutation and sends a fixed-length message before the requested name is drawn. Accuracy for one name averages over fresh tasks, masks and inference coins. Computation and memory access are unrestricted.

## Almost all catalogs separate every pair

For two distinct entries consider the 17 vectors consisting of the eight columns of each of the two graph maps $(I,A_i)$ and $(I,A_j)$, and the displacement $(0,c_i+c_j)$. They are independent over the binary field exactly when the 56 by 9 matrix $[A_i+A_j\mid c_i+c_j]$ has full column rank. The latter is a uniform matrix by pairwise independence of the laws.

Any of 511 nonzero combinations of its columns vanishes with probability $2^{-56}$. The chance that some pair fails is therefore at most

$$
\delta=\binom{224}{2}511\,2^{-56}<2^{-32}.
$$

Call the other catalogs regular. The graphs in a regular catalog are disjoint. The following calculations condition on any fixed regular catalog.

## Why an unordered catalog takes 18 examples

With no information about the name assignment, the true vector is uniform on $N=224\cdot256=57,344$ possibilities. At 11 labels the squared-correlation bound from [Meta](META.md#lower-bound-for-arbitrary-messages) gives accuracy at most $(1+\sqrt{2^{10}/N})/2<56.682\%$. The same rounded bound holds after adding $\delta$.

Fix the true vector. Let $K$ count false candidates that agree with all $t$ observations. Put $u=2^{-t}$. Each false difference is nonzero and any two are linearly independent. Thus
$$
a=\mathbb E K=(N-1)u,\quad b_2=\mathbb E\binom K2=\binom{N-1}2u^2,\quad
\mathbb E\binom K3\le c_3=\binom{N-1}3u^3+b_2/3 .
$$
For the last inequality, a pair of differences can complete at most one dependent triple. Each dependent triple contains three pairs and survives with probability $u^2$.

**At 17 labels** the probability of a false survivor is at least $a-b_2$. Conditional on the observations the survivors are equally likely. If there is a false survivor, even revealing the unordered pair of the truth and a uniformly chosen other survivor leaves two equally likely answers that disagree on half the test masks. Hence accuracy is at most $1-(a-b_2)/4$. Including exceptional catalogs gives at most **87.6952%**.

**At 18 labels** choose a uniformly random consistent candidate before the test. Given $K$, the error is $K/[2(K+1)]$. For integer $K\ge0$,
$$
\frac{K}{2(K+1)}\le \frac K4-\frac16\binom K2+\frac18\binom K3.
$$
Subtracting the left side gives $K(K-1)(K-2)(K-3)/(48(K+1))$. The error is at most $a/4-b_2/6+c_3/8$. Subtracting $\delta$ from the resulting accuracy still gives **90.0844% or better**. This construction works for every true vector of every regular catalog. More observations can be ignored. The two bounds establish the exact threshold.

[Hidden sites](HIDDEN_SITES.md) derives the same 18-label threshold with a stronger 90.757% guarantee on at least 99.975% of worlds. It uses a different decision on triples of candidates and controls dependencies across sites. The random consistent choice here needs only distinct vectors for the sample bound.

## Two possible assignments at one name

Fix two different entries in a regular catalog. Grant the learner both candidates and make each equally likely. Translate one graph to the origin. The 17 independent directions above imply that the observation matrix acts as two independent uniform $t$ by 8 matrices on the graph directions, with a uniform independent displacement between the two images. Translation changes the observed and requested bits by known amounts.

Here is the exact calculation for graphs of dimension $d$ with $2d+1$ independent directions including the displacement. Let $h,j$ be the two ranks. The images have $2^h,2^j$ label strings. Each string in the first image has $n=2^{d-h}$ candidates there. The second has $k=2^{d-j}$ per string. The expected number of shared strings, conditional on the two linear parts, is $2^{h+j-t}$ by the uniform displacement.

For a fixed observation string, sum the signs of the candidate answers to a random test. The absolute value of this sum is the advantage of a majority vote in counts of correct minus incorrect answers.

* In a single graph the candidates form an affine space. The sign sum has magnitude $n$ with probability $1/n$ and is zero otherwise. Its expected magnitude is one.
* In a shared string the two sums have independent nonzero events because the two direction spaces are independent. When both are nonzero the relative sign is fair because of the extra displacement direction. Their expected combined magnitude is $2-1/\max(n,k)$. Indeed simultaneous nonzero sums cost $\min(n,k)$ in expected magnitude and occur with probability $1/(nk)$.

Sum over all observation strings and divide by the $2^{d+1}$ possible true vectors. The optimal accuracy is
$$
p_{\rm pair}(d,t)=\frac12+\frac{1}{2^{d+2}}
\mathbb E\!\left[2^h+2^j-
\frac{2^{h+j-t}}{\max(2^{d-h},2^{d-j})}\right].
$$
Each rank starts at zero. At rank $s$ a new random row increments it with probability $1-2^{s-d}$. The ranks are independent. This gives
$$
p_{\rm pair}(8,10)=0.8986216740099\ldots < 0.9 .
$$

## Why the entire index is necessary

Fix a regular catalog, a message and a name. The corresponding learner cannot reach 90% on two different entries assigned to that name. Otherwise its mean on their equal mixture would be at least 90%, contrary to the pair calculation. This applies to randomized inference as well.

Consequently each message can succeed on every name under **at most one permutation** of this catalog. With $W$ additional bits, the probability of success on all 224 names is at most $\delta+2^W/224!$. Thus
$$
W\ge\left\lceil\log_2((0.99-\delta)\,224!)\right\rceil=1,431.
$$
Sending the permutation's index in lexicographic order attains this. The lower bound applies when requiring all names simultaneously. It does not require the learner to output the assignment.

## Charge for both the catalog and the index

Now the encoder sees Teacher A's panel and the name assignment. Only one $G$-bit message passes to the learner. It can encode the two jointly. The required size for 11 labels and the same simultaneous guarantee lies between **8,942 and 9,495 bits**.

For the upper bound send the 8,064 bits of polynomial information and the 1,431-bit index. For the lower bound fix a message. On any regular catalog at most one permutation can work. Also, if any permutation works, the first 16 catalog sites must work with 16 distinct names. There are $224!/208!$ such assignments. For each fixed assignment the 16 laws are independent and the [one-family probability bound](BREADTH.md#the-one-family-probability) gives probability at most $\eta_{11}^{16}$ that all 16 succeed. We use this bound before conditioning on regularity.

Take a union bound on those assignments, multiply by $1/224!$ for the independent permutation, then sum over messages. The result is
$$
0.99\le\delta+\frac{2^G\,\eta_{11}^{16}}{208!}.
$$
Rounding up the implied logarithm gives 8,942. The remaining gap allows for joint coding.

The index experiment grants the assignment to the encoder. If discovery has no way to observe it, no amount of extra polynomial data can supply it. The 18-example result uses that information boundary.

Run `python3 -B check_routing.py`. It checks the two-graph formula against full transcript enumeration in eight small cases, checks the sample bounds on 192 small sets of candidates and sample sizes, and certifies the integer thresholds with rational arithmetic.
