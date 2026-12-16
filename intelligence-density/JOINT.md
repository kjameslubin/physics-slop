# A smaller summary can require more training, even in the same experiment

*15 December 2026 · A joint test of [reuse](REUSE.md) and [discovery](DISCOVERY.md)*

Give both systems full training labels. On a fresh project each must prepare a summary before it knows the question. Each then gets its summary and **one original input bit**. Require 90% average accuracy.

| Minimum cost | Two shared checks | 32 checks in a cycle |
|---|---:|---:|
| Summary bits per fresh project | **2** | **20** |
| Random training projects at that minimum | **170** | **10 or 11** |
| Bits to identify the exact law if already known | 1,356 | 4,999 |

The last row counts the possible laws under each prior. It does not measure training workspace or the size of a particular learned program. Each training project supplies 1,024 input bits and all 1,024 output labels.

**The separation survives joint accounting.** The earlier eight-project guarantee allowed unrestricted access on the test project. At 20 summary bits, eight projects cannot exceed 87.90%. Eleven suffice. At ten the present bounds straddle 90%.

**The cause matters.** The two-check workload hides a 32-element subset inside 512 fields. Even choosing the training inputs requires at least 169 projects. Reveal the original groups while keeping the routing unknown, and nine random projects already suffice for the two-check workload. Its minimum project summary is still two bits. The result separates representation size from the cost of learning it. It does not imply a universal penalty for reuse.

## Protocol

Write $g=32$ and $N=g^2$. A uniform random permutation hides $g$ groups of $g$ fields, and stays fixed across projects. Each project draws independent fair bits $X_i$. The answer to question $i$ is its bit XOR a source group's parity. The workload is public.

* For two checks, even groups use group 1 and odd groups use group 0.
* For the cycle, group $j$ uses group $j+1$ modulo $g$.

The learner sees $m$ complete random training projects. It can retain an unrestricted description of what it learned. A preprocessor reads the entire fresh project and writes $B$ bits. Then a decoder gets a uniform field index, the learned description, the $B$ bits and at most one chosen field of the fresh input. The read address may depend on the question, description and summary. No additional project state passes between stages. Score the mean over the hidden permutation, training data, fresh input, question and independent randomness. Training effort and preprocessing time are unrestricted.

