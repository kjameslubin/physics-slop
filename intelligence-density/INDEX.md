# How small can a machine be if it must keep learning?

*Guide to the density of intelligence notes · 16 December 2026*

Imagine two machines that have both learned to do the accounts for one company. One keeps a complete set of answers for that company. The other has worked out how to read a ledger and which questions to ask about local accounting rules. Give them last year's books and they might look equally capable. Now send them to a new company. How many corrections will each need before you trust its work?

This is the problem behind **intelligence density** in these notes. Compressing last year's answers is one way to make a machine smaller. We want to know how small we can make the part that helps it learn the next job. To measure that, we give it a sequence of jobs, limit what it can carry from one to the next, and test it after different amounts of practice. The cost of finding a useful rule, the space to keep it and the work to use it can all be different.

Here is a [case we can solve exactly](INHERITANCE.md). A box has 64 switches. Each question names a random group of switches and asks whether an odd number of them are on. Each new box comes with fresh settings and may reverse the meaning of yes and no. But the manufacturer always uses the same wiring rule to set the last 56 switches from the first eight.

Knowing the wiring gives you **no advantage on the first question**. Either convention is equally likely. Once you see examples, you can use the wiring to turn a question about 64 switches into one about eight. After 11 random examples, a learner with the wiring gets about 94% right. A learner without it still gets about 50% and needs 67 examples to reach 90%. A test before practice misses the entire value of the wiring.

This example gives the learner the wiring for free. [How much space does it take to keep the rule?](META.md) [How many earlier jobs reveal it?](COVERAGE.md) [What if a new box uses a different rule?](SHIFT.md) Each note changes one part of the experiment so we can see what it costs. The [language model study](sst/README.md) asks a related question about models that already work. Can two models that agree today have different capacities to learn tomorrow?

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

The [research priorities](DIRECTIONS.md) compare seven directions. Start with [selection and the ability to improve](SELECTION.md) for a case where rewarding immediate performance can rule out a much better learner after practice.

For a first example with errors, [what changes when one label in ten is wrong?](NOISE.md) The 64-switch learner now needs **20** fresh labels with the correct inherited map and **133** without it. See the [finite sample proof](NOISE_PARITY.md) and [checks](check_noise.py).

