# What is the smallest inheritance that makes learning fast?

*16 December 2026 · A continuation of [What can you inherit if every answer changes?](INHERITANCE.md)*

Suppose an earlier generation could work indefinitely on a family of tasks. What must it pass on for the next generation to learn quickly? We can put a price on that capacity **before** the successor sees any examples.

For this family, initial accuracy is exactly 50% with any inherited message. To reach 90% after 11 examples on a fresh task, **478 bits are necessary and 501 suffice**, even if the earlier learner knows the family law. An individual answer rule takes only 65 bits. These bounds leave a 23-bit gap.

There is also a sharp change in how many examples a successor needs as earlier generations gain experience. The effect survives excluding every previously seen switch pattern from the test.

## The experiment

Fix a uniformly random affine map $F(w)=Aw+c$ from $d=8$ input bits to $D=56$ output bits. A task draws a fresh uniform $w$ and an independent fair bit $b$. For a uniform 64-bit question $q$, the answer is the parity

$$
y=q\cdot(w,F(w))+b \quad\text{over }\mathbb F_2.
$$

Every task uses the same map. The learner knows the family of possible maps. The fresh bit $b$ makes every single answer unpredictable until this task supplies evidence.

Measure **two different limits**.

* **Prior experience.** Give the learner $K$ independent completed tasks, including each whole 65-bit rule, and unlimited storage. A completed task can be obtained from 65 chosen questions. How many independent random labeled questions $m$ from the current task are needed?
* **Inherited size.** Give the encoder the true map for free. It can send an arbitrary $G$-bit message before this task is drawn. How small can $G$ be for a given $m$?

The decoder and learning protocol are fixed before the map is drawn. All information about the map must use the stated channel. Score mean accuracy over maps, tasks, examples and fresh queries. Arithmetic, training time, fixed program size and working memory are unrestricted. This measures shared information under a given learning procedure. It does not prove that the learning procedure itself has been discovered.

## What prior tasks buy

| Completed tasks $K$ | Accuracy after 11 labels | Labels to 85% | Labels to 90% | Labels to 95% |
|---:|---:|---:|---:|---:|
| 0 | ≈50% | 66 | 67 | 68 |
| 8 | 68.50% | 64 | 65 | 66 |
| 9 | 77.95% | 63 | 64 | 65 |
| 10 | 85.02% | 11 | 61 | 64 |
| 11 | 89.30% | 10 | 12 | 62 |
| 12 | 91.65% | 10 | 11 | 13 |
| 13 | 92.88% | 10 | 11 | 12 |
| 16 | 93.99% | 10 | 11 | 12 |

These are Bayes optima. The large jump from 61 to 12 depends on the target. At ten prior tasks the learner gets to about 89.00% after 30 labels. It needs 61 to exceed 90%. At eleven prior tasks it already reaches about 94.15% after 30 labels. **Report the learning curve alongside any threshold.**

There is a simple mechanism. Earlier observations determine the map throughout the affine span of the earlier inputs. Inside that span the new task is small. Outside it the 56 additional bits are still uniform. Ten previous inputs cover 78.00% of the new-input distribution in expectation. Eleven cover 88.30%. The learner can score well on the covered part long before it has enough evidence to solve the rest.

### The exact calculation

For $K,m\ge1$, subtract the first current label from the others and from the test answer. This cancels $b$. Conditional on the first mask, the $t=m-1$ difference masks form a uniform binary matrix $H$, and the new test difference is independent and uniform. The first label itself is uninformative.

Let $r$ be the dimension of the affine span $W$ of the $K$ earlier inputs. It has the rank distribution of $K-1$ independent uniform vectors in dimension $d$. Write $\lambda=2^{r-d}$. Given the data, every affine map extending the observed values is equally likely. At any $w$ outside $W$, evaluation adds one independent constraint per output bit, so $F(w)$ is uniform.

