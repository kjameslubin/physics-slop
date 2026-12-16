# How small can a system be and still generalize?

*Research note · 15 December 2026 · A solvable example for PGI*

[Guide to all notes](INDEX.md) · [What changed when we taught Qwen a new rule?](sst/EXPERIMENTS.md) · [Learning across tasks](META.md) · [Operating cost at small error](ERROR.md)

Suppose you have 100 instruments. Each either preserves the sign of a signal or reverses it. You can test two at a time. If A and B agree, and B and C disagree, you already know what will happen when you test A and C. That small inference is the kind of generalization we will study.

There are **4,950 pairs**. You could write down one answer for each. Or you could choose one instrument as a reference and keep just **99 bits**, one for each other instrument. To compare B and C, look up whether each agrees with the reference. If their bits match, they agree with each other. The shorter record saves space because you can combine two facts at the time of the question.

What if you have time to look up only one bit? What if you can tolerate a few mistakes? And how should you spend your tests if you have to work out what the instrument labels mean in the first place? This small problem lets us separate three costs that are easy to confuse when we ask how much a machine knows. We can count the evidence it needs, the bits it keeps and the bits it must consult to answer.

[Section 5](#5-what-if-the-learner-has-to-infer-a-rule) changes one detail. The instrument labels may all be reversed. Two sets of tests leave exactly one yes-or-no question unresolved. In one case that question affects every unseen answer. In the other it affects only pairs involving one instrument. The best possible scores are **50% and 98.98%**.

### How we count the cost

For a distribution $D$ of projects and queries, fix a machine and define

$$
B^*_D(p;m,T)=\min_{A}\{B(A)\mid\Pr_{D,A}[\text{success after }m\text{ observations}]\ge p,\ \mathrm{cost}(A)\le T\}.
$$

Use $+\infty$ if the target is impossible. Choose the learning algorithm before drawing the project. Fix what it can observe, how examples are selected and which resources $T$ caps. In the task below, $B$ counts the learned state, the rule family is given, and $T$ limits the bits read per prediction. In an offline deployment also charge the fixed package and cap time and working memory. Comparing the two accounting systems requires specifying what is shared.

Return to the case where the meaning of the labels is known. A connected set of comparisons lets us relate every instrument to the reference, directly or through a chain of other instruments.

For **90% accuracy on pairs**, after a connected set of comparisons, the answer depends sharply on the read limit. Let $n$ be the number of instruments and $N=\binom n2$ the number of possible pairs.

| Maximum bits read per question | Minimum retained bits, to leading order |
|---|---:|
| 1 | $0.7000 N$ |
| 2 | Between $0.8000 n$ and $0.8593 n$ |
| 6 | At most $0.8191 n$ (mean 2.724 reads) |
| 14 | At most $0.7748 n$ (mean 4.703 reads) |
| Unrestricted | $0.701882\ldots n$ |

One extra read changes the order of growth. The two-read lower bound is also strictly above the unrestricted minimum. Even the best compression can cost something at inference.

These are mathematical results for a specified task. They say nothing quantitative about bytes per neural parameter. Section 5 gives a separate example in which one unknown convention controls generalization. The derivations below use established methods. Priority for the combined statements has not been established.

## 1. Define the experiment

Each instrument independently preserves or reverses the sign of a signal, with equal probability. Write its hidden sign as $X_i\in\{-1,+1\}$. Training reveals the product $X_iX_j$ on selected pairs. For example, if A reverses relative to B and B reverses relative to C, A agrees with C. The absolute signs of all three can remain unknown.

A trainer sees the comparisons and writes at most $B$ bits into a fixed array. A decoder receives only the query and access to this array. It can choose each address using the query and the bits it has read. It can read at most $t$ bits. Computation is free in this model. Every detail that depends on the training observations must pass through the array. The fixed decoding algorithm is independent of the hidden signs and training sample.

Score expected accuracy over the signs, training design, a uniformly sampled **unseen** pair and any randomness. Training uses $O(n)$ distinct pairs chosen independently of the signs. Replacing an unseen test pair by a uniform pair changes accuracy by at most $O(1/n)$. We use this fact for the limiting statements. When we count the exact size of a complete table, we explicitly require every pair.

More generally, test the product of a uniform set of $k$ distinct signs, for fixed even $k$. Odd products are unpredictable because reversing every sign leaves all observations unchanged. For $k>2$ every test combination is new.

The instrument law is given to the designer. The learner must infer one particular system of instruments. This isolates storage, evidence and access. Learning the law itself would be a different experiment.

## 2. What can the observations tell us?

Draw an edge for each comparison. Multiplying signs along a path gives the relation between its ends. Different connected components have independent unknown overall signs. If their sizes are $s_1,\ldots,s_j$ and there are $m$ edges, the best possible accuracy with all the evidence on hand is exactly

$$
P_{\rm unseen}=\frac12+\frac12
\frac{\sum_a\binom{s_a}{2}-m}{\binom n2-m}.
$$

A new edge between components of sizes $a$ and $b$ determines $ab$ previously unknown pair answers, including the observed answer. An edge inside a component determines zero new answers. Both observations have the same format and cost.

* With $n-1$ comparisons, a spanning tree suffices for perfect accuracy. A chain works. A star works too.
* With $m\sim cn/2$ uniform distinct random comparisons, the largest component occupies a fraction $g$ given by the largest solution of $g=1-e^{-cg}$. All other components have size $o(n)$ with high probability. This is the [Erdős–Rényi giant component theorem](https://sites.math.duke.edu/~rtd/DoG/BookGamma.pdf).
* Thus random pair accuracy tends to $(1+g^2)/2$. At $m=n-1$ it tends to **81.7455%**. At or below $m/n=1/2$ it tends to chance. This is a limit for a random test pair, even though many individual pairs can be answered.

For a fixed even $k$, the corresponding ceiling is $(1+g^k)/2$. If any sampled vertex lies outside the largest component, a second sampled vertex must belong to that same smaller component to avoid an unknown sign. The probability of any such collision is at most $\binom{k}{2}\max_{a>1}s_a/(n-1)=o(1)$, with the largest component listed first.

## 3. What does each read buy?

Assume connected training. Store one sign per instrument relative to a reference. The reference sign is fixed to $+1$, so $n-1$ bits and at most two reads suffice for perfect answers. Fewer than $n-1$ bits cannot distinguish the $2^{n-1}$ possible complete answer tables. With only one read, each pair needs its own bit for perfect answers. Two different pair products are neither identical nor negatives of one another across all assignments.

### One read, with errors allowed

Write $\beta=2P-1$ for correlation at accuracy $P$. For $3/4\le P\le1$, the minimum storage divided by $N$ tends to **$3P-2$**.

Fix the random coins. Partition questions by which bit they read. Each answer that uses its bit is that bit or its negative. Constant answers have zero correlation. For a group of $h$ questions, its total expected correlation is at most

$$
\mathbb E|F|,\qquad F=\sum_{ij\text{ in group}} a_{ij}X_iX_j,\qquad a_{ij}\in\{-1,+1\}.
$$

Distinct pair products are orthogonal, so $\mathbb E F^2=h$. For $h\ge4$, $\mathbb E|F|\le\sqrt h\le(h+2)/3$. For $h=1,2,3$, the values are $1,1,3/2$, respectively. These follow from the possible absolute values of the sum and its second moment. Each satisfies the same bound. Summing gives $\beta N\le(N+2B)/3$, up to $o(N)$ when training pairs are excluded.

To attain it, partition vertices into pairs. Between two vertex pairs there are four cross edges. Their true signs multiply to $+1$. Negate one fixed edge, so the four signs now multiply to $-1$. Three agree and one differs. Store the majority bit and undo the fixed negation at query time. **One bit answers three of four correctly** for every assignment. These groups cover all but $O(n)$ edges. Use the group code on a fraction $4(1-P)$ of the edges and store the others directly. Rounding changes the rate by $o(1)$.

Below $P=3/4$ the bound $\mathbb E|F|\le\sqrt h$ summed over groups gives $B/N\ge\beta^2-o(1)$ by Cauchy–Schwarz. Here is one achievable point. Partition instruments into sets of four. On the 16 edges between two sets use the signs of the matrix $H_{ij}=(-1)^{i\cdot j}$ with two-bit indices. Store the sign of $F=X^THY$, breaking ties arbitrarily. For half the vectors $Y$, $HY$ has one entry of magnitude four and the rest zero. Otherwise each entry has magnitude two. Thus $\mathbb E|F|=(4+3)/2=7/2$. This gives $\beta=7/32$ at $B/N=1/16+o(1)$. The ratio to the quadratic bound is $64/49$ at this point. This single block does not give that ratio for every smaller $\beta$.

### Two reads, with errors allowed

View the $B$ memory bits as sign functions of the hidden assignment. A decision tree of depth two is a polynomial of degree at most two in these functions, even if the second address depends on the first result. Thus all predictions belong to one space of dimension at most $1+B+\binom B2$.

Project the $N$ orthonormal pair products onto this space. The sum of squared projection lengths is at most its dimension. Each prediction has norm one, so its correlation is at most the corresponding projection length. By Cauchy–Schwarz, after removing the constant direction orthogonal to every target,

$$
\beta^2 N\le B+\binom B2.
$$

This holds on uniform pairs. Excluding the training pairs changes the limiting rate by zero. At 90% it requires at least $(0.8-o(1))n$ bits. Conditioning on all independent random coins gives the same bound for randomized algorithms.

For an upper bound, assign a fraction $f$ of the instruments to disjoint triples. Store each triple's majority sign and store individual signs elsewhere. Use any consistent global orientation. Flipping all signs flips all stored signs and leaves every answer unchanged. A triple member has correlation $1/2$ with its majority. For instruments in separate groups the two errors are independent in the original independent sign coordinates. Pairs in the same group have probability $O(1/n)$. The limiting pair correlation is $(1-f/2)^2$, at a rate of $1-2f/3$ bits per instrument. Set $f=2(1-\sqrt{0.8})$ to get **0.859236…** bits per instrument.

The exact two-read constant remains undetermined here.

### More signs per question

A depth-$t$ decision tree is a polynomial of degree at most $t$, by expanding each root-to-leaf path. For products of $k$ distinct signs the same projection argument gives
$$
\beta^2\binom nk\le \sum_{j=1}^t\binom Bj
$$
for uniform queries. For fixed $1\le t<k$ this requires $B=\Omega_{k,t}(\beta^{2/t}n^{k/t})$. At $t=k$ and fixed $\beta>0$, put $q=\beta^{1/k}$. Then $B/n\ge q^2-o(1)$. For $0<q<1$ this is strictly above the unrestricted rate in Section 4 with $g=1$. Indeed,
$$
1-H_2((1-q)/2)=\frac{1}{\ln 2}\sum_{j\ge1}\frac{q^{2j}}{2j(2j-1)}.
$$
Integrating the power series for $\operatorname{arctanh} q$ gives this identity. The coefficients are positive and sum to one by continuity at $q=1$. The ratio of the lower bound to the unrestricted rate tends to $2\ln 2$ as $q$ decreases to zero.

### Explicit layouts at six and fourteen reads

For pairs, choose $a=3$ or $4$. Put a fraction $f$ of the signs into blocks of length $b=2^a-1$. Store the other signs directly. In each block number the positions from 1 through $b$ and treat signs as bits. XOR the indices of all ones. If the result is nonzero, flip the bit at that index. This gives a Hamming codeword. Store just the $b-a$ positions whose indices are not powers of two.

Each omitted bit is the XOR of the $2^{a-1}-1$ stored bits whose index includes its power of two. The XOR of all indices is zero, so reversing every sign reverses every reconstructed sign. This permits any consistent orientation. Under independent signs the original XOR is uniform because the indices include a basis. Each position is wrong with probability $2^{-a}$. On different blocks the errors are independent. Pairs in one block have probability $O(1/n)$.

The limiting correlation is $(1-2^{1-a}f)^2$. Set $f=2^{a-1}(1-\sqrt{0.8})$. The storage rate is $1-fa/b$. The worst read count per pair is $2(2^{a-1}-1)$ and the limiting mean is $2[1+(fa/b)(2^{a-1}-2)]$. The seven-position construction costs $0.819018\ldots$ bits per instrument and the fifteen-position construction costs $0.774778\ldots$. These are upper bounds with no lookup table.

## 4. Minimum storage when reads are unrestricted

Let $g$ be the limiting largest-component fraction in Section 2, or take $g=1$ for connected training. Let $H_2(u)=-u\log_2 u-(1-u)\log_2(1-u)$ with the continuous endpoint values. Fix even $k\ge2$. For $1/2<P\le(1+g^k)/2$ the minimum asymptotic number of bits per instrument for accuracy at least $P-o(1)$ is

$$
\boxed{R^*(P,g,k)=g\left[1-H_2\left(\frac{1-(2P-1)^{1/k}/g}{2}\right)\right].}
$$

Chance costs zero. Above the ceiling no storage suffices. The limit permits vanishing error in the target accuracy. It does not promise exact finite recovery at the endpoint.

At 90% accuracy after connected training, the cost rises as follows.

| Number of signs in a test | 2 | 4 | 8 | 16 |
|---|---:|---:|---:|---:|
| Minimum bits per instrument | 0.702 | 0.820 | 0.895 | 0.940 |

For pair queries and $1.5n$ random comparisons, $g\approx0.94048$ and 90% requires about **0.7844** bits per instrument. With $n$ random comparisons 90% is impossible. Extra observations can reduce the minimum storage needed for the same performance.

### Why an arbitrary decoder cannot do better

Condition on the graph. Only the largest component, of size $s$, matters to leading order. The expected correlation from other queries is $o(1)$ by the component-flip argument. On this component the signs are independent fair signs before observations. Give the encoder their actual orientation as an additional advantage.

For each possible memory state, the decoder defines a table of answers $a_I\in\{-1,+1\}$ on all $k$-subsets of the component. Allow the table to be inconsistent with every possible sign assignment. Define

$$
Z_a=\frac{k!}{s^k}\sum_{|I|=k}a_I\prod_{i\in I}X_i,\qquad U=\left|s^{-1}\sum_iX_i\right|.
$$

The normalization differs from uniform subset correlation by $O_k(1/s)$. For every positive even integer $L$,

$$
\mathbb E|Z_a|^L\le \mathbb E U^{kL}.
$$

Expand the power. A product survives expectation only if every index occurs an even number of times. Replacing all signs $a_I$ by $+1$ can only increase the sum. Allowing repeated indices inside each ordered tuple then adds nonnegative terms after expectation. This gives the right side.

Put $I(u)=\ln(2)[1-H_2((1-u)/2)]$. The binomial count gives $\Pr(U=u)\le2e^{-sI(u)}$. For fixed $0<q<1$ choose $L$ to be the least even integer at least $sqI'(q)/k$. Markov's inequality gives

$$
\Pr(Z_a\ge q^k)\le2\sum_{u>0}\exp\{kL\ln(u/q)-sI(u)\}
\le 2(s+1)q^{-2k}e^{-sI(q)}.
$$

For the second step use $q\ln(u/q)\le u-q$ and convexity of $I$. The factor $q^{-2k}$ covers rounding $L$ up. A union bound over $2^B$ tables now forces correlation below $q^k+o(1)$ on the component whenever $B/s$ stays strictly below $I(q)/\ln2$. This holds even if the encoder can choose the best table after seeing the signs. Multiply by $g^k$, take limits from below in $q$, and use continuity at the endpoints.

### A matching code with a small decoder

Let $q=(2P-1)^{1/k}/g$ and $d=(1-q)/2$. During training, orient the giant component using one arbitrary reference and find a sign string that disagrees on at most fraction $d$ of its positions. A uniform random string on all $n$ positions succeeds with probability $2^{-s[1-H_2(d)]+o(s)}$, by counting the Hamming ball on the $s$ relevant positions. The encoder knows those positions. The decoder need not know them.

A random collection of $2^{s[1-H_2(d)]+o(s)}$ strings with sufficient subexponential slack contains such a string with probability tending to one. Equivalently take any fixed positive rate slack and then let it tend to zero. Store the index. Multiplying its signs on a random $k$-subset of the component has correlation at least $q^k-o(1)$ because sampling with replacement changes the probability by $O(k^2/s)$. An average over codes gives a fixed code with the required expected performance.

A full random collection would hide an enormous fixed decoder. It can be avoided. Use blocks of length $b=\lfloor\sqrt{\log_2 n}\rfloor$ and reuse **one** random table of $2^{\lceil b(R^*+\epsilon)\rceil}$ strings of length $b$ on all blocks. For connected training every position matters. For random training the giant's vertex set is uniform conditional on its size, with ties resolved uniformly. A uniform block therefore contains $gb+o(b)$ relevant positions in probability by the hypergeometric variance bound. On a typical block the same Hamming ball argument makes failure probability vanish. The expected fraction of positions in failed or atypical blocks tends to zero. Independence of block successes is unnecessary. Fix a table attaining at most this mean fraction. The table costs $o(n)$ bits, and the indices cost $(R^*+\epsilon)n+o(n)$ bits. The decoder reads at most $k$ indices and $k$ table entries of one bit each. Each index costs $\lceil b(R^*+\epsilon)\rceil$ bit reads. With the displayed block size, reading $k$ full indices therefore costs $\Theta(k\sqrt{\log n})$ bit reads at fixed positive rate.

Let $\tilde q$ be the mean sign agreement on the giant, with agreement scored as $+1$ and disagreement as $-1$. The construction gives $\mathbb E\tilde q\ge q-o(1)$. Since $t\mapsto t^k$ is convex for even $k$, Jensen's inequality gives $\mathbb E[\tilde q^k]\ge(\mathbb E\tilde q)^k\ge q^k-o(1)$ for $q>0$. At $q=0$ nonnegativity suffices. Sampling without replacement changes this by $o(1)$. Taking $n$ large and then $\epsilon$ small proves the claimed rate.

For a fixed rate allowance $\epsilon>0$ one may instead choose a large constant block length. At an interior target, choose a slightly higher correlation first, spending less than half the allowance by continuity. Use the remaining slack for the code and rounding. Choose the block size large enough that the expected loss from failures and atypical blocks fits inside the correlation margin. This reaches the target at rate at most $R^*+\epsilon$ for all sufficiently large $n$, with $O_\epsilon(k)$ reads and a fixed table of $O_\epsilon(1)$ bytes for fixed task parameters. The table can be very large. The table can be charged to the deployment package. The theorem puts no bound on training cost.

## 5. What if the learner has to infer a rule?

Change one assumption. The measuring device has an unknown convention $S$, an independent fair sign fixed throughout one project. Its answer is $Y_{ij}=S X_i X_j$. The learner knows the two possible conventions. Across projects all signs and the convention are fresh. Use $n\ge4$.

**Two training designs give precisely the same distribution of answer strings. Their best prediction accuracies on unseen pairs tend to 50% and 100%.** The designs are fixed in advance and known. The comparison concerns the entropy of labels conditional on each design.

* **Star.** Compare instrument 1 with each of the other $n-1$ instruments. Given either value of $S$, the $n-1$ observations are independent fair signs. Thus $S$ is still a fair coin conditional on the data. Every unseen answer is $S Y_{1i}Y_{1j}$. Even unlimited storage and computation give exactly 50%.
* **Replace one observation.** Drop $(1,n)$ and observe $(2,3)$ instead. The first $n-2$ labels still leave $S$ uniform, so the last label is a fresh fair sign too. Yet now $S=Y_{12}Y_{13}Y_{23}$. All unseen pairs among the first $n-1$ instruments are determined. The $n-1$ pairs involving instrument $n$ still require a guess. Out of $(n-1)(n-2)/2$ unseen pairs, this gives accuracy $1-1/(n-2)$.

For $n=100$ both designs give **99 independent fair bits**. One yields 50% and the other 98.98%. The second learner can store the $n-2$ remaining star labels and the inferred convention in 99 bits. Each prediction uses at most three bit reads. No search is necessary.

There is a stronger interpretation. Under the star design the entire vector of future answers has only **one bit** of conditional entropy. That one missing bit reverses every answer. Under the second design the future vector also has one bit of conditional entropy, the remaining sign of instrument $n$. Its uncertainty affects only $n-1$ answers. Even total residual uncertainty fails to determine performance under average error per question. A compression criterion that charges for the errors on the actual queries does distinguish the designs.

In Section 2 a comparison inside a component carried no information. Here it can be the most valuable observation. A proposed rule and the alternatives still possible determine which correction to request next.

## 6. What this suggests for PGI

Use a fixed machine and a fixed set of tools. Count all extra persistent bytes, including changes to weights, prompts, retrieval data, code and routing tables. For a claim about the whole system include the original package too. For a claim about one contribution report the change separately. Set limits on working memory and elapsed time. Track bytes read when the hardware can measure them.

Ask how few bytes suffice to meet a specified first-attempt success target on fresh projects, both before and after a fixed number of corrections. Keep the project inputs and available evidence identical across models. Require the target in each designated family. Report the curve as each budget changes. A successful run gives an upper bound on the minimum. Establishing a lower bound requires a task model.

A first control uses randomly named functions that preserve or reverse a sign. Give paired observations in a tree, then in a random graph of the same size. Grade unseen compositions. Use fresh names and signs after freezing the learner. Compare a direct lookup table, a program that propagates signs and a small learned system. A score above the information ceiling should trigger a check for leaked information or a different task distribution.

Next hide the convention as in Section 5 and change it across projects. A further experiment changes the operation after training. For example, give the agent a new ledger format, examples of conversions and a fixed correction budget. Test whether it learns to use the column definitions when a fee moves from a separate entry into the reported balance. Do not carry the sign theorem's numerical predictions over to that experiment.

## Checks and related work

Run `python3 -B check.py` in this directory. It exhausts all hidden signs, both conventions and all unseen pairs for $n=4$ through $10$ in Section 5. It checks every input to both Hamming layouts, the Hadamard block, the small group codes and the moment inequality for all 1,024 pair tables and 32 four-sign tables on five vertices at powers 2, 4 and 6. It also averages exact test ceilings over 50 graphs of 4,000 vertices at each of six densities. At one edge per vertex the sample mean was 0.817643. These checks test the calculations. They do not certify the proof or measure PGI.

[Abbe et al.](https://arxiv.org/abs/1404.4749) analyze recovery from binary pair observations. [Chen, Grigorescu and de Wolf, Theorem 2 and Appendix A](https://homepages.cwi.nl/~rdewolf/publ/other/cgw13_sicompfinal.pdf) study the related sparse inner product problem with a bit access limit. [Doriguello and Montanaro](https://arxiv.org/abs/2011.06535) study recovery of Boolean functions from a short message. [Martinian, Wornell and Zamir](https://sia.mit.edu/wp-content/uploads/2015/04/2008-martinian-wornell-zamir-it.pdf) analyze compression when the encoder knows which positions matter. The question here combines partial observations, expected performance on fresh compositions and the number of bits read. A novelty review would need to compare the precise error models and constants.