| Question | Result under the stated assumptions | Derivation |
|---|---|---|
| Can selecting for current performance prevent improvement? | With 48 inherited bits, changing the weight on immediate performance from 49% to 51% shifts the selected learner's eventual success from above 99.925% to below 50.078%. | [Selection](SELECTION.md) |
| Can one learned component make other components cheaper to discover? | Six extra types of practice problem cut the cost of reaching 90% on the same unseen pairs by a factor greater than 33,000. Allowing more valid local solutions can reverse the benefit. | [Practice](PRACTICE.md) · [Composition](COMPOSITION.md) |
| Can a short hint before collecting data beat full information afterward? | Under a noisy measurement budget, 128 bytes before observation give at least 94.4558% accuracy. Exact knowledge of the direction afterward gives at most 53.125%. | [Sensing](SENSING.md) |
| Can an inherited map move a learner across the prediction threshold? | With the same 1,024 noisy examples, an inherited 13 KiB map takes optimal accuracy from at most 50.0153% to at least 99.9871%. Both learners start at chance. | [Noise](NOISE.md#3-what-inheritance-buys-under-label-noise) · [Sharp transition](NOISE_PARITY.md#6-a-sharp-transition-in-clean-prediction) |
| When should the learner move to a new source? | With 187 earlier tasks, a decision based on previous inputs gives at least 93.780% mean accuracy. Every fixed schedule gives at most 63.531%. | [Source feedback](SOURCE_FEEDBACK.md) |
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
| [Reliability under storage errors](NOISE.md#2-how-much-protection-does-a-reused-bit-need) | At 10% independent bit errors, 90% mean accuracy needs 2 or 32 bits. Passing 90% on 99% of projects requires 11 bits for two checks. For 32 checks the minimum lies between 57 and 72. |
| [Training work](EFFORT.md) | The 170-project proof permits exhaustive search. With polynomial work, 384 random projects suffice. Choosing the examples gives a 248-project construction and a matching leading sample bound as the groups grow. |
| [Peak memory](SPACE_TIME.md#when-the-learner-and-executor-share-one-memory-limit) | For one-pass parity learning in the stated sample range the peak is of order $\max(n^2,t\,2^{n/t})$. Choosing the examples removes the quadratic training term. |

## Small model experiment

**[Same predictions, different costs of learning](sst/subspace-tuning.pdf)** · [Interactive guide](sst/index.html) · [Source and verification](sst/source/README.md). Two classifiers with identical predictions throughout ordinary Adam training can require a 99-fold difference in weight displacement under subspace tuning. The five-page note gives the proof, two small experiments and an epilogue on recovering answers with a 4,096-byte correction.

[When does subspace tuning help?](sst/cases/README.md) compares two engineered extremes and a new shipping rule on Qwen. The [four-coordinate example](sst/cases/FOUR.md) gives two models with identical initial predictions, identical singular values and the same prediction path under ordinary Adam. Swapping two columns reverses which task they can learn under fixed subspace tuning. The [measurements](sst/cases/results/comparison.png) show how learning rate changes the balance between new answers and old ones.

[Subspace tuning on Qwen3-0.6B](sst/README.md) tests whether the choice of update directions affects forgetting. At 60 steps the projected update retained all 19 original fact hits. Ordinary Adam retained six at the same rate and all 19 with a tenfold smaller rate. The [plan](sst/PLAN.md), [figure](sst/results/comparison.png) and [measurements](sst/results/summary.csv) distinguish the effects of projection, training time and learning rate. These are experimental results on eight training examples.

## Open questions

* How many **random** projects does the two-check learner need if training work is polynomial? The chosen-input proof uses feedback.
* Can the cycle reach 90% in ten projects at 20 bits? Keeping one matched source per bucket is insufficient, even with optimized compression.
* Which comparison graphs reach 90% on unseen pairs and 99% on the hidden sign with the fewest noisy observations? How small can a protected summary for 32 checks be?
* How much discovery work and peak memory does it take to choose among several plausible mathematical descriptions before fitting their parameters?

These are solvable examples and open questions. They give no numerical estimate of the minimum size of a brain or general AI.

## Complete reading and verification list

The [research ranking](DIRECTIONS.md) gives the rationale for the reading order. The table groups notes that share a verification script.

| Topic | Notes | Finite checks |
|---|---|---|
| Learning to improve | [Selection](SELECTION.md) · [Practice](PRACTICE.md) | [check_practice.py](check_practice.py) |
| Composition | [Local and joint solutions](COMPOSITION.md) | [check_composition.py](check_composition.py) |
| Observation | [Choosing measurements](SENSING.md) | [check_sensing.py](check_sensing.py) |
| Noisy labels and memory | [Cycles, reuse and inheritance](NOISE.md) · [Bayes thresholds](NOISE_PARITY.md) | [check_noise.py](check_noise.py) |
| Foundations | [Generalization and compression](README.md) | [check.py](check.py) |
| Access | [Reading a shared rule](RULE_READS.md) | [check_rule_reads.py](check_rule_reads.py) |
| Access | [Nonlinear storage](NONLINEAR.md) | [check_nonlinear.py](check_nonlinear.py) |
| Access | [Training and execution memory](SPACE_TIME.md) | [check_space_time.py](check_space_time.py) |
| Reuse | [Shared computations](REUSE.md) | [check_reuse.py](check_reuse.py) |
| Reuse | [Discovering the wiring](DISCOVERY.md) | [check_discovery.py](check_discovery.py) |
| Reuse | [Learning and storage together](JOINT.md) | [check_joint.py](check_joint.py) |
| Reuse | [Cost of the search](EFFORT.md) | [check_effort.py](check_effort.py) |
| Development | [Discovery, expansion and operation](GROWTH.md) | [check_growth.py](check_growth.py) |
| Development | [Allowing small errors](ERROR.md) | [check_error.py](check_error.py) |
| Inheritance | [Learning a fresh task](INHERITANCE.md) | [check_inheritance.py](check_inheritance.py) |
| Inheritance | [Size of the shared map](META.md) | [check_meta.py](check_meta.py) |
| Inheritance | [Coverage and extrapolation](COVERAGE.md) | [check_coverage.py](check_coverage.py) |
| Inheritance | [Detecting a wrong prior](SHIFT.md) | [check_shift.py](check_shift.py) |
| Inheritance | [Choosing a family](FAMILIES.md) | [check_families.py](check_families.py) |
| Breadth | [Transfer to unseen families](BREADTH.md) | [check_breadth.py](check_breadth.py) |
| Breadth | [Prior and fresh samples](SAMPLE_BUDGETS.md) | [check_sample_budgets.py](check_sample_budgets.py) |
| Breadth | [Hidden assignments](HIDDEN_SITES.md) | [check_hidden_sites.py](check_hidden_sites.py) |
| Breadth | [Index size](ROUTING.md) | [check_routing.py](check_routing.py) |
| Breadth | [Emergence](EMERGENCE.md) · [Random training](TRANSITION.md) | [check_emergence.py](check_emergence.py) |
| Breadth | [When to change sources](SOURCE_FEEDBACK.md) | [check_source_feedback.py](check_source_feedback.py) |
| Discovering structure | [Hidden arithmetic](LANGUAGE.md) | [check_language.py](check_language.py) |
| Discovering structure | [Random observations](PASSIVE.md) | [check_passive.py](check_passive.py) |

Run all scripts from this directory with `for file in check*.py; do python3 -B "$file" || break; done`.
