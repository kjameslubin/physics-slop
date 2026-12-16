# What does it cost to discover the rule for combining two things?

*16 December 2026 · Hiding the representation in [Breadth](BREADTH.md) · [Guide](INDEX.md)*

A learner gets a left symbol, a right symbol and a result. There are 256 possible symbols in each role. All three alphabets have been scrambled separately. The learner has to discover which arithmetic works and how to translate the symbols into it.

The arithmetic could be addition of bytes with wraparound. It could be eight separate one-bit additions, with no carries between bits. It could use several blocks of other sizes. Under the three separate scramblings even the visible operation's identity and order of arguments can be misleading.

**Every pair of columns is independent and uniform.** Even infinitely many independent observations of just two columns at a time reveal zero information about the operation. Complete triples make discovery possible.

| Resource | Result for 256 symbols |
|---|---:|
| Literal table of results | 524,288 bits |
| Smallest inherited message meeting the learning target | **5,030 bits exactly** |
| Direct description using three dictionaries and the arithmetic type | 5,057 bits |
| Chosen examples to learn the operation | **629 necessary, 764 sufficient** |
| Earlier examples if inputs are random | [A sharp asymptotic threshold](PASSIVE.md) |

The target is 90% accuracy after 11 labels on at least 99% of fresh input contexts, in every world. Neither the decoder nor the teacher may use a hidden table for free. The fixed learning procedure and the allowed class of operations are public. The 5,030 bits measure what must be learned about a world. They do not measure the size of the general learning procedure.

## 1. What the learner has to discover

Put $n=2^d$. Choose an unordered partition $\lambda$ of $d$ into positive integers. It specifies an addition rule
$$
K_\lambda=\prod_{j}\mathbb Z/(2^{\lambda_j}\mathbb Z).
$$
For $d=8$ there are 22 choices, including $(8)$ and $(1,1,1,1,1,1,1,1)$. Independently relabel the two inputs and the output by bijections $\alpha,\beta,\gamma$ from their respective alphabets into $K_\lambda$. The hidden operation $T$ satisfies
$$
\gamma(T(a,b))=\alpha(a)+\beta(b).
$$
Call one observation of $(a,b,T(a,b))$ a discovery example. With independent uniform inputs, the output is uniform conditional on either input since every row and column is a permutation. This holds separately in every world. The pairwise impossibility assumes fresh independent draws with no way to match the separate pairs back into triples.

The arithmetic types really differ. After recovering coordinates with a common identity, repeatedly doubling an element can reveal where carries occur. More precisely, the number of elements annihilated by $2^k$ is $2^{\sum_j\min(k,\lambda_j)}$. Successive differences of its logarithm give the counts of blocks of size at least $k$. Thus no group isomorphism identifies two distinct partitions.

## 2. Connect the operation to learning new tasks

The learner inherits one message. A new context supplies seven independent uniform input pairs $(a_i,b_i)$. Their seven hidden output bytes form a 56-bit offset $c$. A fresh task draws eight independent switches $w$ and a fair reversal bit $b$. As in [Inheritance](INHERITANCE.md), a uniform 64-bit question $q$ has answer
$$
q\cdot(w,c)+b \pmod 2.
$$
This uses the constant-map case of the affine family. The seven results are hidden. The learner must infer the fresh switches even when it knows the operation. The discovery interface gives one symbol result per example. The lifetime interface gives one binary label per example. Count these separately.

A context passes if its expected prediction accuracy after 11 random labels is at least 90%. This expectation includes fresh tasks, masks and inference coins. Use one fixed message per world before the contexts arrive. Require at least 99% of contexts to pass. There is no transfer of state between test contexts. A context is a fresh combination of seven inputs, not a claim of seven independent new professions.

**One message cannot work in two distinct worlds.** Two steps prove this.

