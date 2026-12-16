# How small can a machine be if it must keep learning?

*Guide to the density of intelligence notes · 16 December 2026*

Imagine two machines that both get 50% on a new task. After 11 examples one gets 94%. The other still gets about 50%. In [this example](INHERITANCE.md) the first machine inherits a way to use evidence that the second must discover for itself. A test before learning misses the entire difference.

**Fix a learning curve and a cost per answer. How much information must survive from earlier tasks?** This question measures one form of intelligence density. It also makes the tradeoffs visible. A short description can require costly discovery, temporary storage or a much larger working machine.

## What to hold fixed

Choose the distribution of laws, tasks and questions before choosing a machine. Specify how it receives evidence, which actions it may take and what state survives. Set accuracy targets $p_m$ after each of several budgets $m$ of new examples. For example, minimize inherited bits $G$ subject to

$$
\Pr(\text{correct after }m\text{ examples})\ge p_m
\quad\text{for each specified }m,
\qquad
\text{earlier tasks}\le T,\quad
\text{discovery work}\le C_{\rm train},\quad
\text{peak memory}\le W,\quad
\text{adult bits}\le M,\quad
\text{mean operating cost}\le C.
$$

Charge separately for development and the fixed program when comparing whole machines. If the program is given, only its learned state is being priced. Peak memory includes temporary work. Count a worst-case read limit separately from an average cost. The notes vary the objective and deliberately leave different resources free.

## Where to start

| Question | Result under the stated assumptions | Derivation |
|---|---|---|
| Can one prior task change how quickly the learner acquires new capabilities? | At 8,064 inherited bits, chosen task 144 cuts the fresh labels needed for 224 families from 64 to 11. Random training gives a sharp transition in mean accuracy in a growing environment at the same inherited size. | [Breadth and experience](EMERGENCE.md) · [Random training and scaling](TRANSITION.md) |
| Can a learner discover the arithmetic hidden behind unrelated symbols? | An operation on three scrambled alphabets of 256 symbols needs 5,030 inherited bits under the stated reach target. At least 629 chosen examples are necessary and 764 suffice. | [Discovering the arithmetic](LANGUAGE.md) · [Random observations](PASSIVE.md) |
| When can a learner tell its inherited rule is wrong? | With the rule it takes 11 labels to answer familiar tasks at 90%, 16 to detect 99% of outside tasks with zero false alarms and 67 to answer those tasks at 90%. | [Wrong priors](SHIFT.md) |
| Can a learner identify the family and answer correctly? | With four disjoint families, 13 labels suffice for both marginal 90% targets. It takes 14 for 90% joint success. | [Several families](FAMILIES.md) |
| How many families can use the same evidence? | On the same 240 unseen families, two training panels give identical joint information. One reaches 224 families at 90% after 11 labels. The other reaches none under the 99% guarantee. | [Breadth](BREADTH.md) · [Prior tasks](SAMPLE_BUDGETS.md) |
| What if the learner has the rules but loses their names? | A shuffled catalog needs 18 examples instead of 11. At 11 examples, an index for all 224 names costs exactly 1,431 bits when the catalog is given. | [Hidden sites](HIDDEN_SITES.md) · [Index size](ROUTING.md) |
| Can inheritance improve learning while initial accuracy stays at chance? | A new parity task needs 11 examples for 90% instead of 67. For the 11-example goal, 478 inherited bits are necessary and 501 suffice. | [Inheritance](INHERITANCE.md) · [Size of the shared rule](META.md) · [Coverage](COVERAGE.md) |
| How much does one more memory read buy? | With one learned convention, two reads need about $2n$ bits for exact answers. Three need $n$. The two-read lower bound permits adaptive access and nonlinear storage. | [Rule reads](RULE_READS.md) · [Nonlinear codes](NONLINEAR.md) |
| How costly is a small error allowance? | For a continuous cutoff, reducing mean error to $\varepsilon$ takes capacity of order $\varepsilon^{-1/3}$ at cost 1.25 and $\varepsilon^{-1}$ at cost 1.20. The capacity is the smaller of adult bits plus one and distinguishable learned states. | [Growth](GROWTH.md) · [Positive error](ERROR.md) |

## What sets the price?

| Comparison | What changes |
|---|---|
| [Which observation matters?](README.md#5-what-if-the-learner-has-to-infer-a-rule) | With one residual bit in each design, the best unseen accuracy is 50% or 98.98%. The difference is how many answers depend on that bit. |
| [Reuse](REUSE.md) · [Discovery](DISCOVERY.md) · [Joint limits](JOINT.md) | With one raw read and 90% accuracy, two summary bits require 170 random training projects in one workload. A second workload requires 20 bits and 10 or 11 projects. The hidden wiring matters. |
| [Training work](EFFORT.md) | The 170-project proof permits exhaustive search. With polynomial work, 384 random projects suffice. Choosing the examples gives a 248-project construction and a matching leading sample bound as the groups grow. |
| [Peak memory](SPACE_TIME.md#when-the-learner-and-executor-share-one-memory-limit) | For one-pass parity learning in the stated sample range the peak is of order $\max(n^2,t\,2^{n/t})$. Choosing the examples removes the quadratic training term. |

## Open questions

* How many **random** projects does the two-check learner need if training work is polynomial? The chosen-input proof uses feedback.
* Can the cycle reach 90% in ten projects at 20 bits? Keeping one matched source per bucket is insufficient, even with optimized compression.
* How much discovery work and peak memory does it take to choose among several plausible mathematical descriptions before fitting their parameters?

These are solvable examples and open questions. They give no numerical estimate of the minimum size of a brain or general AI. Each note describes its checks. From this directory run all finite checks with `for file in check*.py; do python3 -B "$file" || break; done`.