Subtract a known affine extension from the output coordinates and translate $W$ to a linear subspace. Adjust the labels by the known translation. The linear coordinate change preserves uniform masks. The conditional distribution of the new 64-bit vector is now a signed sum of uniform distributions on three nested spaces,

$$
U(V_2)-\lambda U(V_1)+\lambda U(V_0),
\qquad V_0=W\times\{0\}\subseteq V_1=W\times\mathbb F_2^D\subseteq V_2=\mathbb F_2^{d+D}.
$$

Here $W$ denotes the translated space. This expression simply replaces the uniform mass above $W$ with the known graph there.

Write the dimensions as $n_j=(r,r+D,d+D)_j$, the ranks of $H$ restricted to those spaces as $h_j$, and $s_j=2^{h_j-n_j}$. A uniform test is determined on $V_j$ by the observations exactly when it annihilates the kernel of the restriction. These events are nested, with $s_2\le s_1\le s_0$.

For a fixed test, sum the absolute difference of the two answer masses over all observed label strings. This gives twice optimal accuracy minus one. A determined test on a uniform space contributes a signed uniform distribution on its image under $H$. An undetermined test contributes zero by cancellation. There are four cases.

1. Determined on $V_2$, the correlation is 1.
2. Determined on $V_1$ only among the two larger spaces, the two surviving signed distributions agree in sign on the smaller image. Their difference has absolute mass $2\lambda(1-2^{h_0-h_1})$.
3. Determined only on $V_0$, the absolute mass is $\lambda$.
4. Otherwise the correlation is zero.

The optimal accuracy is therefore

$$
P(K,m)=\tfrac12+\tfrac12\mathbb E\big[s_2+2\lambda(1-2^{h_0-h_1})(s_1-s_2)+\lambda(s_0-s_1)\big].
$$

Generate the ranks in order by adding $r,D,d-r$ independent columns to a matrix with $t$ rows. A column preserves rank $h$ with probability $2^{h-t}$ and otherwise increments it. This gives the exact joint rank law. For $K=0$ use the 64-dimensional formula in [the original calculation](INHERITANCE.md). For $m=0$ accuracy is exactly one half.

### A symmetry between prior tasks and current labels

Let $B$ be a uniform binary matrix of shape $d\times(K-1)$, and $Z$ an independent uniform matrix of shape $(m-1)\times d$. Define

$$
P_0(K,m)=\tfrac12+\tfrac12\mathbb E\,2^{\operatorname{rank}(ZB)-d}.
$$

Then for $K,m\ge1$,

$$
P_0(K,m)=P_0(m,K),\qquad
0\le P(K,m)-P_0(K,m)\le 2^{m-1-d-D}.
$$

Indeed $B$ spans the old input differences. The effective current questions on that span are independent uniform linear forms, so $h_0$ has the distribution of the rank of $ZB$. The main term in correlation is $\lambda s_0$. The remaining correlation is $s_2-\lambda s_1+2\lambda(1-2^{h_0-h_1})(s_1-s_2)$. It is nonnegative since $h_2\ge h_1$, and at most $s_2+\lambda s_1\le2\cdot 2^{t-d-D}$. Transposition gives the symmetry.

For example, 11 completed tasks and 12 fresh labels, or 12 completed tasks and 11 fresh labels, both give 91.653221% to the displayed precision. The symmetry is in accuracy. One past task uses 65 chosen labels and one current observation uses a single random label. Their costs differ considerably.

## A control that rules out simple repetition

Condition the joint draw of 12 old tasks and one new task on the new $w$ differing from **all** old inputs. The probability of this event is $u=(255/256)^{12}$. It excludes even an old rule with its answers reversed. The uninformed learner still has uniform $w$ by symmetry.

