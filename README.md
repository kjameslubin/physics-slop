# physics-slop

Working drafts in mathematical physics, quantum information and machine learning. None of these drafts have been submitted or peer reviewed.

**What can two systems have in common while behaving very differently?** Two memories can have the same error statistics today and last for very different lengths of time. Two models can agree on every answer today and need very different changes to learn tomorrow's task.

## Repository layout

Each section starts with the question and the main lesson. The linked guides work through examples. The papers give the assumptions and proofs. Download the HTML guides and open them locally to use the interactive examples.

<!-- For every new note, give readers the question, a concrete example, the bottom line and the limits of the result before the technical details. Distinguish proofs from experimental observations. -->

| Folder | Title | Date | Quick links |
|---|---|---|---|
| [surface-memory/](surface-memory/README.md) | Rare spatial fluctuations and the lifetime of a surface-code memory | Dec 2026 | [PDF](surface-memory/surface-memory.pdf) · [1-page guide](surface-memory/illustrated-guide.pdf) · [HTML paper](surface-memory/paper.html) · [Reading guide](surface-memory/index.html) |
| [schmidt-partition-rank/](schmidt-partition-rank/README.md) | Schmidt spectra and approximate (2,2)-partition rank | Dec 2026 | [PDF](schmidt-partition-rank/schmidt-partition-rank.pdf) · [Reading guide](schmidt-partition-rank/index.html) · [Interactive toy](schmidt-partition-rank/toy-visual.html) · [Review checklist](schmidt-partition-rank/REVIEW.md) |
| [intelligence-density/](intelligence-density/INDEX.md) | Same predictions, different costs of learning | Dec 2026 | [5-page PDF](intelligence-density/sst/subspace-tuning.pdf) · [Worked example](intelligence-density/sst/README.md) · [Interactive guide](intelligence-density/sst/index.html) · [Experiments](intelligence-density/sst/cases/README.md) |

---

## 1. [Rare spatial fluctuations and the lifetime of a surface-code memory](surface-memory/README.md)

**How long will a quantum memory last?** Suppose each draw of a noise pattern has a one-in-a-million chance of producing dangerous conditions. One device draws once and keeps its pattern. A second device draws independently every round. Over a million rounds, their chances of encountering dangerous conditions are one in a million and about 63%, respectively. A single round looks the same in both devices. Predicting lifetime requires knowing how the noise changes over time.

* [Reading guide (HTML)](surface-memory/index.html)
* [Illustrated guide (1-page PDF)](surface-memory/illustrated-guide.pdf)
* [Full manuscript (17-page PDF)](surface-memory/surface-memory.pdf)
* [Offline HTML edition (MathML)](surface-memory/paper.html)
* [Standalone LaTeX source](surface-memory/surface-memory.tex)

Two quantum memories with the exact same one-round error law over the whole code can have exponentially different lifetimes ($\exp[\Theta(d)]$ for frozen rates vs. $\exp[\Theta(s_a(d))]$ for refreshed rates), for both syndrome-only and oracle decoders. Four stationary Gaussian environments agree exactly on any prescribed finite space-time window yet yield four distinct asymptotic `(one-round risk, lifetime)` laws.

```sh
cd surface-memory/source
python3 checks.py
python3 verify.py
python3 rectangle.py
```

---

## 2. [Schmidt spectra and approximate (2,2)-partition rank](schmidt-partition-rank/README.md)

**How many simple pieces does it take to approximate a quantum gate?** A standard calculation ranks the pieces by importance for each way of splitting the gate. For small budgets, those rankings predict how well a mixture of pieces will work. At a larger budget the arrangement matters. Two gates with identical rankings can require very different numbers of pieces for the same accuracy.

* [Reading guide (HTML)](schmidt-partition-rank/index.html)
* [Interactive toy visual (HTML)](schmidt-partition-rank/toy-visual.html)
* [Full manuscript (18-page PDF)](schmidt-partition-rank/schmidt-partition-rank.pdf)
* [LaTeX source](schmidt-partition-rank/source/schmidt.tex)
* [Technical review checklist](schmidt-partition-rank/REVIEW.md)

For a bipartite unitary gate on dimension-$D$ registers, pooling the three balanced Schmidt lists predicts the best mixed 3-cut approximation fidelity $F_r$ within error $\sqrt{3r/(D+1)} + 2r/D$ (so $r = o(D)$ is determined by the spectra alone, even with unbounded cancellation). Right at $r = \Theta(D)$, the lists break down: two families of gates with identical Schmidt spectra on all seven bipartitions require $\Theta(D)$ vs. $\Theta(D^2)$ mixed terms at any fixed $0 < f < 1$. Appendix E extends the spectral bracket to arbitrary nonuniform four-party states and proves a uniform exponential no-advantage theorem for fixed-gate tensor powers when the minimum cut entropy lies strictly below the minimum single-register entropy.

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

---

## 3. [Same predictions, different costs of learning](intelligence-density/sst/README.md)

**Can you teach a model a new rule without losing old answers?** We taught a small language model to send orders to bays A, B, C or D based on color. After one training run, it completed “The capital of Germany is” with **B**. Had it forgotten Berlin, or had it become too eager to answer with a bay code?

We compared ordinary training with **subspace tuning**, which limits how the model can change its weights. In one follow-up, both models routed all 128 test orders correctly. Ordinary training kept 8 of 19 old answers. Subspace tuning kept 18.

We then used six unrelated sentences to measure which answers each model had become more likely to give. We subtracted that average shift on every prompt. The ordinary model recovered **9 of 11 lost answers**, including Berlin. It still missed Tokyo. The gap shrank from ten answers to one, and both models still routed every order correctly. Each correction took 4,096 bytes to store.

**The experimental lesson.** Compare old answers at the same level of new learning. Then check how many errors a simple correction can reverse. A wrong first answer alone cannot tell us whether the model lost the underlying knowledge.

**The mathematical lesson.** Two small classifiers can agree on every input. When we restrict which weights they can change, one can need **99 times as much weight change** as the other to learn the same example. That factor comes from a [worked example with four inputs](intelligence-density/sst/README.md#why-two-equally-capable-models-can-learn-differently). The language model experiment measured answers retained.

[Five-page paper](intelligence-density/sst/subspace-tuning.pdf) · [Try the column swap](intelligence-density/sst/index.html) · [Qwen results](intelligence-density/sst/cases/README.md) · [Source and checks](intelligence-density/sst/source/README.md) · [All intelligence density notes](intelligence-density/INDEX.md)

```sh
cd intelligence-density/sst
python3 source/reach.py
python3 cases/summarize.py cases/results
```
