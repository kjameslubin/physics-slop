# When does one rule cost a whole extra copy?

*Research note · 15 December 2026 · A follow-up to the [hidden convention experiment](README.md#5-what-if-the-learner-has-to-infer-a-rule)*

A learner has worked out the signs of $n$ instruments relative to one reference. It has also learned whether the measuring device reverses its answer. To compare two instruments, it can read their two signs and the convention. What if only two bit reads are allowed?

**One shared convention increases the minimum storage from about $n$ to about $2n$ bits under a two-read limit.** A third read reduces the exact cost to $n$ bits. The lower bound permits nonlinear encodings, adaptive reads, and a vanishing fraction of wrong answers.

| Complete pair comparisons | One read, exact | Two reads, leading term | Three reads, exact |
|---|---:|---:|---:|
| Known convention | $\binom n2$ | $n$ | $n-1$ |
| One learned convention | $\binom n2$ | $2n$ | $n$ |
| A choice of $r$ independent learned conventions | $r\binom n2$ | $(r+1)n$ | $n-1+r$ |

Here $r\ge1$ is fixed as $n$ grows. Two reads give the same leading term for perfect accuracy and accuracy tending to one. For **90% accuracy** with one learned convention, the exact leading constant for parity storage is instead $2-\sqrt{0.4}\approx1.36754$. The fixed-error lower bound below requires parity storage. [Nonlinear storage](NONLINEAR.md) improves the upper bound to 1.31649 and gives an unrestricted lower bound of 1.13137 at 90%. The near-perfect result has no such restriction.

The comparison is about access to learned state. If a decoder receives the learned convention for free on every query, the extra cost disappears. Physical reads may fetch many bits at once. The proof makes no quantitative claim about neural weights or processor cycles.

## Start with one convention

Use binary notation. Each hidden value $x_i$ and the convention $s$ is an independent fair bit. A query asks for

$$
y_{ij}=x_i\oplus x_j\oplus s,\qquad i<j.
$$

The encoder can see the entire assignment. Alternatively, observe every comparison with item 1 and the comparison of 2 and 3. XOR the three triangle answers to find $s$. Then recover $z_i=x_i\oplus x_1$. This calibration uses $n$ labels. In the original experiment that sacrificed one instrument, apply the result to the $n-1$ calibrated instruments. Predictions involving the unobserved instrument still require a guess.

* **Three reads.** Store $s$ and $z_2,\ldots,z_n$. Read $s,z_i,z_j$, using the constant $z_1=0$. The complete answer table determines all $n$ stored bits, so this is optimal.
* **Two reads.** Store $z_2,\ldots,z_{n-1}$ and $z_2\oplus s,\ldots,z_n\oplus s$. Use the first list for the smaller index and the second list for the larger. This uses $2n-3$ bits. The next construction saves another bit. The proof below shows that no scheme saves a positive fraction of this number for large $n$.
* **One read.** Two distinct target parities are neither equal nor complements as functions of the assignment. They cannot use the same bit for exact answers.

**A smaller exact layout for $n\ge4$.** Keep $z_i\oplus s$ for all $i\ge2$. Store $z_5,\ldots,z_n$ and a single extra bit $T=z_2\oplus z_3\oplus z_4$. This costs $(n-1)+(n-4)+1=2n-4$ bits.

1. For a pair containing item 1, read the other item's adjusted sign.
2. For two items in $\{2,3,4\}$, let $k$ be the third. Return $T\oplus(z_k\oplus s)$.
3. Otherwise at least one endpoint is at least 5. Read its raw relative sign and the other endpoint's adjusted sign.

This gives an upper bound. The finite minimum for all encoders is not settled here. The simple two-read scheme puts the rule into many entries. The lower bound concerns total space. It does not force an optimal encoder to use this literal layout.

## A short proof for parity storage

Suppose every stored bit is a parity of the hidden bits, possibly complemented. Represent its coefficients by a vector over the binary field. Add a free zero vector for a missing read. An exact depth-two decision tree for a parity must express the target as a sum of at most two stored vectors. Indeed, on either nonempty branch of the first read, the target equals the second bit up to a constant, or is constant. The difference is constant on an affine hyperplane, so its linear part is zero or the first vector. A constant first read is simpler.

Separate the vectors by whether they contain $s$. Write $A,B$ for the two lists of their instrument parts, with zero in $A$. Every pair vector $e_i+e_j$ must be a sum $a+b$ with $a\in A,b\in B$. Counting such pairs gives the proposed $\sqrt 2\,n-O(1)$ bound. A projection strengthens it.

Project the $e_i$ modulo the span of $A$. If their affine dimension in the quotient is $d$, then $d\ge n-1-|A|$. Pick $d+1$ affinely independent projected points. All $\binom{d+1}2$ pair sums are distinct and must come from projected members of $B$. Thus $|B|\ge\binom{d+1}2$. If total storage is $O(n)$, this forces $|A|\ge n-O(\sqrt n)$. Exchange the lists for the same lower bound on $|B|$. The extra zero costs at most one entry.

This proof uses linear structure. The next argument removes that assumption.

## General theorem

Let $s$ be an independent uniform vector of $r$ bits and let $D$ be a fixed nonempty subset of the binary vector space $\mathbb F_2^r$. A query names a pair of distinct items and a mask $d\in D$. It asks for

$$
y_{ij,d}=x_i+x_j+d\cdot s\pmod 2.
$$

For example, a unit mask selects a single convention. A mask with two ones asks for the effects of both rules together. Only the mask is supplied with the query. The rule values must be stored.

Define the integer

$$
a(D)=\min\{|C|: C\subseteq\mathbb F_2^r,\ D\subseteq C+C\},
\qquad C+C=\{u+v:u,v\in C\}.
$$

The encoder writes $B$ bits before seeing the query. Its memory contents may be arbitrary functions of the assignment. The decoder knows $n,D$ and the query, has free computation, and can read at most two bits from the array. It can select its second address using the first result. It has no other information about the assignment. Score uniform pairs and masks on uniform assignments.

**Theorem.** Every sequence of such schemes with average error tending to zero satisfies

$$
B\ge a(D)n-o(n).
$$

Conversely $a(D)n$ bits suffice for zero error. The same leading result holds if any fixed $o(n^2)$ queries are excluded. Guessing on excluded queries changes average error by $o(1)$.

**Construction.** For each instrument store $z_i+c\cdot s$ for every $c\in C$. To answer mask $d$, use a fixed decomposition $d=c+c'$. XOR entry $c$ at $i$ with entry $c'$ at $j$. This works with $z_i=x_i+x_1$ and requires no learned information in the address selection. One may translate $C$ to contain zero. Only the part of $s$ used by the masks is needed if $C$ is projected onto their span.

For $D=\{e_1,\ldots,e_r\}$, translate any candidate $C$ to contain zero. Its remaining elements must span all $r$ independent directions. Thus $a(D)\ge r+1$. Equality follows by taking zero and the unit vectors. The ordered construction above costs $(n-2)+r(n-1)$ bits. The same triple bit works for all $r$ rules, reducing the cost to $(n-3)+r(n-1)$ for $n\ge4$. With three reads store $r$ rule bits and $n-1$ relative signs. Each rule is recoverable from a triangle under that mask. Exact storage is therefore $n-1+r$ for $n\ge3$.

The constant also distinguishes different uses of the same rules. For four independent rules asked separately, $a(D)=5$. Allow all 15 nonzero combinations and $a(D)=6$. Five elements offer at most ten nonzero pair sums. Zero, four unit vectors and the all-ones vector give all fifteen.

## Proof for arbitrary storage and adaptive reads

It suffices to treat $B=O(n)$, since the construction already gives that bound. Fix independent random coins for the encoder and decoder to attain at most the mean error. Write $Q=|D|\binom n2$ and let $\bar e=o(1)$ be the average error. Use signs $(-1)^b$ for bits in the first two steps. Distinct target signs $Y_q$ are distinct nonconstant characters of the independent bits. They have norm one and are mutually orthogonal under the uniform distribution.

### 1. Replace almost every adaptive answer by a product

Include the constant $+1$ among the $V=B+1$ memory functions. For each query choose the more probable branch of the first read. Orient the first sign $F$ so this branch is $F=1$, with probability $p\ge1/2$. On this branch the answer must be a constant or a signed second bit, denoted by $G$. A missing read can always use the constant. If the decoder has error $e_q$ on this query, then

$$
\mathbb E[Y_q F G]
=2\mathbb E[Y_q G\,\mathbf 1_{F=1}]-\mathbb E[Y_q G]
\ge 1-4e_q-|\mathbb E[Y_q G]|.
$$

For each fixed unsigned memory bit the sum of its squared correlations with all targets is at most one, by orthogonality. Summing over the bits also bounds the sum of squared correlations for the query-dependent choices of $G$ by $V$. Cauchy–Schwarz gives

$$
\frac{1}{Q}\sum_q\Pr(Y_q\ne FG)
\le 2\bar e+\tfrac12\sqrt{V/Q}=:\rho=o(1).
$$

Keep products with error at most $\delta=\sqrt{\rho}$. At most $\delta Q$ queries are lost. Make a graph with one vertex per memory function and an edge for each kept product, labeled by its target coefficient vector $(e_i+e_j,d)$. Constant signs on the two factors can be recorded as one edge sign. For large $n$, $\delta<1/4$. A loop gives a constant answer, and two different targets cannot both agree with the same product up to sign with error below $1/4$. Thus this graph is simple.

### 2. Make the labels exact on almost all edges

Delete vertices of current degree less than $h=\lceil16\delta V\rceil$ until none remain. This loses at most $Vh=o(n^2)$ edges. Every remaining component has diameter at most $3V/(h+1)$. Indeed, along a shortest path the closed neighborhoods of every third vertex are disjoint. Each contains at least $h+1$ vertices.

Choose a breadth-first spanning tree in each component. Each edge outside the tree closes a cycle of length at most $6V/(h+1)+1$. The probability that any product on this cycle is wrong is at most

$$
\delta\left(6V/(h+1)+1\right)\le 6/16+\delta<1/2
$$

for all sufficiently large $n$. The product of the signed memory products around a cycle is a constant, since each memory sign occurs twice. If the XOR of the target coefficient vectors were nonzero, the true product would be a fair sign, disagreeing with that constant half the time. This is impossible. Therefore each such cycle has vector sum zero.

Assign the zero vector to each root. Assign every other vertex the sum of the edge labels on its tree path from the root. On **every** remaining edge the two endpoint vectors sum to its target label, including edges outside the trees. Merge equal vectors. No loop or duplicate edge is created because the target vectors are nonzero and distinct.

We now have at most $V$ distinct vectors $(u,c)\in\mathbb F_2^n\times\mathbb F_2^r$. Their pair sums cover all but $o(n^2)$ required targets. This is a counting device. It does not assert that the original memory bits are linear.

For **one convention** the short projection proof already finishes the argument. Split these vectors by their convention coefficient. Among $d+1$ affinely independent projected positions, at most $o(n^2)$ of their pairs can be missing. Hence $\binom{d+1}2\le |B'|+o(n^2)$ for the opposite list $B'$, forcing $d=o(n)$. Each list has at least $n-o(n)$ members.

### 3. Locate the large groups of vectors needed for many rules

For a point $w\in\mathbb F_2^n$, form the group of available vectors whose first part is $w+e_i$ for some $i$. Call $w$ a center. Use $K=2^r$, a constant. Two distinct groups intersect in at most $2K$ vectors. A common first part must be at Hamming distance one from both centers, which leaves at most two possible first parts and $K$ choices for the other part.

Call a center large when its group contains at least $H=\lceil n^{2/3}\rceil$ vectors. There are $O(n^{1/3})$ large centers. Otherwise take $L=\lfloor 2V/H\rfloor+1$ of them. Their union has size at least $LH-2K\binom L2>V$ for large $n$. Here $V=\Omega(n)$ since the simple graph has $\Theta(n^2)$ edges. The same intersection bound shows that the total membership count in large groups is at most $V+O(n^{2/3})$.

Almost all remaining edges have both endpoints in some common large group. To prove this, keep only the edges without such a group. Their endpoints have first parts at Hamming distance two. Count paths of length two in this last graph by their endpoints.

* Two vertices with the same first part have at most $V$ common neighbors. There are only $O(KV)$ such ordered pairs, including a vertex paired with itself.
* At distance two, write the first parts as $u$ and $u+e_i+e_j$. Any common neighbor's first part is $u+e_i+e_l$ or $u+e_j+e_l$, for $l$ distinct from $i,j$. Its edge to $u$ therefore lies in the group centered at $u+e_i$ or $u+e_j$. Only small groups can contribute. There are at most $2H$ common neighbors.
* At distance four, there are at most $6K$ common neighbors. Choose two of the four positions to change. No other distances are possible.

Consequently the sum of the squared degrees is $O(n^2+n^2 H)=O(n^{8/3})$. Cauchy–Schwarz bounds the number of these edges by $O(n^{11/6})=o(n^2)$.

### 4. Count the rule labels at each item

For each position $i$ let $C_i$ consist of all labels $c$ for which $(w+e_i,c)$ is available at any large center $w$. A membership contributes to only one position at that center. Therefore

$$
\sum_i |C_i|\le V+O(n^{2/3}).
$$

An edge in a common large group with first-part difference $e_i+e_j$ uses positions $i$ and $j$ in that group. Its mask belongs to $C_i+C_j$. Only $o(n^2)$ queries can fail this necessary condition.

There are at most $2^K$ possible sets $C_i$, a constant. If a positive fraction of positions had $|C_i|<a(D)$ along a subsequence, a positive fraction would have the same deficient set $C_*$. Some $d\in D$ is absent from $C_*+C_*$. Every pair within this fraction would miss that mask, contradicting the bound on missing queries. Thus $a(D)n-o(n)\le\sum_i|C_i|\le B+1+o(n)$, as required.

## Fixed error for one convention and two reads

Assume each memory bit is a parity of the assignment, possibly complemented. Keep adaptive decoding. For a fixed accuracy $1/2<P\le1$ put $\beta=2P-1$. The minimum storage to leading order is $b n+o(n)$ with

$$
b=
\begin{cases}
\sqrt{2\beta} & 0<\beta\le1/2,\\
2-\sqrt{2(1-\beta)} & 1/2\le\beta\le1.
\end{cases}
$$

**Construction.** Give each item its raw bit $x_i$, its adjusted bit $x_i+s$, both, or neither. When one raw and one adjusted bit can be read from opposite endpoints, return their sum. Guess otherwise. With relative signs, the reference item can cause $O(1/n)$ extra answerable pairs. The same decoder can ignore those gains.

* For $b\le1$, store the raw sign on fraction $b/2$ of items, the adjusted sign on a disjoint fraction $b/2$, and nothing elsewhere. The limiting fraction of answerable pairs is $b^2/2$.
* For $1\le b\le2$, store both versions on fraction $b-1$. Split the remaining $2-b$ equally between raw only and adjusted only. Only two raw-only items or two adjusted-only items require a guess. The limiting fraction answerable is $1-(2-b)^2/2$.

At 90% the second construction stores both versions on about 36.75% of items. It answers 80% of pairs exactly and guesses on 20%. This is also a valid upper bound for unrestricted storage functions.

**Lower bound.** Include the free zero vector. Call a target covered if its vector is a sum of two available vectors. A covered target is exactly answerable. On any nonempty path of an adaptive tree for an uncovered target, conditioning on the bits read restricts the uniform hidden assignment to an affine subspace. The target is independent of the path values because its vector is outside their span. Thus every leaf has accuracy 1/2 on this target. At least fraction $\beta$ of targets must be covered.

Choose one representing edge per covered target. There are $\Theta(n^2)$ edges and the endpoint labels are already exact. Apply Steps 3 and 4 above directly to this graph. They did not require every pair to be present. For all but $o(n^2)$ covered targets, the two sets $C_i,C_j\subseteq\{0,1\}$ must contain opposite labels. Their total size is at most $B+o(n)$.

Let $h$ be the fraction of nonempty sets and $u,v$ the fractions with just 0 and just 1, respectively. The average set size is $b'=2h-u-v$. The covered fraction is at most

$$
h^2-u^2-v^2+o(1)\le h^2-(2h-b')^2/2+o(1).
$$

For fixed $b'$ the expression on the right increases up to $h=\min(b',1)$ on the feasible interval, since its derivative is $2(b'-h)\ge0$. Substitution gives precisely the two coverage formulas in the construction. They increase with $b'$. Invert them at $\beta$ to obtain the lower bound. Integer rounding affects the fraction by $O(1/n)$ and can be handled by rounding the sizes up.

## One learned law shared by several projects

Take a fixed number $M$ of independent projects. Each has $n$ fresh signs. All use the same $r$ independent conventions. The query names one project, one pair inside it and one convention, uniformly. The encoder may mix all projects in one array. The decoder starts each question with no learned state outside the array.

| Cost | Two bit reads | Three bit reads |
|---|---:|---:|
| Total storage | $(r+1)Mn+o(n)$ | $M(n-1)+r$ exactly |
| Extra leading cost of the rules over known conventions | $rMn$ | $r$ extra bits in total |

Use the proof with $Mn$ positions. The number of required queries is still quadratic in $Mn$ because $M$ is fixed. In Step 4 apply the deficient-set argument inside each project. Thus mixing the projects cannot evade the leading lower bound. For three reads the triangle argument recovers every rule and every project's relative signs, proving exact optimality. The table compares storage for complete exact answers.

The order of limits matters. At $n=4$ and one convention, use the four-bit construction separately on each project. For arbitrarily many projects the exact two-read optimum is between $3M+1$ and $4M$ bits. The lower bound counts three relative signs per project and one shared convention, all recoverable from complete answers. The resulting ratio to the three-read minimum is at most $4M/(3M+1)$. A large number of small projects alone cannot imply a factor of two.

For a different machine, allow a batch of questions to keep the rules in a register after reading them once. Reading $r$ bits at the start and at most two per pair now suffices with $M(n-1)+r$ stored bits. Over $L$ questions that is at most $2+r/L$ array reads per answer. This counts the register separately and changes the model. The experiment to run on a real system is to vary which state persists across questions, holding the available evidence fixed.

The [discovery experiment](DISCOVERY.md) asks how many projects identify a reusable rule. This note grants the encoder perfect identification. It isolates the additional cost of making an already known rule available for each decision.

## Verification and scope

Run `python3 -B check_rule_reads.py` in this directory. The checks cover every assignment and pair for the ordered and triple layouts at $n=3$ through $7$ and $r=1$ through $3$, with the triple layout starting at $n=4$. They also test the adaptive inequality on all $2^{24}$ triples of truth tables over eight points for one fixed target, plus cycle labelings, center intersections and small difference sets. For one rule at $n=3,4,5$, exhaustive enumeration of parity storage gives exact optima of 3, 4 and 6 bits respectively. The checks also optimize the four item types by enumeration for small sizes. Finite checks cannot verify an asymptotic lower bound. No learning run or claim of publication priority is involved. The [sparse inner product literature](https://homepages.cwi.nl/~rdewolf/publ/other/cgw13_sicompfinal.pdf) is relevant background for the bit access model.

[Nonlinear storage at fixed positive error](NONLINEAR.md) beats the parity construction. The exact leading constant at 90% remains open between 1.13137 and 1.31649.
