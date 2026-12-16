# Schmidt spectra and approximate (2,2)-partition rank

Working draft, December 2026. The manuscript has not been submitted or peer reviewed.

How much can we compress a large table of numbers if we allow a small error? Suppose its first row is 2, 20, 200 and its second row is 3, 30, 300. We can make either row by multiplying the list (1, 10, 100) by a single number. In a much larger table, storing one multiplier per row and one value per column can save a great deal of space.

Some tables need a sum of several such products. If we can afford only a few, the singular values tell us exactly how well the best approximation will do. For example, if the largest two squared singular values account for 95% of their total, two products capture 95% of the table's squared length. The remaining 5% is the smallest possible squared error as a fraction of that total.

A gate acting on two quantum registers has two input labels and two output labels. We can group the four labels into a row pair and a column pair in three ways. Each choice gives its own list of singular values. After normalization, that list is the *Schmidt spectrum* for the split. We want to use a product from one arrangement, a second product from another, and so on. **Can we still predict the best accuracy from the lists alone?** The difficulty is that the lists give the sizes of the pieces but omit how pieces from different arrangements overlap.

## Summary

Consider approximating a four-register quantum state (such as a bipartite unitary gate of register dimension $D$) by a sum of at most $r$ product terms, where each term can use a different balanced split into two pairs and terms may cancel arbitrarily.

* **Theorem 1 (Spectral bracket):** For every bipartite unitary gate on dimension-$D$ registers and $k \in \{1,2,3\}$ balanced cuts, $P_r - (k-1)r/D \le F_r \le P_r + \sqrt{kr/(D+1)}$, where $P_r$ sums the $r$ largest pooled squared Schmidt coefficients. Below rank $r = o(D)$, the three Schmidt lists fix the optimal mixed fidelity up to vanishing error.
* **Theorem 2 & Corollary 3 (Sharp separation at $r = \Theta(D)$):** For every fixed $0 < f < 1$, there exist pairs of bipartite unitary gates with identical Schmidt spectra on all seven bipartitions, single-cut cost $\Theta(D^2)$ for both, and 3-cut mixed cost $\Theta(D)$ vs. $\Theta(D^2)$. Theorem 1 implies this onset scale and factor-$D$ ratio are optimal in order for any fixed fidelity margin.
* **Appendices A–D:** Two-cut separation ($O(D^{7/4})$ vs. $\Omega(D^2)$ via Rossman–Zhu ITCS 2026), two-qubit Cartan uniqueness no-go, exact $\lceil f 2^L \rceil$ 3-cut rank for a 2D Bell-pair grid, and linear-depth `SWAP` vs. Haar brick-wall circuits.
* **Appendix E (Theorems 5–6):** Extension to arbitrary nonuniform four-party states with unequal dimensions, filtered spectral bounds beating inverse purity, uniform exponential no-advantage for fixed-gate tensor powers when $b < s_*$, and an exact integer certificate ($\le 1/1024$ gain at $n = 10{,}000$) for partial SWAP on two 90/10 spins.

## Files

* [index.html](index.html) — Reading guide with definitions and short and extended explanations.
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
