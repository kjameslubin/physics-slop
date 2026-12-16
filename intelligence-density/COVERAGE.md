# Which new tasks benefit from inheritance?

In [Meta](META.md), 12 complete prior tasks and 11 random labels on a fresh task give 91.65% optimal mean accuracy. The experiment that excludes repeats also clears 90%. There is a further distinction between a new combination of known relationships and a task that requires an independent relationship.

**On the latter tasks, even an informed evaluator who tells the learner it is facing such a task cannot get the 11-label optimum appreciably above chance. It takes 66 labels to reach 90%.** An adaptive stopping rule can prevent this gap in the same model.

## What a test on unseen inputs includes

Use the same uniform random affine map from eight input bits to 56 output bits. Each task has an input $w$, an output $F(w)$ and a fresh random reversal bit. The earlier tasks reveal their complete rules. Their inputs span an affine space $W$. Inside it, the old tasks determine $F(w)$ by taking affine combinations. Outside it, $F(w)$ is still uniform. The new task's input is hidden from the learner.

| New input after 12 prior tasks | Probability before exclusion |
|---|---:|
| Exact repeat | 4.5881% |
| Unseen, inside the old span | 89.3764% |
| Unseen, outside the old span | 6.0355% |

Thus 6.3257% of nonrepeats are outside. The original result demonstrates real generalization to combinations that were never observed. The average gives little weight to the missing directions.

## An exact test outside the span

Condition the **joint draw** of prior tasks and the fresh task on $w$ falling outside $W$. Tell the learner this condition but do not reveal $w$. This favors the learner. Prior histories that cover the full space never enter this test.

Let $P_n(m)$ denote optimal accuracy after $m$ labels for a uniform $n$-bit switch vector with a fair reversal, as in [Inheritance](INHERITANCE.md). Given old rank $r<8$, let $a=2^{r-8}$. The exact optimum on this conditional test is

$$
P_{\mathrm{out},r}(m)=P_{64}(m)+\frac{a}{1-a}\left[P_{56+r}(m)-P_{64}(m)\right].
$$

**Derivation.** Translate the old span to a linear space. Write $V$ for the full 64-dimensional space and $S=W\times\mathbb F_2^{56}$ for the excluded part. The prior over switch vectors outside is the signed mixture $[U(V)-aU(S)]/(1-a)$, where $U$ denotes a uniform law. Subtract the first label to cancel the reversal, leaving $m-1$ random linear equations.

For fixed equation masks and a test, the optimal correlation is the sum over observed label strings of the absolute difference between the two test-answer masses. A uniform space contributes zero signed difference if the test is undetermined, by cancellation inside each label cell. If it is determined, the absolute differences sum to one. There are three cases.

* If the test is determined on $V$, it is determined outside too. Correlation is one.
* If determined only on $S$, only the subtracted term contributes. Correlation is $a/(1-a)$.
* If undetermined on both, correlation is zero.

The events of determination are nested. Their probabilities are $2P_{64}(m)-1$ and $2P_{56+r}(m)-1$. Averaging gives the formula. With no labels both sides are one half.

Weight each rank by its original probability times $1-a$, then normalize. The original rank distribution is that of 11 uniform vectors in eight dimensions.

| Fresh labels | Best mean accuracy outside |
|---:|---:|
| 11 | At most $1/2+2^{-54}$ |
| 65 | 88.8455% |
| 66 | 94.0507% |

For the 11-label bound, the probability of a determined test in dimension $n$ is at most $2^{10-n}$. Substitute this bound in the nonnegative weighted sum of determination probabilities and use $a\le1/2$. The last two rows pin down the 90% threshold by monotonicity. At 66 labels we use the knowledge that the task lies outside. This is a different evaluation distribution from the unconditioned 67-label baseline.

## A stopping rule for acquiring earlier tasks

Return to ordinary independent sampling. The 91.65% average after 11 labels combines quite different histories.

| Rank of earlier inputs | Chance after 12 tasks | Optimal conditional mean after 11 labels |
|---|---:|---:|
| 8 | 88.05% | 94.15% |
| 7 | 11.69% | 73.50% |
| 6 or less | 0.25% | At most 62.13% |

Only full rank clears 90% in conditional expectation. This does not guarantee a particular score on every task. With a fixed count, 14 previous tasks give a 96.92% chance of full rank and 16 give 99.22%.

If the number of earlier tasks can vary, stop as soon as their inputs span all eight dimensions. At rank $r$ a random task raises rank with probability $1-2^{r-8}$. The first point gives rank zero. The expected number of tasks to full coverage is therefore

$$
1+\sum_{r=0}^7 \frac{1}{1-2^{r-8}}=10.60278\ldots
$$

There is no finite worst-case stopping time. If earlier questions can be chosen, first request the empty mask and the eight singleton input masks to learn each candidate's reversal and input. Ask for the 56 remaining singleton labels only on the first task and the eight that raise rank. The expected cost is $9(10.60278\ldots)+9(56)=599.43$ labels. The resulting 504-bit map gives 94.15% expected accuracy after 11 fresh labels. There is also a fixed-budget comparison. On the same 12 prior tasks, this procedure uses at most $12(9)+9(56)=612$ labels. If an input lies in the old span, its output follows from the retained basis and its reversal is already known. Thus the learner can reconstruct the entire original history and attain the same 91.65% mean as the 780-label procedure. This saving requires control over the questions on prior tasks. The new task still gets 11 random labels.

For PGI, the analogous experiment would hold out both new combinations of familiar accounting conventions and cases requiring an additional convention. Report the learning curve for each. The rank test works because the toy family is known and linear. A practical coverage test for code remains an open problem.

Run `python3 -B check_coverage.py`. It checks the conditional formula against 30 small exhaustive transcript counts, evaluates the rank averages with rational arithmetic and checks the stopping probabilities.
