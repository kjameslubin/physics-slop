# Rare spatial fluctuations and the lifetime of a surface-code memory

Working draft, December 2026. The manuscript has not been submitted or peer reviewed.

Imagine trying to keep a single qubit safe for the duration of a long calculation. You cannot simply read its value every few seconds to see if it has changed. A surface code stores the information across a grid of physical qubits. Repeated checks on neighboring qubits give clues about errors while leaving the stored state available for the calculation. The collection of clues in one round is called the *syndrome*. A *decoder* uses it to decide what to correct.

Why does the size of the grid matter? Several errors can leave the same clues as a different set of errors. If the two sets together form a path between the relevant opposite boundaries, choosing the wrong one can change the stored information. A larger grid makes that path longer. A disturbance that raises error rates across a whole region can make a long path much more likely than we would expect from isolated errors.

Now suppose we know exactly how often every pattern of errors occurs in a single round. Can we use those statistics to decide how big a grid we need for a million rounds? If some devices are unusually noisy from the start, the same few devices can account for most of the risk in every round. If noisy regions come and go, many more devices can have a bad round eventually. The paper asks how much this distinction changes the time for which we can trust the stored qubit.

## Summary

Two surface-code memories can share the exact same distribution of phase-flip errors on the entire code in one round and still have exponentially different lifetimes. Under a stationary Gaussian field of log dephasing rates with covariance decaying as distance$^{-a}$ and perfect syndrome measurements:

* One-round optimal logical error scales as $\exp[-\Theta(s_a(d))]$, where $s_a(d)$ is $d^a$ for $0 < a < 1$, $d/\log d$ for $a = 1$, and $d$ for $a > 1$.
* Log lifetime to a fixed net logical error scales as $\Theta(d)$ for frozen rates and $\Theta(s_a(d))$ when the rate history is jointly Gaussian with polynomial temporal covariance decay.
* Both laws hold for the optimal syndrome-only decoder and for an oracle that observes every rate map.
* Four stationary Gaussian environments match exactly on any prescribed $D \times D \times L$ space-time window and produce four distinct asymptotic risk and lifetime regimes.

## Files

* [index.html](index.html) — One-sentence, one-paragraph, and one-page reading guide.
* [illustrated-guide.pdf](illustrated-guide.pdf) — One-page visual overview.
* [surface-memory.pdf](surface-memory.pdf) — Complete 17-page manuscript.
* [paper.html](paper.html) — Self-contained offline HTML edition with native MathML.
* [surface-memory.tex](surface-memory.tex) — Standalone single-file LaTeX source.
* [source/](source/) — Modular LaTeX source (`main.tex`, `tree.tex`), figure and HTML builders, and deterministic check scripts.

## Deterministic checks

Run these scripts from `source/` with Python 3.10+ (standard library only):

```sh
cd source
python3 checks.py
python3 verify.py
python3 rectangle.py
```

Compare against the saved reference logs [source/checks.txt](source/checks.txt), [source/verification.txt](source/verification.txt), and [source/rectangle.txt](source/rectangle.txt). These scripts verify the covariance quadrature example, cutoff estimate, conditional parity identity, representative-tree packing, and complementary-chain duality on finite lattices.

## Rebuilding

Build the standalone PDF with [Tectonic](https://tectonic-typesetting.github.io/):

```sh
tectonic --untrusted surface-memory.tex
```

To regenerate the figure and check modular LaTeX cross-references from `source/`:

```sh
cd source
python3 make_figure.py
mkdir -p build
tectonic --untrusted --outfmt xdv --keep-intermediates --keep-logs -o build main.tex
```

To regenerate `paper.html`, save a local copy of KaTeX 0.16.22 as `source/build/katex.min.js` and run:

```sh
python3 reading.py build/main.aux build/katex.min.js
```

To regenerate `illustrated-guide.pdf` with ReportLab 4, supply a local folder containing `Georgia.ttf`, `Georgia Bold.ttf`, `Arial.ttf`, and `Arial Bold.ttf`:

```sh
python3 guide.py /path/to/fonts
```