A 504-bit construction sends any affine completion of the observed map. The successor uses the reduced eight-variable equations, sampling a uniformly random consistent solution before seeing the test, or guessing if inconsistent. For every covered $w$ its expected accuracy is the full-map score $P_8(m)$ from the original note. Outside the span, any different completed switch vector gives a fair comparison on a fresh mask. The unconditional expected coverage is $a=2P_8(12)-1$. All repeats are covered, so coverage after exclusion is $1-(1-a)/u$. The construction reaches at least

$$
\tfrac12+[1-(1-a)/u][P_8(11)-\tfrac12]=91.35604\%.
$$

Ten labels cannot suffice even with the full map. Write $b_*=2P_8(10)-1$. In the unrestricted draw, the reduced test is determined with probability $b_*$ independently of the old inputs. On determined tests removing the repeat mass $1-u$ removes exactly that much correct correlation. On undetermined tests each label cell had cancelling signs, so removing repeats can increase total absolute mass by at most $1-u$. After conditioning, accuracy is at most

$$
\tfrac12+\frac{b_*+(1-2b_*)(1-u)}{2u}=89.52981\%.
$$

Thus the 67-to-11 separation holds for genuinely unseen switch vectors within this family. It makes no claim about transfer to a different family of laws.

## How much machinery can be shared?

Return to independent tasks, without the exclusion control. Suppose discovery knows the exact map. The successor gets a $G$-bit message and $m$ random labels. To reach 90%, the following bounds hold for **any** encoder and decoder.

| Fresh labels $m$ | Necessary inherited bits | Sufficient inherited bits |
|---:|---:|---:|
| 11 | 478 | 501 |
| 12 | 469 | 495 |
| 16 | 433 | 459 |
| 32 | 289 | 315 |
| 48 | 145 | 171 |
| 64 | 1 | 27 |
| 67 | 0 | 0 |

Across this range the optimal message size lies between two parallel lines, clipped at zero, at most 26 bits apart. Their slope is **nine inherited bits per fresh label**. This is a bound on the overall curve. It does not fix each individual step.

### Construction

Pass on the affine rules for $\max(0,67-m)$ output coordinates for $11\le m\le67$. Each rule uses nine bits, including its offset. The remaining switch vector has $m-3$ independent unknown coordinates. With $m-1$ difference equations in $m-3$ unknowns, the expected kernel size is at most $1+1/4$, by counting nonzero vectors that map to zero. The probability that a uniform test is determined is the expected reciprocal kernel size, at least $1/(1+1/4)=0.8$ by convexity. Hence accuracy is at least 90%.

At $m=11$ one can do better. Remove three fixed coefficients of the first output row, keeping the offset and all other entries. When the three corresponding input bits are zero, the missing contribution is zero. Otherwise it is fair. The same nested-space formula now has $(d,D,r)=(8,1,5)$, after removing the known contributions. It gives **90.25748% with 501 bits**. With 17 completed tasks, send the 501 bits on full recovery and a fixed message otherwise. No flag is needed. Full recovery depends only on the earlier inputs, so conditioning on that event preserves the uniform map prior. The same independence holds on failure, when the fixed message leaves the fresh switch vector uniform. Have the decoder honor any test already determined by the full 64-dimensional equations, including on transcripts impossible under its compressed prior. This preserves its performance under the intended prior. Under a uniform switch vector all other tests are conditionally fair. Thus failure scores at least 50%. Weighting by the full-rank probability gives at least **90.10104%** after 17 completed tasks.

### Lower bound for arbitrary messages

Let $\beta=0.8$ and $s=d+1$. For a fixed message $g$, let $f_g(w,z)$ be the expected signed correlation of the decoder when the true switch vector is $(w,z)$, averaged over the fresh offset, training masks and test. Let $a_g=\max(f_g,0)$. Fix independent random coins whenever useful.

**One message has bounded total squared correlation.**

$$
\sum_{w,z} a_g(w,z)^2\le 2^{m-1}.
$$

