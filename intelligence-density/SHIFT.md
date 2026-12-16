# How much must a learner remember to recognize a bad prior?

*16 December 2026 · A change to [Meta](META.md) · [Guide](INDEX.md)*

A learner inherits a rule that usually works. When the next task comes from outside the rule, how soon can it tell? How soon can it get the answers right?

| Goal with the complete rule | Minimum random labels |
|---|---:|
| Answer familiar tasks at 90% | **11** |
| Flag 99% of outside tasks with zero false alarms | **16** |
| Answer outside tasks at 90%, even if told they are outside | **67** |

The learner can recognize the mismatch **51 observations before** it can solve the unfamiliar task at the target accuracy. The memory costs cross, too.

* At 11 labels, 501 inherited bits suffice for 90% familiar accuracy. At 16 labels, detection requires **all 504 bits**, even if the learner may raise false alarms on 1% of familiar tasks.
* At 67 labels, **zero inherited bits** suffice for 90% accuracy on each population. To meet the detection target with zero false alarms the exact minimum is still **63 inherited bits**.

The learner can solve a task and have no idea whether its inherited theory would have explained it.

## Protocol

Use the affine map $F$ in [Meta](META.md#the-experiment), drawn uniformly once. Write $n=64$, $d=8$, $N=2^n$, $a=2^{d-n}=2^{-56}$. Its graph $S_F=\{(w,F(w))\}$ contains 256 switch vectors. The encoder sees $F$ and sends $G$ bits before the task is drawn.

* With probability $1-\pi$, draw $X$ uniformly from the graph.
* With probability $\pi$, draw $X$ uniformly from its complement in the 64-bit cube.

Both tasks draw the same independent fair reversal bit $b$. A uniform random question $q$ has answer $q\cdot X+b$ over the binary field. Supply $m$ independent random labeled questions. Ask the learner to classify the task and to predict a fresh answer. There is no feedback across tasks. The decoder, computation and the public model are free. No learned information bypasses the message.

A **false alarm** flags a familiar task. A **miss** accepts an outside task as familiar. We use a 1% miss limit and zero false alarms as a concrete detection target. These are conditional rates averaged over maps and tasks of the stated type. They do not depend on how frequent outside tasks are. Below we also give the Bayes rule for any specified $\pi$. The task change is uniform over the complement. Adversarial changes and observation noise are different experiments.

## 1. Exact detection with the map

For $m\ge1$ subtract the first label from the others and from the prediction target. This removes $b$. The first label is fair. Conditional on the first question the $t=m-1$ difference masks form an independent uniform binary matrix $H$, and the test difference is independent and uniform. Translate the known graph to a linear subspace $S$ and adjust all labels accordingly.

Let $r$ be the rank on $S$ and $s$ the full rank. The familiar observations occupy $2^r$ of $2^s$ possible transcripts, all equally likely within the familiar image. Under a uniform switch vector the chance of hitting that image is $2^{r-s}$. Removing the graph gives the outside miss probability
$$
f_{r,s}=\frac{2^{r-s}-a}{1-a}.
$$
Flag exactly the transcripts outside the familiar image. This is optimal with zero false alarms because every other transcript occurs on a familiar task. The exact missed fraction is $\mathbb E f_{r,s}$. To compute it, start at rank zero and add $d$ uniform columns of length $t$ to get $r$, then $n-d$ more to get $s$. At current rank $j$ a column fails to increase rank with probability $2^{j-t}$.

For a compatible transcript the posterior probability of an outside task is
$$
\frac{\pi f_{r,s}}{1-\pi+\pi f_{r,s}}.
$$
An incompatible transcript certifies an outside task under the model. With equal costs for both kinds of mistake the Bayes classification error is $\mathbb E\min(1-\pi,\pi f_{r,s})$. With a fixed false-alarm allowance, reject incompatible transcripts first, then compatible cases in decreasing order of $f_{r,s}$, randomizing at a tie. This follows by exchanging any two equal amounts of familiar probability in the opposite order. With no labels the two types are indistinguishable.

| Labels | Familiar accuracy | Outside accuracy | Outside recall, 504 bits | Outside recall, 501-bit code |
|---:|---:|---:|---:|---:|
| 11 | 94.1488% | ≈50% | 77.9256% | 62.8589% |
| 13 | 98.4675% | ≈50% | 93.9416% | 88.9464% |
| 15 | 99.6124% | ≈50% | 98.4496% | 97.1128% |
| 16 | 99.8058% | ≈50% | **99.2218%** | 98.5458% |
| 17 | 99.9028% | ≈50% | 99.6101% | **99.2702%** |
| 19 | 99.9757% | ≈50% | 99.9024% | 99.8171% |
| 66 | ≈100% | 88.9678% | ≈100% | ≈100% |
| 67 | ≈100% | 94.1286% | ≈100% | ≈100% |

The accuracy columns use the full-map predictor below for $0<\pi<1-a$. Both recall columns require zero false alarms. The last column measures one specific code. It is not an optimum over all 501-bit messages.

## 2. Exact prediction for every mixture

Let $P_0=P_{64}(m)$ denote optimal accuracy under a uniform switch vector. For any **fixed encoding scheme**, let $P_F$ be optimal accuracy on familiar tasks, using that scheme. The full map gives $P_F=P_8(m)$ from [Inheritance](INHERITANCE.md#exact-accuracy). For the 501-bit code use [Meta's construction](META.md#construction). Then
$$
\boxed{P^*(\pi)=P_0+\left|1-\frac{\pi}{1-a}\right|(P_F-P_0).}
$$

**Proof.** Conditional on any message, let $\mu$ be the distribution of a familiar switch vector. Let $U$ be uniform over the full cube. The outside distribution is $(U-a\mu)/(1-a)$. This holds because every possible map excludes the same fraction $a$. The mixture therefore equals $U+c(\mu-U)$ with $c=1-\pi/(1-a)$.

Fix the observation masks and the test. If the test mask lies in the span of the observations, the answer is known for every possible vector. Otherwise the two answers have equal mass under $U$ inside each transcript. Thus on these tests the signed difference of the two answer masses in every transcript is exactly $c$ times its familiar value. Bayes correlation is the sum of absolute differences of these masses. Averaging gives the formula. It also holds at $m=0$, when all accuracies are one half.

Always respect an answer fixed by the data, even on a transcript impossible under the inherited rule. On other tests use the familiar Bayes vote, guessing on ties. For $0<\pi<1-a$ this is optimal for the mixture and gives conditional accuracies
$$
P_{\rm familiar}=P_F,\qquad
P_{\rm outside}=P_0-\frac{a}{1-a}(P_F-P_0).
$$
For $\pi>1-a$ reverse the familiar vote on undetermined tests. The two scores then become $2P_0-P_F$ and $P_0+a(P_F-P_0)/(1-a)$. At $\pi=1-a$ the mixture is uniform and these votes tie. At either pure endpoint the unused type can be scored by the stated extension of the rule.

**A limit on negative transfer.** The optimal answer rule for a predominantly familiar population loses at most $a/(1-a)$ in outside accuracy compared with an oracle that announces the type. This is tiny. At 66 labels even that oracle is below 90%. At 67 labels a consistent solution of the observed equations reaches 94.1286% on average with no map. Drawing uniformly among consistent solutions gives this same accuracy for each fixed true vector, since an undetermined test is balanced on the solution set.

Thus under a uniform outside law the interesting failure is poor recognition of the mismatch. There is almost no penalty in mean prediction accuracy from using the familiar vote on unresolved tests. A structured alternative behaves differently.

### Control with a single conflicting convention

Replace the uniform outside population by one known alternative $F'(w)=F(w)+e$, where $e$ flips one fixed output bit. Both types are now equally easy for a learner told which applies. Take $0<\pi<1/2$. The two images of the observation equations are parallel affine spaces. They are disjoint or coincide. In the first case the learner knows the type. In the second the likelihoods are equal, so the Bayes predictor follows the familiar vote when the two votes disagree. A test is determined within both types or within neither, because they have the same direction space.

Consequently the familiar score is $P_8(m)$. The same predictor is still optimal if we reset the mixture weights to one half, when conflicting votes tie. Under equal weights the union is uniform on one nine-dimensional affine space. Its score must therefore be $P_9(m)$. This pins down the outside score exactly as $2P_9(m)-P_8(m)$.

At 11 labels the familiar score is **94.1488%** and the conflicting score is **83.8200%**. Being told the correct type would restore **10.3288 percentage points**. At 12 labels the conflicting score rises to 91.2951%. This is a penalty for favoring the more frequent convention under a known unequal mixture, even with a correct statistical model. The 67-label result above concerns the much larger uniform outside population.

## 3. Three missing bits and an arbitrary-code lower bound

The 501-bit code omits three input coefficients in one output row. After removing known terms, the possible graphs together form
$$
S\ \cup\ \{e+x:x\in S\setminus W\},
$$
where $S$ is the eight-dimensional input space, $e$ is the one uncertain output coordinate and $W$ is the five-dimensional subspace where all three relevant input bits vanish. More generally omit $k$ such coefficients and $\dim W=d-k$.

For zero false alarms accept the image of this union. Let $v,r,j$ be the successive ranks on $W,S,S+\langle e\rangle$. Its image size is
$$
L_H=2^r+\mathbf1\{j>r\}\left(2^r-\mathbf1\{r-v=k\}2^v\right).
$$
If $He$ is already in $HS$ there is no new image. Otherwise the translated copy loses the image of $W$ precisely when the kernel on $S$ lies inside $W$. If a kernel vector lies outside $W$, adding it gives every point of $W$ an alternative representative. The exact miss probability is $(\mathbb E[L_H\,2^{-s}]-a)/(1-a)$. The table uses the same rank recurrence as Section 1.

Could a cleverer encoder save even **one** bit at 16 labels? The next bound allows both nonlinear encoding and nonzero false alarms.

For a given message let $\mu$ again denote the familiar distribution before fresh observations. With two independent maps from the message cell, two independent familiar draws match only when the two inputs match and the maps agree there. Two distinct affine maps agree on at most half the inputs. For a cell with $L$ equally likely maps the probability of a match is at most $(1+1/L)/512$. Averaging over messages gives
$$
\mathbb E\sum_x\mu(x)^2\le (1+2^{G-504})/512.
$$
Indeed the mean of $1/L$ is the number of occupied messages divided by $2^{504}$. For random encoders reveal their independent coins when proving lower bounds and average over them.

Compare familiar transcripts with transcripts under $U$, keeping the same distribution of messages and masks. The likelihood ratio $\Lambda$ at transcript $y$ is $2^s\Pr_\mu(HX=y)$. Its second moment under $U$ is the expected collision probability of two familiar images multiplied inside the expectation by $2^s$. Bound this factor by $2^t$. Two distinct vectors collide with probability $2^{-t}$ over $H$. Therefore
$$
\mathbb E_U\Lambda^2\le 1+(2^t-1)(1+2^{G-504})/512.
$$
If the detector accepts at least $1-\alpha$ of familiar tasks, Cauchy–Schwarz forces
$$
\Pr_U(\mathrm{accept})\ge
\frac{(1-\alpha)^2}{1+(2^t-1)(1+2^{G-504})/512}.
$$
Under $U$ the familiar fraction is $a$, so the outside miss rate is at least $(\Pr_U(\mathrm{accept})-a)/(1-a)$.

At 16 labels, $G=503$ and $\alpha=0.01$, the miss rate is at least **1.01044%**. Even 504 bits fail at 15 labels. The complete map succeeds at 16 with zero false alarms. Thus 16 labels and 504 bits are simultaneously sharp there, also under a 1% false-alarm allowance. At 501 bits, 17 labels are necessary and sufficient.

## 4. How much inheritance suffices as the evidence grows?

Return to zero false alarms and a 1% miss limit. The table bounds the smallest fixed-length message for detection alone. The upper bounds send entire rows of the affine law. The first row also uses Section 3.

| Random labels | Necessary bits | Sufficient bits |
|---:|---:|---:|
| 16 | **504** | **504** |
| 17 | 492 | 495 |
| 20 | 465 | 468 |
| 32 | 357 | 360 |
| 48 | 213 | 216 |
| 60 | 106 | 108 |
| 63 | **81** | **81** |
| 64 | 74 | 81 |
| 65 | 69 | 72 |
| 66 | 65 | 72 |
| 67 | **63** | **63** |
| Arbitrarily many | 60 | 63 |

### Lower bound from the possible laws in a message

For message $g$ let $L_g$ be its number of possible maps and $U_g$ the union of their graphs. Write $u_g=|U_g|$. A zero-false-alarm detector must accept the entire image $HU_g$. We first show
$$
u_g\ge 256 L_g^{1/9}.
$$
For each input $w$, let $v_w$ count its different possible outputs in the cell. On any ordered affine basis of nine inputs the nine outputs determine the entire map. Thus the product of the nine $v_w$ is at least $L_g$. Average the logarithm over uniform bases. Each position is marginally uniform. The arithmetic mean of $v_w$ is at least its geometric mean and $u_g=\sum_w v_w$. This proves the inequality. Consequently
$$
\mathbb E_g\,N/u_g\le 2^{56}\mathbb E_g(1/L_g)^{1/9}
\le 2^{G/9}
$$
by concavity and the message count.

Now use an auxiliary draw uniform on $U_g$. It need not equal the actual familiar distribution. Every possible outcome of this draw must be accepted. Conditional on rank $s$, a nonzero vector lies in the random kernel with probability $(N2^{-s}-1)/(N-1)$. Two independent auxiliary draws are equal with probability $1/u_g$. The same likelihood calculation as above, now with this auxiliary distribution, gives second moment
$$
1+(2^s-1)\frac{\mathbb E_g(N/u_g)-1}{N-1}.
$$
Cauchy–Schwarz applies at **each rank**, with acceptance probability one for the auxiliary draw. A detector with miss rate at most $\delta$ must therefore satisfy
$$
\boxed{a+(1-a)\delta \ \ge\
\mathbb E_s\left[\frac{1}{1+(2^s-1)(2^{G/9}-1)/(N-1)}\right].}
$$
The left side is the allowed acceptance probability under the full uniform law. Replacing $2^s$ by its mean gives a weaker bound. At 67 labels the rank average rules out 62 bits because the right side exceeds 0.010507. Even if the learner sees $X$ in full, taking $s=64$ requires at least $\lceil9\log_2(1/(a+(1-a)\delta))\rceil=60$ bits for $\delta=0.01$.

### Construction

Transmit $b$ whole output rows, costing $9b$ bits. The union of possible graphs is an affine space of size $N2^{-b}$. Accept precisely its image. Under a uniform switch vector, either the vector is in this space or a distinct member gives the same labels. A union bound gives acceptance probability at most
$$
2^{-b}\big[1+(N-1)2^{-t}\big].
$$
Select the smallest whole $b\le56$ making this at most $a+(1-a)\delta$. This gives the table. The exact outside miss probability is $(\mathbb E\,2^{h-s}-a)/(1-a)$ where $h$ is rank on the $64-b$ dimensional space of unknown directions. With seven rows at 67 labels it is **0.97485%**.

## Checks and limits

Run `python3 -B check_shift.py`. It enumerates all transcripts on a four-bit model for 72 mixture predictions, 24 detection risks and 12 support checks. It also checks every one-bit encoding of the four one-input, one-output affine maps. The large calculations use rational arithmetic. Fractional ninth roots in lower bounds are rounded upwards to weaken the bound.

The 99% and 90% criteria are explicit design choices. These results concern average task error with noiseless observations. They give no guarantee against a selected worst-case outside rule. [Several inherited families](FAMILIES.md) considers a different operation, identifying a family and predicting its answer together.
