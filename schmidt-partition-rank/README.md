# Schmidt spectra and approximate (2,2)-partition rank

Working draft, December 2026. The manuscript has not been submitted or peer reviewed.

## Summary

Consider approximating a four-register quantum state (such as a bipartite unitary gate of register dimension $D$) by a sum of at most $r$ product terms, where each term can use a different balanced split into two pairs and terms may cancel arbitrarily.

* **Theorem 1 (Spectral bracket):** For every bipartite unitary gate on dimension-$D$ registers and $k \in \{1,2,3\}$ balanced cuts, $P_r - (k-1)r/D \le F_r \le P_r + \sqrt{kr/(D+1)}$, where $P_r$ sums the $r$ largest pooled squared Schmidt coefficients. Below rank $r = o(D)$, the three Schmidt lists fix the optimal mixed fidelity up to vanishing error.
* **Theorem 2 & Corollary 3 (Sharp separation at $r = \Theta(D)$):** For every fixed $0 < f < 1$, there exist pairs of bipartite unitary gates with identical Schmidt spectra on all seven bipartitions, single-cut cost $\Theta(D^2)$ for both, and 3-cut mixed cost $\Theta(D)$ vs. $\Theta(D^2)$. Theorem 1 implies this onset scale and factor-$D$ ratio are optimal in order for any fixed fidelity margin.
* **Appendices A–D:** Two-cut separation ($O(D^{7/4})$ vs. $\Omega(D^2)$ via Rossman–Zhu ITCS 2026), two-qubit Cartan uniqueness no-go, exact $\lceil f 2^L \rceil$ 3-cut rank for a 2D Bell-pair grid, and linear-depth `SWAP` vs. Haar brick-wall circuits.
* **Appendix E (Theorems 5–6):** Extension to arbitrary nonuniform four-party states with unequal dimensions, filtered spectral bounds beating inverse purity, uniform exponential no-advantage for fixed-gate tensor powers when $b < s_*$, and an exact integer certificate ($\le 1/1024$ gain at $n = 10{,}000$) for partial SWAP on two 90/10 spins.

## Files

* [index.html](index.html) — Plain-language reading guide with remedial definitions (1 sentence, 1 paragraph, 1 page).
* [toy-visual.html](toy-visual.html) — Self-contained interactive visual of the wiring, three cuts, 2-slot switch trick, and Theorem 1 threshold.
* [schmidt-partition-rank.pdf](schmidt-partition-rank.pdf) — Complete 18-page manuscript.
* [REVIEW.md](REVIEW.md) — Concise technical review checklist and revision record.
* [source/](source/) — LaTeX source (`schmidt.tex`), vector diagrams (`cuts.pdf`, `swapping.pdf`, `figures.py`), and seven numerical verification scripts with reference logs.

## Verification

Run all seven deterministic scripts from `source/` with Python 3.10+ and NumPy (with assertions enabled):

```sh
cd source
python3 pooled.py
python3 block_check.py
python3 separation.py
python3 check.py
python3 verify_extension.py
python3 probe.py
python3 exchange.py
```

Reference outputs are saved alongside each script as `.txt` files.

## Rebuilding

Build the PDF from `source/` with [Tectonic](https://tectonic-typesetting.github.io/):

```sh
cd source
tectonic --untrusted schmidt.tex
```

To regenerate `cuts.pdf` and `swapping.pdf` (requires ReportLab 4):

```sh
cd source
python3 figures.py
```