Fix the training masks and first label. That label is fair and independent of the vector. There are at most $2^{m-1}$ remaining transcripts. For each transcript, consider the prediction as a sign function of the fresh difference mask, cancelling the first label. Its correlations with all parity functions have squared sum at most one by orthogonality. Keep only the vectors consistent with that transcript, then sum over transcripts. Averaging over masks and first labels preserves the bound by convexity.

**A good message must work on many independent inputs to the map.** For the message chosen by family $F$ let $u_F=2^{-d}\sum_w a_{g(F)}(w,F(w))$. Then $\mathbb E_F u_F\ge\beta$. Draw an ordered affine basis $w_1,\ldots,w_s$ uniformly. Define

$$
(\lambda_1,\ldots,\lambda_s)=(0,2^{-d},2^{1-d},\ldots,1/2),\quad
\rho=\prod_j(1-\lambda_j),\quad
V(u)=\prod_j\frac{(u-\lambda_j)_+}{1-\lambda_j}.
$$

At step $j$ the earlier affine span excludes fraction $\lambda_j$ of all inputs. Since every score lies in $[0,1]$, the conditional mean of the next score is at least $(u_F-\lambda_j)_+/(1-\lambda_j)$. Multiplying these bounds by successive conditioning gives a lower bound $V(u_F)$ on the expected product of scores. The product function is increasing and convex on $[0,1]$ because each factor is nonnegative, increasing and convex. Jensen's inequality and the second-moment inequality give

$$
\mathbb E_{F,\mathrm{basis}}\prod_j a_{g(F)}(w_j,F(w_j))^2\ge V(\beta)^2.
$$

**Count all messages.** For a fixed message independent of $F$, the values of a uniform affine map on any affine basis are independent uniform $D$-bit strings. For $R_g(w)=\sum_z a_g(w,z)^2$, the expected squared product on that basis is $2^{-Ds}\prod_j R_g(w_j)$. Drawing independent uniform inputs gives a basis with probability $\rho$. Dropping the basis restriction on the nonnegative product costs at most a factor $1/\rho$. The squared-correlation bound therefore gives at most $2^{-(D+d-m+1)s}/\rho$ for each fixed message. The maximum over the $2^G$ choices is bounded by their sum. Hence

$$
\boxed{G\ge (d+1)(D+d-m+1)+\log_2\rho+2\log_2 V(\beta).}
$$

At $m=11$ this is $477.1410979\ldots$, requiring at least 478 whole bits. For $m=65,66$ the displayed bound alone is vacuous, but zero bits are ruled out by the original uninformed accuracy. At $m<11$ even perfect knowledge of $F$ is insufficient.

### What this does and does not measure

The representation can contain more information than a single solution and still pay for itself through repeated use. For example, the 504-bit completion from 12 prior tasks passes 90% with 11 fresh labels. At 65 chosen labels per prior task the up-front cost is 780 labels. Each new task saves 56 relative to 67. If the two kinds of labels cost the same, 14 new tasks cover that initial label expenditure. This calculation ignores time, the cost of acquiring chosen examples, and work those earlier projects might already have required.

A more demanding experiment would keep this protocol but vary the family itself. First ask whether a successor can infer a fresh set of coefficients. Then ask whether it can learn a new rule of composition. The affine family, update options and unrestricted decoder here are supplied by the designer.

[Wrong priors](SHIFT.md) asks how soon the learner can tell the map is wrong. [Several families](FAMILIES.md) requires it to identify the right family and predict a fresh answer together. [Breadth](BREADTH.md) lets the map vary across families. [Which rule applies?](ROUTING.md) then hides the assignment of family names to maps.

Run `python3 -B check_meta.py` to reproduce the rational bounds. The script also enumerates full transcripts on small systems, checks the three-coefficient construction independently in a smaller dimension, and verifies the symmetry on a 16-by-16 grid. No neural model was tested. For related work on learning shared linear representations, see [Tripuraneni, Jin and Jordan](https://proceedings.mlr.press/v139/tripuraneni21a.html). The results here concern a binary affine prior. Publication priority has not been checked exhaustively.
