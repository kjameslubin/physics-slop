# How many new families can one inheritance teach?

*16 December 2026 · Transfer across families · [Guide](INDEX.md)*

Two teachers prepare a learner for the **same 240 unseen families**. Each teacher shows 16 other families in full. The learner then gets 11 examples from a fresh task in one of the 240. Its first answer before those examples would be a fair guess.

| What the learner gets | Teacher A | Teacher B |
|---|---:|---:|
| Information about the full set of future laws | 8,064 bits | 8,064 bits |
| Uncertainty remaining about that set | 8,064 bits | 8,064 bits |
| Inherited message allowed | 1,008 bytes | 1,008 bytes |
| Families the learner can reach at 90% accuracy | **224** | **0** |

The last row requires success in at least 99% of randomly drawn worlds. Teacher A reaches 224 in every world. With Teacher B the probability of reaching even one family is below $2^{-469}$, even with unlimited memory. **Any 16 distinct families in the entire experiment have mutually independent laws.** Looking at one pair at a time reveals none of the transfer.

There is also a bound on the cost of breadth. With Teacher A, reaching **any 16** of the 240 costs at least 7,555 inherited bits. Reaching **224** costs at most 8,064. The extra 208 families cost at most 509 more bits at the optimum.

## The idea in two unknowns

Suppose $U,V$ are independent, uniform strings. You will have to use $U$ or $V$ separately. Seeing $U$ tells you everything about the first one. Seeing their bitwise sum modulo two tells you exactly as much about the pair, but leaves each string individually uniform. The sum becomes useful if someone later reveals one of the strings.

Now replace each string with the coefficients of a polynomial. Each family gets a value at a different point. A small group of families looks independent. Enough observations together identify the polynomial and hence a large number of new laws. This separates two questions.

* How many bits did the evidence reveal about all future work together?
* How many separate new tasks can use those bits under the allowed learning protocol?

## What counts as breadth?

Freeze the family definitions, their weights and the evidence protocol before discovery. Count a duplicated family once. Group two names if a known, free change of labels identifies their task distributions and interfaces in every world. Equal marginal distributions after averaging over worlds do not suffice. A change that needs access to the hidden law is not free. In the construction below even two different family laws are independent uniform draws. Accidental equality of two 504-bit maps among all 272 names has probability at most $\binom{272}{2}2^{-504}$.

A world fixes all family laws. An encoder sees the selected training evidence and sends a fixed-length $G$-bit message before it knows which family will be requested. The learner gets the family identifier for free. It sees $m$ fresh labels from **one new task**, then predicts on a fresh question. Each task starts with the same message. No examples, answers or state from other test tasks are available.

For fixed world and message let $p_i(m)$ be accuracy averaged over new tasks in family $i$, examples, question and private inference coins. Define
$$
R_{p,m}=\#\{i:p_i(m)\ge p\},\qquad
G^*(h)=\min\{G:\Pr(R_{p,m}\ge h)\ge0.99\}.
$$
The outer probability includes the world and any randomness used to prepare the learner. Fix shared public coins before scoring a prepared learner. The learner may succeed on different subsets in different worlds. This criterion counts how many individual families pass. An average across all families can hide the way errors are distributed. Here $p=0.9$ and $m=11$ unless stated otherwise.

