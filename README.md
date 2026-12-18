# physics-slop

Suppose a model answers a geography question correctly on Monday. On Tuesday you teach it the shipping rules for a warehouse. On Wednesday it gets the geography question wrong. What happened? One possibility is that training damaged what the model knew about geography. Another is that training made shipping codes more likely answers to all sorts of questions. The distinction matters. In the second case you might get the answer back without teaching the model geography again.

That happened in an [experiment with a small language model](intelligence-density/sst/EXPERIMENTS.md#did-the-model-forget-berlin). Each paper here starts with a measurement that answers one question well. Then we ask how far we can trust it to answer a second question. Can a short test tell us how long a quantum memory will last? If there are three good ways to compress a table, can we predict how well a mixture of them will work? Can we tell how easily a model will learn its next task by testing everything it can do today?

A fourth question comes from celestial mechanics. In December 2026, [Ilan Doron-Arad and Elchanan Mossel](https://arxiv.org/abs/2612.22767) showed that predicting even one distance in the Newtonian three-body problem can be PSPACE-hard. [Does prediction become easy when the motion is integrable?](uniform-prediction/README.md) Our paper gives conditions under which it does, and an example where a single position at time 1 is still PSPACE-hard to predict.

A separate [experimental note](intelligence-density/sst/EXPERIMENTS.md) tests when protecting old skills helps in a neural network. The papers in this repository are working drafts. None has been submitted or peer reviewed.

## Repository layout

The introductions below explain the problems and work through examples. Each folder has a reading guide, the paper and its checks. Download the HTML guides and open them locally to use the interactive examples.

<!-- Give each paper a self-contained introduction. Explain the problem, why it matters and what a reader might reasonably expect. Give the README more room for a worked example before stating the result, its limits and the evidence. -->

| Folder | Title | Date | Quick links |
|---|---|---|---|
| [surface-memory/](surface-memory/README.md) | Rare spatial fluctuations and the lifetime of a surface-code memory | Dec 2026 | [PDF](surface-memory/surface-memory.pdf) · [1-page guide](surface-memory/illustrated-guide.pdf) · [HTML paper](surface-memory/paper.html) · [Reading guide](surface-memory/index.html) |
| [schmidt-partition-rank/](schmidt-partition-rank/README.md) | Schmidt spectra and approximate (2,2)-partition rank | Dec 2026 | [PDF](schmidt-partition-rank/schmidt-partition-rank.pdf) · [Reading guide](schmidt-partition-rank/index.html) · [Interactive toy](schmidt-partition-rank/toy-visual.html) · [Review checklist](schmidt-partition-rank/REVIEW.md) |
| [intelligence-density/](intelligence-density/INDEX.md) | Same predictions, different costs of learning | Dec 2026 | [Theory PDF](intelligence-density/sst/subspace-tuning.pdf) · [Experimental note](intelligence-density/sst/EXPERIMENTS.md) · [Worked example](intelligence-density/sst/README.md) · [Interactive guide](intelligence-density/sst/index.html) |
| [uniform-prediction/](uniform-prediction/README.md) | Polynomial-Time Prediction Near Regular Liouville Tori | Dec 2026 | [PDF](uniform-prediction/output/pdf/prediction.pdf) · [LaTeX](uniform-prediction/source/prediction.tex) · [Replication guide](uniform-prediction/replication/README.md) |
| [composition-pilots/](composition-pilots/README.md) | Compression, shared references, and bottom-up skill libraries | Dec 2026 | [Computational composition checkpoint](composition-pilots/CHECKPOINT-2026-12-17.md) · [Initial log](composition-pilots/README.md) · [Fork pilot](composition-pilots/fork-pilot/README.md) · [Stream pilot](composition-pilots/stream-pilot/README.md) · [Template pilot](composition-pilots/template-pilot/README.md) · [Review](composition-pilots/composition-review/README.md) |
| [induce/](induce/README.md) | Learning executable behavior by running experiments | Dec 2026 | [Quillmoth on two commands](induce/referee/QUILLMOTH.md) · [Learner interface](induce/src/api.rs) |

---

## 1. [Rare spatial fluctuations and the lifetime of a surface-code memory](surface-memory/README.md)

A quantum computer has to keep information intact while it works. A single physical qubit is fragile. A **surface code** spreads one qubit's worth of information over a grid of physical qubits. At regular intervals the machine checks small groups of neighbors for signs of errors. These checks reveal clues about what went wrong without reading out the stored information. A program called a **decoder** uses the clues to decide how to correct the errors.

Making the grid larger costs hardware. How much extra time does that hardware buy? A natural way to estimate this is to measure how often the decoder makes a mistake in one round. If the odds stay the same and each round is independent, we know how to turn that measurement into a prediction for a long computation.

Now suppose a rare disturbance makes a whole region of the grid unreliable. Compare two ways this can happen.

* In one memory, each device draws its own map of error rates when it starts up. Those rates stay fixed. The actual errors can still change every round.
* In the other, the device draws a fresh map from the same distribution each round.

If one map in a million is dangerous, a device of the first kind has a one-in-a-million chance of ever seeing one. Over a million rounds a device of the second kind has about a **63%** chance. That counts encounters with danger. To calculate the chance of losing the stored information, we also have to ask which errors the decoder can correct and which ones cancel.

**What the paper proves.** Two memories can have exactly the same probability for every possible pattern of errors in one round, yet the memory with fixed rates can last exponentially longer. In one example, the logarithm of the lifetime grows on the scale of the grid's side length for fixed rates and only on the scale of its square root for changing rates. Even giving the decoder the rate maps leaves this difference in place.

* [Reading guide (HTML)](surface-memory/index.html)
* [Illustrated guide (1-page PDF)](surface-memory/illustrated-guide.pdf)
* [Full manuscript (17-page PDF)](surface-memory/surface-memory.pdf)
* [Offline HTML edition (MathML)](surface-memory/paper.html)
* [Standalone LaTeX source](surface-memory/surface-memory.tex)

<details>
<summary>Precise lifetime laws and checks</summary>

For code distance $d$ and spatial covariance decaying as distance$^{-a}$, write $s_a(d)=d^a$ for $0<a<1$, $d/\log d$ for $a=1$, and $d$ for $a>1$. Under the paper's assumptions, the lifetimes are $\exp[\Theta(d)]$ for frozen rates and $\exp[\Theta(s_a(d))]$ for refreshed rates. The example above uses $a=1/2$. The bounds hold for both syndrome-only and oracle decoders. Four stationary Gaussian environments can agree exactly on any prescribed finite space-time window yet have four distinct asymptotic combinations of one-round risk and lifetime.

```sh
cd surface-memory/source
python3 checks.py
python3 verify.py
python3 rectangle.py
```

</details>

---

## 2. [Schmidt spectra and approximate (2,2)-partition rank](schmidt-partition-rank/README.md)

Imagine a table of prices. Each row is a product, each column is a quantity, and every entry is the unit price times the quantity. A table with 100 rows and 100 columns has 10,000 entries. You can reconstruct all of them from just 200 numbers. Mathematicians call this a **rank-one** table because one product of two lists does the job.

Real prices might include a delivery charge or a bulk discount. One product may no longer fit the table. We can try adding two products, then three, and ask how much accuracy each extra piece buys. For a fixed choice of rows and columns there is a standard answer. A calculation called the singular value decomposition gives a list of weights. Add the largest few normalized squared weights to find how much of the table those pieces can capture.

A quantum gate transforms an input state into an output state. For a gate acting on two groups of qubits, called *registers*, we need **four** labels to look up one entry in its table. Two labels specify the inputs and two specify the outputs. We can put both inputs on the rows and both outputs on the columns. Or we can put the first register's input and output together on the rows and the second register's on the columns. A third arrangement pairs each input with the other register's output. Each arrangement has its own list of weights, called a **Schmidt spectrum**.

What if each piece can use whichever arrangement suits it best? Taking the largest weights from all three lists sounds sensible. But two large pieces could describe much the same part of the gate. The lists leave out how the pieces line up.

**What the paper proves.** When we can afford only a few pieces relative to the size of a register, pooling the lists gives an increasingly accurate estimate. With a larger allowance, the missing information can dominate. Two gates can have identical lists for every split and still need very different numbers of pieces for the same accuracy. This is about the size of a mathematical description. It does not count how many physical gates a computer must execute.

* [Reading guide (HTML)](schmidt-partition-rank/index.html)
* [Interactive toy visual (HTML)](schmidt-partition-rank/toy-visual.html)
* [Full manuscript (18-page PDF)](schmidt-partition-rank/schmidt-partition-rank.pdf)
* [LaTeX source](schmidt-partition-rank/source/schmidt.tex)
* [Technical review checklist](schmidt-partition-rank/REVIEW.md)

<details>
<summary>Approximation bound, separation and checks</summary>

For a bipartite unitary gate on dimension-$D$ registers, the sum of the $r$ largest pooled squared Schmidt coefficients predicts the best mixed three-cut fidelity $F_r$ within $\sqrt{3r/(D+1)} + 2r/D$. This error vanishes when $r=o(D)$, even with unbounded cancellation. At $r=\Theta(D)$ there are families with identical Schmidt spectra on all seven bipartitions that require $\Theta(D)$ and $\Theta(D^2)$ mixed terms at any fixed $0<f<1$. Appendix E extends the bracket to arbitrary nonuniform four-party states and proves a uniform exponential no-advantage theorem for fixed-gate tensor powers when the minimum cut entropy lies strictly below the minimum single-register entropy.

```sh
cd schmidt-partition-rank/source
python3 pooled.py
python3 block_check.py
python3 separation.py
python3 check.py
python3 verify_extension.py
python3 probe.py
python3 exchange.py
```

</details>

---

## 3. [Same predictions, different costs of learning](intelligence-density/sst/README.md)

One way to give an assistant ten skills is to keep ten copies of a language model and train each copy for a different job. That is expensive in memory. A single model could reuse what it knows about language across all ten jobs. The catch is that teaching it the tenth job might make it worse at the first nine.

Suppose a warehouse wants its assistant to send red items to bay A, green to B, blue to C and yellow to D. Four lines in a lookup table would solve this problem. We chose a rule this simple so we could test it on new orders and look for a harder-to-see cost. **What happens to everything else the assistant could already do?**

A language model scores possible continuations of a sentence, one small piece of text at a time. These pieces are called *tokens*. The same numbers inside the model, its *weights*, help score both “Order 713: blue mirror. Bay:” and “The capital of Germany is”. To teach a rule that persists when the examples are gone, we can adjust those weights until the desired continuations score higher. This is called **fine-tuning**. The shared weights give a shipping lesson a way to affect a geography answer.

One proposed safeguard is **subspace tuning**. The weights are arranged in tables called matrices. Each matrix amplifies some input patterns more than others. Subspace tuning protects the patterns the original matrices amplify most. The hope is that these patterns carry old skills and the rest can handle shipping. But a model might also keep all its old answers simply because it learned very little. So we have to measure both skills.

### Why can a restriction help?

Imagine an old cue that now points toward the wrong answer. An optimizer can improve by weakening the old cue or by learning to use a new one. The [paper](intelligence-density/sst/subspace-tuning.pdf#page=3) proves a case where ordinary Adam always damages the old skill by the time it learns the new one. Protecting the old cue forces Adam to use the other option. Change the task so the protected direction carries the only useful signal and learning stops completely.

The [experimental note](intelligence-density/sst/EXPERIMENTS.md) tests these two cases in a larger network. In one deliberately favorable test, both methods learned the new task perfectly. Ordinary training kept 24.6% of the old answers. Subspace tuning kept 100%. In the opposite test, ordinary training solved both tasks and subspace tuning got every new answer wrong.

### Did the model forget Berlin?

We tested Qwen3-0.6B on orders with new item names and IDs. We also checked the 19 of 32 unrelated prompts where it had originally predicted the correct first token. In the planned comparison we chose runs that got at least 80% of a separate set of 64 orders right and disturbed predictions on unrelated text the least. On the first shipping rule, ordinary training got 118 of 128 test orders right. Subspace tuning with 90% of directions protected got 114. Both kept 18 old answers. At 99% protection, no run met the 80% target.

In a follow-up we raised the requirement to 64 out of 64 on that separate set. On the same rule, both selected models then got **128 of 128** test orders right. Ordinary training kept **8 of 19** old answers. Subspace tuning kept **18**. The ordinary model completed “The capital of Germany is” with **B**. Ten of its eleven misses were bay codes.

We used six unrelated sentences to estimate how much training had raised or lowered each token's score on average. We subtracted that shift everywhere, without using the geography answers. **Berlin came back. Tokyo stayed wrong.** With this correction the ordinary model recovered nine old answers, taking it from 8 to 17. The protected model kept 18. Both still routed every order correctly. The gap fell from ten answers to one. We saw a one-answer gap after correction on a second shipping rule too. Each correction took 4,096 bytes to store.

**Compare old skills at the same level of new learning.** Then see which mistakes a simple correction can reverse. Here, we could recover most of the missing answers without giving the models another geography lesson. The experiment cannot tell us how much knowledge survived inside the model or how often the correction will work elsewhere.

### Can we predict which models will be easy to teach?

The [four-number example](intelligence-density/sst/README.md#why-two-equally-capable-models-can-learn-differently) isolates this question. Two machines add four numbers correctly for every possible input. Swap two internal connections and they still give the same sum. Under the protection rule, only one connection can change. The swap determines whether it carries a large or a small part of the signal needed for the new task.

One machine needs **99 times as much weight change** to learn the same example. This is a mathematical result about the two machines. It measures how far a weight must move, and says nothing about how long it takes to train Qwen.

[Four-page theory paper](intelligence-density/sst/subspace-tuning.pdf) · [Experimental note and plots](intelligence-density/sst/EXPERIMENTS.md) · [Try the column swap](intelligence-density/sst/index.html) · [Source and checks](intelligence-density/sst/source/README.md) · [All intelligence density notes](intelligence-density/INDEX.md)

```sh
cd intelligence-density/sst
python3 source/reach.py
python3 cases/summarize.py cases/results
```

---

## 4. [Polynomial-Time Prediction Near Regular Liouville Tori](uniform-prediction/README.md)

### Can three bodies solve a logic problem?

Take a logic problem with a sequence of “for every” and “there exists” choices. Is the resulting formula true? In [*The Three-Body Problem is Computationally Hard*](https://arxiv.org/abs/2612.22767), Ilan Doron-Arad and Elchanan Mossel show how to encode the formula in the masses, positions and velocities of three bodies. Two lighter bodies orbit a heavier one. Their close encounters carry out the computation. At the appointed time, the distance between the two lighter bodies tells you whether the formula is true.

The motion stays in a plane and the bodies avoid collisions. Even with a fixed observation time, approximating that one distance is **PSPACE-hard**. A polynomial-time algorithm for all those inputs would give a polynomial-time algorithm for every problem solvable with polynomial memory. See [Theorem 1](https://arxiv.org/pdf/2612.22767#page=4) and [Corollary F.3](https://arxiv.org/pdf/2612.22767#page=140).

**What if the motion is completely regular?** Start two oscillators at the origin. Give the second twice the initial speed of the first. The restoring force on each is proportional to the cube of its displacement. While the first completes one cycle, the second completes √2 cycles. Each returns exactly to its starting state. The pair never does.

Where will they be at time 2³⁰? That is more than a billion time units, but it takes just 31 bits to write the time. If we can see the two oscillators separately, we can reduce the time modulo each period. Now imagine that the equations mix the two motions so thoroughly that we cannot see which variables act as clocks. Is knowing that the clocks exist enough?

### What integrability buys you

Imagine drawing the two oscillators as hands on two clock faces. Each hand turns at a constant rate. A small error in a rate accumulates in proportion to time. To keep the same accuracy after twice as long, it suffices to halve the error in the rate. **That costs one more bit.** This is the physical intuition behind fast prediction.

For a system with enough independent conserved quantities that commute, the [Liouville–Arnold theorem](https://arxiv.org/pdf/1601.05041#page=8) explains when this picture works. Near a compact connected regular joint level, the state can be described by the settings of the clocks and their angles. Each choice of settings gives a torus. The angles advance at constant rates on it.

There is a computational question hiding in that picture. **What does it cost to turn the laboratory measurements into clock readings and back?** The classical theorem says that suitable coordinates exist. It gives no running time for that calculation.

Our result is that under the [regularity assumptions of Theorem 1](uniform-prediction/README.md#three-results), **the existence of those coordinates is enough for efficient prediction**. Fix a polynomial field with rational coefficients and a compact set of starting states covered by such charts. One algorithm recovers the full state in time polynomial in the input length, the requested precision and the number of bits in the time. Nobody has to supply the coordinates, conserved quantities or frequencies.

The idea is to test whether a clock runs steadily without knowing its rate. Its angle should have zero second derivative along the motion. The equations let us test this. We use linear programming to find approximate clocks and quantities that barely drift. We then check that the orbit stays in the proposed region and that the possible endpoints agree to the requested precision. A second theorem extends the method to selected tori in Kolmogorov–Arnold–Moser (KAM) theory, even with gaps between them.

### When regular motion is still hard

One of our mechanical systems separates into a clock and five independent oscillators. **Every hard input lies on a compact regular torus. Yet predicting one physical coordinate at time 1 to within 1/32 is PSPACE-hard.**

How can both statements hold? The axes of the five oscillators rotate with the clock position. One oscillator starts with a much larger amplitude than the others. A sequence of rotations determines which physical axis it lines up with at the end. Just as in the three-body result, one measurement decides a logic problem. In [our construction](uniform-prediction/output/pdf/prediction.pdf#page=18), the measured coordinate is at most 1/4 for a false formula and at least 3/8 for a true one.

The local forces are cheap to evaluate. The difficulty lies in keeping track of how the physical axes at the two ends of the trip line up. Each torus is compact, but the family reaches arbitrarily high energies and extends arbitrarily far in space. This system also uses a position-dependent mass matrix and analytic functions beyond polynomials.

So the familiar intuition that integrable motion is easy to predict has a precise range of validity. On a fixed compact set of regular tori with the stated hypotheses, we can exploit the geometry even when the coordinates are unknown. Across a growing family of tori, the relation between simple motion and a laboratory measurement can itself encode a long computation.

**Numerical check.** We predicted the two oscillators at time 2³⁰ in both the original and mixed coordinates. A separate rational calculation bounds each printed state error below 5.42 × 10⁻³⁸. The [experiment](uniform-prediction/replication/README.md) uses a supplied polynomial basis. It tests angle advance and endpoint recovery. The proof addresses the general search for coordinates.

[Full manuscript (21-page PDF)](uniform-prediction/output/pdf/prediction.pdf) · [LaTeX source](uniform-prediction/source/prediction.tex) · [Results](uniform-prediction/replication/quartic-lp/results.txt)

```sh
cd uniform-prediction
python3 -B replication/check_endpoints.py
```
