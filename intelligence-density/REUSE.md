# How much is a reusable computation worth?

A follow-up to [How small can a system be and still generalize?](README.md)

Imagine reading a project once, taking notes, then answering a question you did not know in advance. You can check one original field when the question arrives. How small can the notes be?

Here are two workloads with **1,024 independent answers** each. Every answer depends on exactly **33** of the 1,024 input bits. Both workloads use every input. They differ in how often questions need the same intermediate result.

| Minimum project summary | Two shared checks | 32 different checks |
|---|---:|---:|
| 90% average accuracy | **2 bits** | **20 bits** |
| Perfect accuracy | **2 bits** | **32 bits** |

**Hide the wiring and the order reverses.** The two-check system needs exactly 170 fully labeled random projects to reach 90% accuracy. The cycle needs at most eight. See [the learning experiment and proof](DISCOVERY.md).

At two bits the first system is perfect. The second cannot exceed 61.15%. The gap survives arbitrary nonlinear compression and free computation.

The result measures how much a system must remember **about one project** under a retrieval limit. The program, routing rule and work to prepare the summary are free here. A physical comparison needs to charge for all three. The result makes no claim about neural parameter counts or publication priority.

## The two workloads

Draw 1,024 independent fair bits. Arrange them in 32 groups of 32. Number the groups 0 through 31. A group's check bit is 1 if it has an odd number of ones. Write this bit as $P_g$.

A question names field $i$ in group $g$. Its answer is

$$
Y_i=X_i \oplus P_{f(g)}.
$$

The symbol $\oplus$ means XOR. If the check bit is 1, reverse the field. Otherwise report it unchanged. The two routing rules are fixed and public.

* **Two shared checks.** Even groups use group 1. Odd groups use group 0.
* **32 different checks.** Each group uses the next group, wrapping from 31 to 0.

Neither rule ever checks a field's own group. Each answer uses its own bit and 32 others. Reversing all 32 bits in a group preserves its parity. Applying either whole transformation twice therefore restores the input. Each transformation permutes all possible input strings. **The complete answer vector is uniform in both workloads.**

The encoder sees the whole project and writes a fixed $B$-bit summary. The decoder sees a uniform question, the full summary and at most one original field of its choice. The field address may depend on the summary and the question. No information from an earlier question is available. Score average accuracy over projects and questions.

Storing each needed check bit obviously suffices for perfect accuracy. Can a clever encoder hide more useful information in fewer bits?

## A lower bound that allows any choice of field

Let $h$ equal 2 or 32. Select one random question for each distinct check, uniformly among the questions that use it. Every check serves the same number of questions in its workload. The expected fraction correct on this set equals the accuracy on a uniform question.

**Freeze a proposed summary before drawing the input.** For these $h$ questions the decoder then looks at no more than $h$ distinct raw bits. Even given those bits, the $h$ true answers are independent fair bits.

To see why, take any nonempty subset of the selected answers and XOR them. One answer involves 33 fields. For two or more answers, each selected check adds a different block of 32 fields. At most one single field cancels in each such block, because the selected questions come from different groups. At least 62 fields remain. In either case the XOR involves more than $h$ fields. Thus no nonempty combination is determined by the raw bits read. The remaining linear equations have full row rank over the binary field.

For this fixed summary the chance of making at most $j$ mistakes is exactly the fraction of binary strings in a Hamming ball of radius $j$. The actual encoder can choose any of $2^B$ summaries after seeing the data. A union bound gives, for the actual number of errors $D$,

$$
\Pr(D\le j)\le \min\left(1,2^{B-h}\sum_{i=0}^j\binom hi\right).
$$

This argument does not condition on the true summary. It tests every candidate and then allows the encoder to choose. Fixing independent random coins and averaging gives the same bound for randomized algorithms.

* At $j=0$, perfect performance requires $B\ge h$.
* For two checks and one summary bit, the probability of any error is at least one half. Average accuracy is at most 75%.
* For 32 checks and 19 summary bits, the first four ball sizes are 1, 33, 529 and 5,489. Summing the four lower bounds on $\Pr(D>j)$ gives $\mathbb E D\ge 4-6052/8192$. Accuracy is at most **89.8087%**. With only two bits, summing all 32 tails gives at most **61.1409%**.

The perfect result scales. With any even $g\ge4$, use $g$ groups of $g$ fields. The proof gives 2 versus $g$ bits for perfect answers on $g^2$ fields. More generally, any fixed routing with no self-checks needs exactly as many bits for perfect answers as it has distinct source groups.

## A 20-bit code that reaches 90.5159%

Treat the 32 check bits as coefficients of a binary polynomial $p$, lowest power first. Use the divisor

