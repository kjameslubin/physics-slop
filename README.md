# physics-slop

Working drafts and notes in mathematical physics and quantum information. None of these drafts have been submitted or peer reviewed.

## Repository layout

Each note lives in its own folder with reader-facing files at the top level and reproducible sources and checks under `source/`.

| Folder | Title | Date | Quick links |
|---|---|---|---|
| [surface-memory/](surface-memory/README.md) | Rare spatial fluctuations and the lifetime of a surface-code memory | Dec 2026 | [PDF](surface-memory/surface-memory.pdf) · [1-page guide](surface-memory/illustrated-guide.pdf) · [HTML paper](surface-memory/paper.html) · [Reading guide](surface-memory/index.html) |
| [schmidt-partition-rank/](schmidt-partition-rank/README.md) | Schmidt spectra and approximate (2,2)-partition rank | Dec 2026 | [PDF](schmidt-partition-rank/schmidt-partition-rank.pdf) · [Reading guide](schmidt-partition-rank/index.html) · [Interactive toy](schmidt-partition-rank/toy-visual.html) · [Review checklist](schmidt-partition-rank/REVIEW.md) |

---

## 1. [Rare spatial fluctuations and the lifetime of a surface-code memory](surface-memory/README.md)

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