The [one-read lower bound](REUSE.md#a-lower-bound-that-allows-any-choice-of-field) holds even if the learner knows the full law. Thus one bit fails for two checks, and 19 fail for the cycle. More training cannot remove these limits.

## Why the 170-project learner fits

Use the learner in [the discovery proof](DISCOVERY.md#why-170-projects-suffice). For each of the two sets of fields it chooses **one predicted parity** on the fresh project. It can evaluate a majority of three candidate parities during preprocessing. Store the two predictions before the question arrives. For ambiguous ties, a single random choice per set preserves mean accuracy. When the two sets were not identified, one common guess suffices. Read the requested bit and XOR the corresponding prediction. The original 90.1532% guarantee is unchanged. The 169-project upper bound of 87.5462% allowed unlimited test access, so it also applies here.

Enumeration of up to $\binom{512}{32}$ candidates per check is a mathematical construction. No such enumeration was run.

[Training effort](EFFORT.md) gives alternatives. A polynomial-time search suffices with 384 random projects. With chosen inputs, 248 projects suffice using subset tests and binary search. For growing groups the chosen-input method matches the leading information bound. The cost of attaining 170 with random inputs remains open here.

## Eleven projects and 20 bits suffice for the cycle

### Keep at least one correct route per usable signature

For each field, record the $m$ observed flips, its outputs XOR its inputs. These are its signature. There are 32 true destination groups. Their signatures are independent uniform $m$-bit strings because the successor groups are disjoint. Let $K$ be 32 minus the number of distinct signatures.

A signature bucket of 32 fields is an entire true group. Larger buckets mix groups. A bucket containing $j\ge2$ groups accounts for $j-1$ of the deficit $K$ and hides at most $2(j-1)$ groups. Thus at least $32-2K$ true groups are recovered.

For each recovered group, compute the string of its input parities across training projects. Match it to the destination bucket with that signature. Keep one source per distinct match. This loses at most $K$ further sources, since the multiset of all source parity strings equals the multiset of all destination signatures. Keep exactly

$$
L=\max(0,32-3K)
$$

matches, discarding any surplus by a fixed rule. For each selected bucket route **all** its fields to the chosen source. Within it, exactly one true destination group uses that source. Thus $L$ true groups have correct routes. On the remaining groups the actual source parity is independent of all selected parities on a fresh input. Each source serves only one destination. The predictor XORs the requested bit into both sides of the comparison, so these other groups score exactly 50%.

### Compress only the selected checks

For $L\le20$ store all selected parities. Otherwise use a binary linear code of dimension 20 and length $L$. The columns of its parity-check matrix are in [check_joint.py](check_joint.py). Compute the syndrome of the $L$ bits and flip a minimum-weight pattern with that syndrome. Store the 20 free coordinates of the resulting codeword. The decoder reconstructs the other coordinates by linear equations. No source address depends on the fresh project.

All syndromes are equally likely, conditional on the training transcript and wiring. The selected sources use disjoint groups of fresh inputs. The following rows count every syndrome by the minimum number of flips.

| $L$ | 0 | 1 | 2 | 3 | 4 | Mean errors $d_L$ |
|---:|---:|---:|---:|---:|---:|---:|
| 32 | 1 | 32 | 496 | 3,032 | 535 | 3065/1024 |
| 29 | 1 | 29 | 357 | 125 | 0 | 559/256 |
| 26 | 1 | 26 | 37 | 0 | 0 | 25/16 |
| 23 | 1 | 7 | 0 | 0 | 0 | 7/8 |

A local search found these matrices. To repeat the search, compile `search/search.cpp` with a C++17 compiler. Run the executable with arguments `32 12 500000`, `29 10 110000` or `26 6 50000`. Each improved candidate prints its score, estimated loss and columns. The 23-bit construction uses all seven nonzero three-bit columns followed by zeros. Optimality is unnecessary. The check enumerates every syndrome and verifies the encoder and decoder directly.

For $a=2^m$, start with zero occupied buckets. After $d$ buckets are occupied the next group adds a new one with probability $(a-d)/a$. Apply this recursion 32 times. The exact score of this deliberately restricted learner is

$$
1-\frac{1}{32}\mathbb E\left[d_L+\frac{32-L}{2}\right].
$$

At $m=11$ this is **90.1120526450%**. With no signature collisions the new 32-bit code scores 90.64636% by itself.

## Why nine projects cannot suffice at 20 bits

Call a **source** group unresolved when its own fields are in a merged signature bucket. This concerns its signature as a destination, even though we are testing a question that uses it as a source. Split the test questions according to whether their sources are resolved.

### Unresolved sources are close to unpredictable

Index a uniform question by its true source group $j$, followed by a uniform field of group $j-1$. If $j$ is unresolved, choose one other group $k$ with the same signature, breaking ties by true group index. Fix $j$ and a possible partner $k$.

Before conditioning on a collision, reveal the other groups, the union of $j,k$, the question field, and all training inputs. The split of the union is uniform over at least $M_0=\binom{63}{32}$ choices for group $j$. When the question belongs to $k$, exclude that field from $j$. Otherwise there are $\binom{64}{32}$ choices.

On the event that $k$ is the chosen partner, the **entire** training output can take at most $2^m$ distinct values as the split varies. Fixing the parity string of $j$ fixes that of $k$ via the union. This fixes the flip string of every group. Inside the union both groups have the same flip string, so the remaining allocation of fields is invisible.

Each possible source subset gives a distinct parity on the fresh input. These parities are orthogonal in sign notation. Give the learner the entire fresh input and cancel the requested bit. For a transcript cell of $t$ possible splits, the sum of correlations of any one prediction with their parities is at most $\sqrt t$, by Cauchy–Schwarz and orthogonality. Sum over at most $2^m$ cells **only on the event** and divide by the original number of equally likely splits. The contribution to correlation, including the event probability, is at most $\sqrt{2^m/M_0}$. This avoids assuming that the posterior after a collision is still large.

Sum over the 31 possible partners. The contribution above guessing from all unresolved sources, as a fraction of all questions, is at most

$$
\epsilon_m=\frac{31}{2}\sqrt{2^m/M_0}.
$$

### Resolved sources still need space

Condition on training and the actual law. Suppose $s$ source groups are resolved. For each choose one random question that uses it. For any proposed fixed summary, the decoder sees at most $s$ fresh fields across these questions. The $s$ answers are uniform independent bits even given those fields. Indeed, any nonempty XOR of selected answers uses at least 33 fields for a single answer or at least 62 for two or more. This is the rank argument from [the reuse proof](REUSE.md).

A union bound over the $2^{20}$ possible summaries followed by summing error tails gives the following lower bound on expected errors among these $s$ questions, with $E(0)=0$.

$$
E(s)=\sum_{j=0}^{s-1}\left(1-2^{20-s}\sum_{i=0}^j\binom si\right)_+.
$$

Combine the bounds on the two disjoint sets of questions. For the number $S$ of singleton signatures,

$$
P\le1-\frac{\mathbb E[(32-S)/2+E(S)]}{32}+\epsilon_m.
$$

For a state of $d$ occupied buckets and $s$ singletons, the next draw hits an empty bucket, a singleton or a larger bucket with counts $a-d,s,d-s$. This gives the distribution exactly.

| Random training projects | Constructed learner | Upper bound for every learner at 20 bits |
|---:|---:|---:|
| 8 | 86.10929% | 87.88973% |
| 9 | 88.42591% | 89.35759% |
| 10 | 89.55972% | 90.15393% |
| 11 | 90.11205% | 90.58575% |

The table rounds construction scores down and ceilings up. These bounds leave the ten-project case open. The earlier eight-project result and the 20-bit result cannot be attained together.

### Can better matching and compression alone settle ten projects?

**No, for the following class of learners.** Before seeing the fresh input, keep at most one recovered source per matching destination bucket. The summary may be any 20-bit function of these selected fresh parities. Predict by XORing the requested field with a function of the summary and question. Allow every usable match, any choice among ties and a different code at each length. Even this enlarged class scores **below 89.948%** at ten projects.

Let $d$ be the number of occupied buckets and $s$ the number of singletons. Mark each of the 32 true groups on the cycle according to whether its signature is a singleton. Let $r$ count transitions from a nonsingleton to a singleton. There are $s-r$ singleton destinations whose successors are recovered. The other $r$ recovered sources feed nonsingleton destinations. These can occur in at most $d-s$ distinct buckets. Thus the number of selected parities satisfies

$$
L\le U=s-r+\min(r,d-s).
$$

Given $d,s$, the singleton positions are a uniform $s$-subset because the signatures are independent and uniform. For $0<s<32$,

$$
\Pr(r\mid d,s)=
\frac{32\binom{s-1}{r-1}\binom{31-s}{r-1}}{r\binom{32}{s}},
\qquad 1\le r\le\min(s,32-s).
$$

Choose a starting transition and split both kinds of positions into $r$ positive run lengths. Each pattern has $r$ possible starts. At $s=0,32$ put $r=0$.

Each unselected true parity is independent of all selected ones, even given the wiring and transcript. The read of the requested field cancels in the comparison. The selected parities incur at least $E(L)$ expected errors by the same counting bound as above, even with all true routes supplied to the decoder. Hence total expected errors in units of whole groups are at least $f(L)=(32-L)/2+E(L)$. The 33 rational values of $f$ are nonincreasing, as checked directly. Using $U$ in place of $L$ and averaging with the bucket recursion gives

$$
P\le 1-\mathbb E[f(U)]/32=0.899471730736\ldots
$$

This rules out the proposed repair by tracking exact match counts and optimizing code lengths alone. A summary that uses several candidate parities per bucket, or a decoder that chooses a different raw field, need not obey this bound. The unrestricted ceiling remains 90.15393%.

## Does the tradeoff grow?

Let $g$ grow through even integers, still with $g$ groups of $g$ fields. Keep the 90% criterion, the one-read limit and the same prior over permutations. Let $R=1-H_2(0.1)=0.5310044\ldots$, where $H_2$ is binary entropy. All logarithms below are base two.

| Jointly achievable costs with matching leading lower bounds | Two checks | Cycle |
|---|---:|---:|
| Fresh project bits | 2 exactly | $(R+o(1))g$ |
| Random training projects | $\log\binom{g^2/2}{g}+O(1)$ | $(1+o(1))\log g$ |
| Order of training count | $g\log g$ | $\log g$ |

The two-check system thus takes about $g$ times as many projects, even though its summary stays constant. The cycle statement concerns the leading storage coefficient. It does not require the exact minimum integer size at each $g$.

### Two checks, even with chosen training inputs

Give the two destination sets to the learner and reveal the other check completely. For the desired check there are $M=\binom{g^2/2}{g}$ equally likely source subsets. All its labels together reveal only one bit per project, even for adaptively chosen project inputs. A deterministic training decision tree of depth $m$ therefore has at most $2^m$ leaves. Randomness can be fixed before applying the bound.

The same orthogonality argument used for unresolved sources gives

$$
2P-1\le\sqrt{2^m/M}.
$$

For each destination set we can make this argument with the other check given for free, so it applies to the overall score. Thus $m\ge\log M+2\log(0.8)$. At $g=32$ this requires at least 169 chosen projects. It is a lower bound with no test memory restriction.

For the upper bound use random projects. The two flip records coincide with probability $2^{-m}$. Once the sets are found, every false subset matches the true string with probability $2^{-m}$ before conditioning on successful separation. Union bound the two failure events without conditioning. For a given check the total probability of failure is at most $M2^{-m}$. Taking $m=\lceil\log M\rceil+4$ suffices, using the same two summary bits. The usual binomial bounds $(n/k)^k\le\binom nk\le(en/k)^k$ give $\log M=g\log g+O(g)$.

### Cycle, training lower bound

Reveal the unordered groups but hide the cycle. The successor permutation is now a uniform single cycle. Each group's parity record is a uniform $m$-bit string. The training flips reveal the record of each successor. For a uniform question let $A$ be the bucket of groups with the required successor record and $k=|A|$.

Remove exactly the $k$ arrows pointing into $A$ and show the learner all remaining arrows. What remains is $k$ directed paths, including possible singletons, starting in $A$. Each path end needs a successor in $A$. All ways to reconnect the paths into a single cycle are equally likely because the removed arrows have identical observed records. If $k\ge2$, the queried path end has $k-1$ equally likely successors. On a fresh input these candidate group parities are orthogonal. Its maximum expected correlation is at most $1/\sqrt{k-1}$. Including $k=1$, the bound $\sqrt{2/k}$ always holds.

The true source is selected independently of the training inputs, so $k$ has distribution $1+\mathrm{Binomial}(g-1,2^{-m})$. Summing the binomial probabilities gives $\mathbb E[1/k]=(1-(1-2^{-m})^g)2^m/g$. Consequently

$$
2P-1\le \sqrt{2\,\mathbb E[1/k]}\le\sqrt{2^{m+1}/g}.
$$

This forces $m\ge\log g-O(1)$, even with unlimited test resources.

### Cycle, summary lower bound

Repeat the fixed-summary rank argument with one question per group. A single answer uses $g+1$ fields. An XOR of two or more answers uses at least $2(g-1)>g$ fields. For any $0<\eta<0.4$, the chance that some $B$-bit summary attains error fraction at most $0.1+\eta$ on this sample is bounded by

$$
2^{B-g[1-H_2(0.1+\eta)]}.
$$

If $B/g$ stays strictly below $R$ along a subsequence, choose a small fixed $\eta$ making the exponent negative by a linear amount. This would force expected error above 0.1, a contradiction. The result conditions on the true law, so additional training cannot help.

### Cycle, attaining both limits together

Take $m=\lceil\log g+\log\log g\rceil$. The expected number of lost signatures is at most the expected number of colliding pairs, $\mathbb E K\le\binom g2 2^{-m}$. Keep $L=\max(0,g-3K)$ correctly routed groups as in the finite construction. The expected error from the rest is at most $3\mathbb E K/(2g)\le 3/(4\log g)$ as a fraction of all questions.

Pad the selected parity vector with zeros to length $g$. For sufficiently large $g$ let $j=\lfloor g(0.1-2/\log g)\rfloor$. A random uniform codeword lies within distance $j$ of any fixed input with probability at least $2^{-g[1-H_2(j/g)]}/(g+1)$, by the binomial count at $j$. Use

$$
B=\lceil g[1-H_2(j/g)]+3\log(g+1)\rceil
$$

bits to index independent random codewords. The chance of no match is at most $\exp(-(g+1)^2)$. Even a union bound over every possible input leaves probability below one. Thus there exists a **fixed** covering code that works on all padded inputs. The resulting error fraction is at most $j/g+3/(4\log g)<0.1$. The bit cost is $(R+o(1))g$. One can specify the lexicographically first covering code and search for it with unlimited computation. Its efficient implementation is a separate problem.

## Which part of this is intrinsic?

**A control that changes only the prior information.** Reveal the unordered original groups at the outset in both workloads. In the two-check workload, match each observed flip record to the input parity records of the known groups. Each of the two true source records has probability at most $(g-1)2^{-m}$ of colliding with another record. When neither collides the entire routing is known. Guess on ambiguous records. The mean error is at most $(g-1)2^{-m}$. At 32 groups even nine projects give error below 0.061. Conversely, revealing the even and odd destination sets still leaves $g/2$ possible opposite source groups for each check. The decision-tree bound requires $\log g-O(1)$ projects. The cycle bounds already allow this side information. Both now require order $\log g$ training projects. The project summary lower bounds still apply.

**The exact law can also be smaller.** Count distinct input-to-output maps. In the first workload the unordered split into two equal destination sets is visible in the map, as are the two opposite source subsets. In the cycle the field classes and their directed cycle are visible, up to rotation. Under the permutation prior the respective counts are

$$
\tfrac12\binom{g^2}{g^2/2}\binom{g^2/2}{g}^{\!2}
\qquad\text{and}\qquad
\frac{(g^2)!}{(g!)^g g}.
$$

At $g=32$ their logarithms are 1,355.493 and 4,998.782 bits. These are counts for exact law identification. The 170-project learner can retain several hypotheses. It has no guarantee of identifying the exact law.

**Interpretation.** A correction can be useful on hundreds of later questions and still provide only one independent constraint during training. For PGI it would be useful to measure both numbers. The separation here is a sample-complexity result under an observation protocol. It does not establish that a larger neural network is required to learn the smaller representation, or that a smaller summary costs less total computation.

## Reproduce

Run `python3 -B check_joint.py` from this directory. It uses the existing exact two-check and fixed-summary bounds, enumerates the syndromes, computes both occupancy distributions with integers, rounds the square-root correction upward, checks a small ambiguous-split example exhaustively and runs a seeded implementation of the cycle learner with one field read per query. In 1,000 independent eleven-project trials its sample mean was 90.078125%. The exact expectation certifies the target. This is a derivation for the stated model with no claim of publication priority.
