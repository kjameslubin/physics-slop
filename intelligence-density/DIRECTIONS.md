# Which results should survive?

*16 December 2026 · [Guide](INDEX.md)*

**Keep one research program about how prior knowledge changes the experiments a learner can perform.** Use the selection result as the opening problem, the general practice bound as the main theorem, and the failure of local tests as the main challenge to that theorem. Keep the noisy sensing calculation as an independent test. Stop adding variations of the polynomial example for now.

The strongest new observation is that an abstraction can serve as an experimental instrument. If a whole solution fails, it may be unclear which choice caused the failure. A trusted implementation of the other parts turns exactly the same verdict into a test of one remaining choice. This can reduce the cost of discovering further abstractions. The cycle is conditional on a source of reliable evidence.

## Ranking

I ranked the results by whether they change what we should measure, whether the conclusion survives stronger learners or different scores, and how much the construction assumes. This is a research judgment. Publication priority is unverified.

| Rank | Result | Why keep or cut it |
|---:|---|---|
| **1** | [Selection can prevent improvement](SELECTION.md) | Changes the objective. The best scores at two budgets can be impossible for one inheritance. At fixed memory a change from 49% to 51% weight on immediate performance can take eventual success from above 99.925% to below 50.078%. Keep the proof and the counterexample under balanced log loss together. |
| **2** | [Inherited bits and the cost of practice](PRACTICE.md) | Strongest general theorem. It gives the exact leading memory cost for every fixed set of practice problems under a whole-answer verifier. A predetermined batch can require a higher power of effort than feedback. The arithmetic is general. The unique-solution assumption is restrictive. |
| **3** | [Easier local tests can obstruct composition](COMPOSITION.md) | Best challenge to rank 2. The same number of valid answers on every local problem can yield either perfect recovery or exponential effort. This identifies what an adequate verifier must distinguish. The exponential cost depends on the weak final verdict. |
| **4** | [Knowing where to measure](SENSING.md) | Keep as a separate result. A small hint before observation beats complete knowledge afterward, even against adaptive measurement. It survives continuous noise and gives an explicit law for calibration, inherited bits and fresh evidence. The geometry has close precedents in communications. |
| **5** | [Changing representations without losing capability](#the-cost-of-replacing-a-library) | Retain one caution about temporary capacity. The result depends on an indivisible library and a restricted edit operation. It belongs with reconfiguration theory unless a comparable limit holds for free recoding. |
| **6** | [Improving without feedback](#two-controls-on-self-improvement) | Retain as a control. Unrestricted inference and computation-limited inference give different answers. Neither example shows a learner discovering a better learning algorithm. |
| **7** | [Memory needed to keep updating](#two-controls-on-self-improvement) | Drop as a main result. The separation is arbitrarily large but a delayed copy already produces it. It cannot distinguish intelligence from a buffer. |

### Why the first result changes the question

Two problems require the triples $(a,b,c)$ and $(c,d,e)$. Inheritance fits three symbols. Store the entire first answer and the learner must search for a pair to solve the other one. Store $a,b,d$ and the learner can discover $c$ and then $e$ through two single searches. Both messages have the same entropy. One of them initially completes almost nothing.

Let $I$ denote immediate performance and $F$ performance after practice. With one binary verdict per whole solution the full limiting frontier of this example is $F=1-I$ for $0\le I\le1/2$. Reporting the two best scores separately suggests the unattainable point $(1/2,1)$. The smallest possible worst shortfall from those two best scores is 25 percentage points.

There are three ways the conclusion can change.

* A verdict for each coordinate removes the conflict. It lets a learner that inherited a complete answer test the remaining choices separately.
* With equally frequent problems, scoring predictive probabilities by log loss enables one inheritance to attain both optima. If one problem occurs with probability $p>1/2$ at both stages, a sharp change returns under log loss when the immediate weight crosses $2(1-p)$.
* At fixed persistent memory, an omniscient teacher can precompute any final state if the request comes after practice. Reveal the request after inheritance but before practice and the separation returns. The learner can now decide what to forget.

These controls distinguish a selection effect, an evidence constraint, and a timing constraint. None alone establishes a biological or neural scaling law.

## What to retain from the earlier work

| Prior result | Recommended role |
|---|---|
| [Breadth](BREADTH.md), [Emergence](EMERGENCE.md) and [Transition](TRANSITION.md) | Keep the equal-information comparison and the distinction between a jump in predictive performance and a jump created by reliability. Include the 143-to-144 example. Move most counting details to an appendix. |
| [Source selection](SOURCE_FEEDBACK.md) | Keep the 187-task comparison as the bridge to active practice. In that example the progress signal is supplied by known linear algebra. In the new model a verified component can create a useful test for a different component. |
| [Inheritance](META.md) and [Language](LANGUAGE.md) | Keep one example of learning faster with no initial answer advantage. Use the hidden language construction as a warning about the cost of making a representation public. |
| [Rule reads](RULE_READS.md) and [Space and time](SPACE_TIME.md) | Keep as a separate architecture project. A lower bound on retrieval cost is valuable in its own right. It does not establish a theory of self-improvement. |
| More exact thresholds for the same affine family | Defer. Improving another finite constant will not resolve the assumptions about feedback, problem generation or discovery of the language. |

## Replace a single optimized curve with a feasible set

Preserve $G$ for inherited bits, $T$ for earlier training tasks and $m$ for fresh examples. Specify the interface for experiments separately. A passive labeled example, a chosen test with a one-bit verdict and a noisy scalar reading need different accounting. Let $t$ count practice trials when available, $\mathcal E$ specify legal experiments and feedback, and $M$ limit live state. Fix the program, work limits, proficiency and evaluation distribution explicitly.

Let $R_\pi$ be the number of passing families for one encoder and policy $\pi$. A useful joint guarantee at reliability $\rho$ is

$$
\mathcal A=\left\{(h_0,h_1):
\exists\,\pi\quad
\Pr\big[R_\pi(0)\ge h_0\ \text{and}\ R_\pi(t)\ge h_1\big]\ge\rho
\right\}.
$$

The two checkpoints share the same world and inheritance. Evaluate the first without leaking its verdict. To measure mean performance instead, use the pair of expectations from the same policy. Those two criteria are different. The selection theorem computes a mean-score frontier. The earlier breadth work uses outer reliability. Do not exchange the two without proof.

The original $R^*(G,T,m,p)$ is still useful as a separate-budget upper bound. In [the chosen polynomial example](EMERGENCE.md) one schedule actually attains the advertised checkpoints. The new result shows why this property deserves a proof for each model.

## Secondary models

### The cost of replacing a library

Suppose there are $n^2$ old tasks, one per cell of a square. A row module serves all cells in its row. A column module serves its column and is also needed for a new task. Begin with all rows and end with all columns. Both libraries have size $n$. Each edit can add, delete or atomically replace one module. With $s$ spare slots, $0\le s\le n$, the smallest possible peak number of unsupported old tasks is

$$
\left\lfloor\frac{(n-s)^2}{4}\right\rfloor .
$$

At some step exactly $r$ rows have been removed for every integer $r$ from zero to $n$. At that step at most $s+r$ columns are present. At least $r(n-s-r)_+$ cells have neither module. Maximize over $r$. Attain the bound by installing $s$ columns, then replacing rows by columns, then deleting excess rows. With no spare capacity the learner must temporarily lose about a quarter of the old tasks. Zero loss requires $n-1$ spare slots under atomic replacement.

This is a variant of [vertex cover reconfiguration](https://arxiv.org/abs/1402.4926). Its large cost comes from indivisible modules. Allow a general new interpreter that runs both representations and the lower bound needs a new proof. Set this model aside.

### Two controls on self-improvement

**Closed computation.** If all new data are generated from inherited state $S$ and private coins, the final state contains no extra information about the world conditional on $S$. With unrestricted inference an earlier decoder can simulate the entire procedure. With limited access, the same information can become easier to use. For example, given a uniform permutation table on $n$ symbols and a uniform output, $r$ adaptive forward lookups allow inverse prediction with probability at most $\min(1,(r+1)/n)$. Each miss leaves a uniform position among the uninspected entries. Reorganize the table into its inverse offline and one lookup is exact at the same final table size. This can sacrifice cheap forward access and costs preparation work. [Succinct permutation representations](https://arxiv.org/abs/1108.1983) and [self-improvement through sharpening](https://arxiv.org/abs/2412.01951) provide relevant background on representation and amortization.

**Continuous updates.** Each step exposes one new bit. The required answer is the oldest of the last $n$ bits. An encoder with the current history can store one answer in one bit. A machine that must keep answering as data arrive needs $n$ bits for exact performance. Feeding the same continuation to all histories reveals the last $n$ bits one at a time, so all $2^n$ histories require distinct states. This is a simple illustration of [predictive states](https://csc.ucdavis.edu/~cmg/papers/cmppss.pdf). It is too easy to obtain with no abstraction.

## The next hard problem

Give the learner a collection of components with several candidate implementations. Hide which components recur, how the names correspond, and which tests distinguish implementations that matter for downstream use. Give the teacher a bounded sample of earlier tasks. The learner can propose a test by assembling components it has already verified. Charge for discovering the correspondence, running the test, and retaining the result. Use fixed live memory. Keep a separate distribution of unseen combinations for evaluation.

Compare three learners at the same total cost. One receives a fixed set of tests. One chooses among those tests adaptively. One can construct and validate a new test that future learners can reuse. A gain over the first measures scheduling. A gain over the second would isolate the value of creating new experimental capabilities. A new test must have a specified source of ground truth. If it is only a computation on the current state, charge it as a change in access or work.

**Stopping rule.** Keep this direction only if the benefit survives multiple valid solutions, a proper scoring rule, and charging for the discovery of the tests. If the advantage disappears, the current results describe an unusually informative external interface. That would narrow the claim substantially.

The notes give proofs for idealized models and finite checks. The literature comparisons are targeted checks for close precedents. No neural experiments or comprehensive novelty review were performed.