$$
G(z)=z^{12}+z^{10}+z^7+z+1.
$$

Find the fewest bits to flip so that the corrected polynomial is divisible by $G$. Store the high 20 bits of that polynomial. The decoder recovers the missing 12 low bits by computing the remainder of the high part, with 12 zeros appended, divided by $G$. It uses the recovered check bit and reads the requested raw field.

There are only 4,096 possible remainders, all equally likely because the low 12 bits are uniform. For each remainder, enumerate error masks in order of increasing weight until one has the same remainder. XOR with this mask cancels the remainder. The entire count is small enough to verify directly.

| Minimum flips | 0 | 1 | 2 | 3 | 4 |
|---|---:|---:|---:|---:|---:|
| Remainders | 1 | 32 | 496 | 2,861 | 706 |

Each check serves 1/32 of the questions. The expected accuracy is $1-12431/(4096\cdot32)=90.5158997\%$. Combined with the lower bound, **20 bits is the exact minimum for 90%**. This code need not be optimal at 20 bits.

Run `python3 -B check_reuse.py` in this directory. It checks both transformations on a basis, exhausts a smaller example, evaluates the bounds with rational arithmetic and enumerates the error masks. The code includes the encoder and decoder.

## What to investigate next

### 1. Can a learner discover which questions share a computation?

Shuffle the fields and conceal the groups, keeping field identities stable across projects. In each training project show the input and its answer vector. For each field, record whether the answer differs from the input. Questions with the same source have identical records. Different sources match by chance with probability $2^{-m}$ after $m$ independent projects. With 32 sources and 16 projects, the chance of any accidental match is at most $496/65536$, under 0.76%.

This recovers which questions share work. It does not yet identify the input fields needed to perform that work. Test these two skills separately. For the 32-source cycle, the recovered sets are the original groups. Compute their parities and match them to the records to recover the routing. In the two-source case the sets merge many groups. Finding the two hidden subsets is a separate learning problem. The [sample complexity calculation](DISCOVERY.md) shows how this affects prediction. Count all 1,024 labels per training project.

### 2. Give the learner control of the examples

Reveal the groups but hide the routing. Five designed projects suffice to identify all 32 routes. Give each source group its five-bit binary address as its sequence of check values. In each project, label one field per destination group. XOR that label with the observed field to read one address bit. This takes 160 binary labels. For arbitrary routes with no self-checks there are $31^{32}$ possible maps, so 159 binary labels are necessary in the worst case. Compare this with a learner that can only observe random projects.

### 3. Measure when a representation pays for itself

The two-check encoder can read 64 fields up front. The exact cycle encoder reads 1,024. Direct evaluation reads 33 fields per question. With one raw read per subsequent answer, the two preparations break even against uncached direct evaluation at 2 and 32 questions. Compare with a stronger baseline that computes a check only on first use. Vary the question distribution and the number of edits to the project. Charge for writes, routing and the fixed decoder.

### 4. Make the circuit cost visible

Hide one relevant input among 1,024. Ten binary labels on designed projects identify its address. One active data read then suffices. A fixed circuit that can reach only $w$ of the 1,024 equiprobable inputs has accuracy at most $1/2+w/2048$ even after perfect identification. It needs access to at least 820 inputs to reach 90%. Compare a fixed selector with a circuit that can change its wiring. Count the information stored in the wiring.

### 5. Measure the cost of a wrong shared belief

An error in either shared check corrupts 512 answers. In the cycle a wrong check corrupts 32. The average number of answers changed by flipping one uniform raw field is 33 in both systems. In the shared system a flip changes either 1 or 513 answers. In the cycle it always changes 33. Measure the tail of the error distribution and test whether the learner budgets extra verification for the two important checks.

### 6. Try the PGI version on a fresh ledger

Generate ledgers where a balance may already include a fee. Vary the unit, rounding convention, column order and labels independently. Allow one clarification before asking several new questions about net return, break-even price and reconciliation. Sometimes one convention applies to the whole file. Sometimes it changes by account. Include cases where the available evidence cannot decide. Freeze a parent and candidate, match the examples and time budgets, and record gains and regressions per question. Test whether the candidate asks a question that resolves several later decisions and recognizes when the answer stops applying.

## A small improvement to the original control

In [Section 5](README.md#5-what-if-the-learner-has-to-infer-a-rule), both training designs can use the very same test questions. At 100 instruments, hold out the 4,850 pairs seen by neither design. The star still scores 50%. The triangle design must guess on 98 pairs involving instrument 100 and determines all others. It scores $1-49/4850$, or **98.99%**. Both designs leave exactly one bit of uncertainty about that same test vector. Freezing the test distribution removes a possible objection.