The reach definition follows the [PGI proposal](https://github.com/strato-net/pgi/blob/main/research/collective-rsi/README.md#move-the-curve-up-and-to-the-right). The 99% requirement is an additional choice for this theorem. The lower bounds permit arbitrary nonlinear messages and unlimited computation. The public structure, arithmetic, address selection and working memory are free. The theorem measures the learned information needed to use a supplied relationship between families.

## Build the same 240 targets for both teachers

One law has 504 bits, or 63 bytes. Use a field of 256 elements so that one byte is a field element. Draw two independent random polynomials $P,Q$ of degree at most 15 **in each byte position**. All coefficients are independent uniform bytes. Write $P(x),Q(x)$ for the resulting 63-byte vectors. Give each of the 256 field elements a distinct site number.

| Sites | Count | Family law |
|---|---:|---|
| 0 through 15, teacher A | 16 | $P(x)$ |
| 0 through 15, teacher B | 16 | $P(x)+Q(x)$ |
| 16 through 239, first group of tests | 224 | $P(x)$ |
| 240 through 255, second group of tests | 16 | $Q(x)$ |

The public identifier gives the site and row of this table. It contains no coefficient. Each teacher supplies all 16 laws in its row. Every test family is absent from both rows.

**Why the joint information is identical.** Values at any 16 distinct sites determine a polynomial of degree at most 15. Two polynomials that agree there have a difference with 16 roots, so that difference is zero. There are equally many coefficient vectors and value vectors. Uniform coefficients therefore give independent uniform values at any 16 or fewer sites. Apply this separately to each byte.

All test laws together determine both polynomials and have entropy $32\cdot504$ bits. Each training panel is a deterministic function of those tests with entropy $16\cdot504$ bits. Therefore each gives exactly $16\cdot504$ bits of mutual information about the same test vector. Any 16 families drawn from the combined 272 are independent. On their at most 16 sites the pairs $(P(x),Q(x))$ are independent uniform pairs. Even at a site shared by both teachers, $(P(x),P(x)+Q(x))$ is a uniform pair.

**Why the decisions differ.** Teacher A identifies $P$. That determines all 224 laws in the first test group. With just 15 of these training families, every single test law would still be uniform. Teacher B identifies $P+Q$. Conditional on that whole sum, $P$ is uniform and $Q$ is its translate. Each individual test law still has its original uniform distribution. Even the uncompressed transcript gives no advantage on an isolated fresh family.

The isolation condition matters. For example, give the second learner the 16 complete $Q$ test laws before the other tasks. It can then reconstruct $P$ as well. This is a different boundary on evidence.

## Two choices of task

### Learning an affine family in 11 examples

Use the [inheritance experiment](META.md#the-experiment). Each 504-bit law is an affine map $F(w)=Aw+c$ from 8 bits to 56 bits. A task draws a fresh uniform eight-bit vector $w$ and an independent fair bit $b$. Its answer on a uniform 64-bit question $q$ is
$$
q\cdot(w,F(w))+b\pmod 2.
$$
The random $b$ makes initial accuracy exactly 50% under either teacher. With the map, 11 random labels give **94.1488%** for every map. With a uniform unknown map, the best prior-averaged accuracy is at most $1/2+2^{-55}$ and it takes **67** labels to reach 90%. Subtracting the first label gives ten linear equations in 8 or 64 unknown bits respectively. The chance the test is in their span determines the score. See the [exact rank calculation](INHERITANCE.md#exact-accuracy).

A near-chance average by itself would not rule out a few high-scoring families. The counting argument below gives that stronger conclusion.

**Charging for the teachers' evidence.** One complete training map can be measured using the nine inputs $0,e_1,\ldots,e_8$ if these tasks can be chosen. For each, ask the zero question and the 64 unit questions to recover its whole rule, including the offset. This costs 9,360 binary labels per panel. With random tasks instead, 20 completed tasks per family cost 20,800 labels. A family is recovered when its 19 input differences span eight dimensions. All 16 succeed with probability
$$
\left[\prod_{j=0}^7(1-2^{j-19})\right]^{16}=0.9922475878\ldots .
$$
This suffices for the 99% criterion. On failure send any fixed message. Teacher B's impossibility already allows the complete maps.

### A second example with threshold decisions

Use the same 63 bytes as hidden readings of 63 named instruments. Each task draws a uniform integer cutoff $c$ from 0 through 255 and independently reverses the meaning of yes and no with probability one half. A test reports whether a reading is strictly below $c$, subject to that reversal. Allow nine chosen tests on known standards or instruments. Then ask about a uniform instrument that the learner has not tested in this task.

With the table, test the standard 255 to find the reversal. Eight comparisons by binary search recover $c$. Every fresh decision is correct. For a uniform unknown table, even granting the cutoff and reversal for free leaves each untested reading independent and uniform. This remains true after adaptive choices. The best average is exactly
$$
\frac{1}{256}\sum_{c=0}^{255}\max(c/256,1-c/256)=75\%.
$$
The same nine standards attain that average. Thus the effect of the two teachers persists with a many-to-one decision rule. The storage bounds below use the affine task.

## A general bound on reach

Suppose $N$ test laws are independent in every subset of size at most $r$. Suppose any fixed learner, before seeing the law and with its message fixed, has probability at most $\eta$ of scoring at least $p$ on a random law at any given site. For $1\le t\le\min(h,r)$,
$$
\boxed{\Pr(R_{p,m}\ge h)\le
2^G\frac{\binom Nt}{\binom ht}\eta^t.}
$$

**Proof.** For a fixed message each success indicator is a function of its own law. For a specified $t$-subset the chance all succeed is at most $\eta^t$. Sum over subsets. Reaching $h$ gives at least $\binom ht$ successful subsets. Divide by that count and take a union bound over all messages. This permits even an encoder that knows every test law. The bound uses no algebraic property of the task.

### The one-family probability

For the affine task put $\beta=2p-1=0.8$, $\lambda=(0,1/256,2/256,\ldots,128/256)$ with successive nonzero numerators doubling, and
$$
\rho=\prod_j(1-\lambda_j),\qquad
V=\prod_j\frac{\beta-\lambda_j}{1-\lambda_j},\qquad
B_m=\rho V^2\,2^{9(65-m)}.
$$
A fixed learner succeeds on at most fraction $\eta_m=\min(1,1/B_m)$ of uniform maps. At 11 labels $\log_2 B_{11}=477.1410979\ldots$.

Here is how to extract the probability bound from [the single-map proof](META.md#lower-bound-for-arbitrary-messages). For a fixed learner let $a(w,z)$ be the positive part of its mean signed correlation on the switch vector $(w,z)$. Orthogonality gives $\sum_{w,z}a(w,z)^2\le2^{m-1}$ because the first label is fair and the other labels allow at most $2^{m-1}$ transcripts. For a successful map the mean of $a(w,F(w))$ over $w$ is at least $\beta$.

Draw nine inputs forming a uniform ordered affine basis. At step $j$ the previous affine span excludes fraction $\lambda_j$ of the cube. Since scores are at most one, the conditional mean of the next score is at least $(\beta-\lambda_j)/(1-\lambda_j)$ on a successful map. Successive conditioning and squaring the mean show that the expected product of squared scores is at least $V^2$ on every successful map.

For a uniform map the nine outputs on a basis are independent. Dropping the basis restriction on the nonnegative product of the nine row sums $\sum_z a(w,z)^2$ costs at most $1/\rho$. Thus the unconditional expected product of squared scores is at most $2^{-9(65-m)}/\rho$. Divide by $V^2$. This step bounds the fraction of good maps for one fixed message. Independence lets us multiply these probabilities at distinct sites.

### Apply the bound

With Teacher B, condition on the entire panel and all preparation coins. Each test law is still uniform. The probability even one family succeeds is at most $240\eta_{11}<2^{-469}$. There is no factor $2^G$ here because the message is already fixed independently of each target law.

With Teacher A the same reasoning bounds the chance of reaching any of the 16 independent $Q$ sites by $16\eta_m$. For the $224$ sites governed by $P$, use the general bound with $t=\min(h,16)$. For $0.99>16\eta_m$ this gives
$$
2^{G^*(h)}\ge (0.99-16\eta_m)
\frac{\binom ht}{\binom{224}t}\eta_m^{-t}.
$$
Sending $h$ whole target maps computed by interpolation suffices for $h\le16$. Thereafter send the 16 training values and interpolate on demand.

| Families required at 11 labels | Necessary bits | Sufficient bits |
|---:|---:|---:|
| 1 | 470 | 504 |
| 4 | 1,882 | 2,016 |
| 8 | 3,771 | 4,032 |
| 16 | 7,555 | 8,064 |
| 64 | 7,604 | 8,064 |
| 224 | 7,635 | 8,064 |
| 225 | Impossible | Impossible |

**Independent control.** Replace all 240 test laws with mutually independent maps and give the encoder their exact values. At the same 8,064 bits, even this encoder has probability below $2^{-430}$ of reaching 18 families. Apply the general bound with $t=h=18$. To reach 224 with probability 99% requires at least **106,799 bits**. The two worlds agree in their joint law on every set of at most 16 test families. Higher-order dependence changes the cost of breadth by more than a factor of 13.

### How evidence substitutes for inheritance

Keep the target at 224 families. Order the bytes of each map as nine columns of seven bytes, packing eight output coordinates per byte. At $m=11,19,\ldots,67$ inherit the rows for $67-m$ output coordinates at all 16 training sites. This selects whole bytes, so interpolation recovers precisely those rows at every $P$ site. That leaves $m-3$ unknown coordinates including $w$. The $m-1$ difference equations suffice by the [single-family construction](META.md#construction).

| Fresh labels | Necessary bits | Sufficient bits |
|---:|---:|---:|
| 11 | 7,635 | 8,064 |
| 19 | 6,483 | 6,912 |
| 35 | 4,179 | 4,608 |
| 51 | 1,875 | 2,304 |
| 59 | 723 | 1,152 |
| 67 | 0 | 0 |

The necessary and sufficient lines are 429 bits apart before clipping at zero. Their slope is 144 inherited bits per fresh label. It comes from 16 independent polynomial values and nine coefficients per output coordinate. The bounds do not identify the cost of every individual label.

## Limits and checks

[Discovering the arithmetic](LANGUAGE.md) instead hides the operation and three independent symbol dictionaries. Both teachers in this note use a known relationship between named families. The learner must discover its coefficients. The model gives the learner the form of the relationship and the site assignments. [Shuffling the names](ROUTING.md) raises the requirement from 11 to 18 fresh labels even when the full catalog of 224 maps is available. At 11 labels, restoring the assignment costs exactly 1,431 bits under a simultaneous 90% target. Counting families without specifying that side information can give misleading results.

Run `python3 -B check_breadth.py`. It exhausts a smaller example with 2,401 worlds, checks the field and interpolation on all basis polynomials, verifies the rank of both panels against every test site, evaluates the probability bounds with rational arithmetic and exhausts all cutoff and reversal choices. The argument is a construction under explicit assumptions. Publication priority has not been assessed.