1. At a fixed context, two different offsets cannot both pass with the same message. On their equal mixture the switch vector is uniform on a known nine-dimensional affine space, even if we give both offsets to the learner. Its best mean after 11 labels is $P_9(11)=89.0009\%$. With the correct offset it is $P_8(11)=94.1488\%$. These follow from the [rank calculation](INHERITANCE.md#exact-accuracy). Thus the criterion tests the ability to prepare a fast learner.
2. Two different allowed tables disagree in at least $n$ cells. Otherwise, since a changed row must differ in at least two cells, more than half their rows agree. Use one common row $R_0$ to turn each row $R_a$ into a permutation $R_a R_0^{-1}$ of the output alphabet. Within either table these permutations form a group of $n$ translations. The two groups share more than half their members, so they coincide. Indeed, a proper subgroup and a disjoint translate would each fit inside the group. Distinct translations disagree at every symbol. A single differing row would therefore cost $n$ cells, a contradiction.

At $n=256$ two tables consequently give different offsets on at least $1-(255/256)^7=2.7025\ldots\%$ of contexts. Two learners that each pass on 99% with the same message could disagree on at most 2%. This contradiction reduces the learning target to exact table identification. Conversely an exact table succeeds on every context. The argument uses a fraction of contexts that pass individually. A single pooled 90% average would be a different problem.

## 3. Count genuinely different operations

Counting all permutations separately would overcharge the learner for choices of internal coordinates. Suppose two triples of dictionaries give the same table. Composing the old and new dictionaries gives bijections $u,v,w$ between their arithmetic spaces with
$$
u(x)+v(y)=w(x+y).
$$
Set each argument to zero in turn. Subtracting the constants shows that $w(z)-w(0)$ is a group isomorphism. Conversely an isomorphism and arbitrary input shifts $u(0),v(0)$ always work with their sum as output shift. Therefore each table of type $\lambda$ has exactly $n^2|\operatorname{Aut}(K_\lambda)|$ dictionary descriptions.

The number of distinct tables is
$$
L_n=\sum_{\lambda\vdash d}\frac{(n!)^3}{n^2|\operatorname{Aut}(K_\lambda)|},
\qquad
|\operatorname{Aut}(K_\lambda)|
=2^{\sum_{i,j}\min(\lambda_i,\lambda_j)}
\prod_s\prod_{j=1}^{m_s}(1-2^{-j}),
$$
where $m_s$ is the multiplicity of part $s$. To count endomorphisms choose the image of each generator. In a block of size $2^b$, a generator of order $2^a$ has $2^{\min(a,b)}$ possible images. Modulo twice the group the matrix is block triangular, since maps from smaller to larger blocks have even coefficients there. The equal-size diagonal blocks are uniform binary matrices. A block of width $m$ is invertible with probability $\prod_{j=1}^m(1-2^{-j})$ by choosing independent columns. Invertibility modulo two suffices. If the image $H$ satisfies $H+2K=K$, substitution repeatedly gives $H+2^jK=K$ until $2^jK=0$.

At 256 symbols, $\log_2 L_n=5029.7751392967\ldots$. Distinct tables need distinct messages by Section 2. Ranking the tables in lexicographic order suffices, so the optimum is **5,030 bits**. The same lower bound holds for 99% preparation success under a uniform table prior because $0.99L_n>2^{5029}$. Ranking is an existence argument. Three permutation indices and five bits for the type use $3\lceil\log_2(256!)\rceil+5=5,057$ bits. These describe the table without enumerating every possible table at decode time.

Only five bits of this latter representation select the type of arithmetic. Most of the variable cost comes from aligning the three vocabularies. If we restrict the arithmetic to ordinary cyclic addition, the same count still requires 5,029 bits. The example distinguishes the cost of representing a discovered language from the cost of picking a name for it.

## 4. A learner that constructs its own coordinates

A decision tree of $T$ chosen examples has at most $n^T$ leaves because inputs are chosen by the learner. Hence $T\ge\lceil\log_n L_n\rceil=629$ at 256 symbols. Here is an algorithm using at most $3n-4=764$. It needs no list of the 22 cases.

**Align the three alphabets.** Pick base symbols $a_0,b_0$. Learn the maps $L(a)=T(a,b_0)$ and $R(b)=T(a_0,b)$. Their common corner is $e=T(a_0,b_0)$. Each axis is a permutation, so its last missing value follows by exclusion. This takes $2n-3$ calls in total. Define
$$
x\circ y=T(L^{-1}(x),R^{-1}(y)).
$$
Under the coordinates $z\mapsto\gamma(z)-\gamma(e)$, this is the hidden group addition. It has identity $e$ even when the original three alphabets have no visible relation.

**Grow the coordinate system.** Start with the subgroup $H=\{e\}$. If some symbol $x$ is outside it, add $x$ to every member of $H$ to obtain the next layer $x+H$. The first entry $x+e=x$ is free. Continue adding $x$ to make new layers. In each layer first test its representative $jx$. Stop at the first return $rx=h_0\in H$. Before that return the layers are disjoint. The new elements cost $(r-1)|H|-1$ calls plus the one closing call. Thus each expansion costs exactly the number of new symbols. All expansions together cost $n-1$.

Store the ordered layers, their lengths and each carry relation $rx=h_0$. A new element has a unique representation $h+jx$, with $0\le j<r$. Add the two layer indices, reduce modulo $r$ and carry $h_0$ into the earlier subgroup when needed. Continue recursively. Commutativity is the key assumption. The resulting representation evaluates every table entry. Counting element orders now identifies the block sizes too.

**Space during discovery.** Each expansion at least doubles $|H|$, so at most $d$ carries are needed. The two axes and the ordered output symbols take $3n d$ bits as plain arrays. Carry records, counters and a recursion stack cost $O(d^2)$ bits. Linear scans can replace inverse dictionaries. This gives a learner with $3n\log_2 n+O(\log^2 n)$ peak bits, including its retained representation. It may discard each example after using it. No $n^2$ table is required.

If all information available after discovery must fit through this memory, the counting lower bound is $3n\log_2 n-O(n)$ bits already from the cyclic type. Indeed its automorphisms are the $n/2$ choices of an odd image for the generator, and $\log_2(n!)=n\log_2 n-O(n)$ by integration. Thus the leading peak-memory cost is sharp for exact discovery. The example count is also sharp to leading order, $3n+O(n/\log n)$. These asymptotic statements concern exact table recovery. The numerical 99% reduction used $n=256$.

## 5. What if those rules of composition are wrong?

Keep the same three uniform pairwise distributions and the same learning target. Write each input as a seven-bit block and a low bit. Draw 16,384 independent fair switches $s_{ij}$. Define
$$
T((i,u),(j,v))=(i\oplus j,\ u\oplus v\oplus s_{ij}).
$$
Each row and column is again a permutation. One completed triple reveals one switch. Switching a block changes all four entries in that block. If two switch settings share a successful message and differ in $k$ blocks, Section 2 forces
$$
1-(1-k/16384)^7\le0.02,\qquad k\le47 .
$$
Every message cell lies in a radius-47 Hamming ball around any of its members. Hence the inherited length is at least
$$
\left\lceil16384-\log_2\sum_{j=0}^{47}\binom{16384}j\right\rceil
=\mathbf{15,924}\text{ bits}.
$$
That many chosen examples are also necessary because each query has only two possible results at its chosen inputs. Learning all 16,384 switches suffices. The comparison prices the public structural assumption. The same pairwise evidence is consistent with very different amounts of reusable structure.

## 6. Can the learner tell which organization it faces?

Hide the choice between the two models. For the switch model, independently of its switches, also scramble the three alphabets by any fixed bijections. This prevents the learner from using the visible high bits as an immediate shortcut.

First learn the two axes as in Section 4, using 509 examples. Select seven independent pairs of uniform output names $x,y$. For each, spend two further examples comparing $x\circ y$ with $y\circ x$. Reject the abelian hypothesis on any difference.

* No member of the first class is ever rejected. Those 509 examples are reusable for learning the whole operation. With 14 additional probes, identification and reconstruction on this branch cost at most 778 examples together.
* A random switch table passes all seven tests with probability below **0.924%**. The 523-example test selects the model. Recovering the complete switch table is a separate cost. Querying all remaining entries is one upper bound when the scrambling is hidden.

**Proof.** In the hidden switch representation, translate block indices so the chosen base row and column have block index zero. Write $s$ for this reindexed array. The two output names induce independent uniform seven-bit block indices $i,j$ relative to the output corner. Substituting the axis translations into the switch formula, the two results differ precisely when
$$
s_{ij}\oplus s_{ji}\oplus s_{i0}\oplus s_{j0}\oplus s_{0i}\oplus s_{0j}=1.
$$
Condition on the scrambling and the switches on the base row and column. For a fresh unordered pair of distinct nonzero indices, the two off-axis switches are independent fair bits untouched by earlier probes. A probe may be uninformative if an index is zero, the indices coincide, or the unordered pair has already appeared. Even on the seventh probe the conditional probability of these exceptions is at most $3/128+12/128^2$. Hence the chance of seven passes is at most
$$
\left(\frac{1+3/128+12/128^2}{2}\right)^7=0.00923409\ldots .
$$
This guarantee averages over independent random switches and probe choices. Particular switch tables can belong to both models. In that case no test can identify the historical source of the operation from its behavior alone.

## What the calculation leaves open

The learner discovers generators, translations, carries and the arithmetic type. It is still given a research hypothesis about how the observations can fit together. [Random discovery](PASSIVE.md) shows how much unordered evidence suffices to reconstruct the same operations by solving relations. A further problem is to price the search over incompatible hypotheses when the data can support several of them.

Run `python3 -B check_language.py`. The script counts the 576 distinct four-symbol tables exhaustively. It tests the chosen-example algorithm on a seeded shuffle of each of the 22 types at order 256. It checks all 1,441,792 resulting entries against the true tables. It checks the commutation formula on all 65,536 pairs of one independently scrambled switch table. The verification code materializes tables for comparison. The space bound above is for the streaming representation. No claim of publication priority is made.
