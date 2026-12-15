# physics-slop

Working drafts and notes in mathematical physics and quantum information. None of these drafts have been submitted or peer reviewed.

## Notes

### [Rare spatial fluctuations and the lifetime of a surface-code memory](surface-memory/README.md)

* [Reading guide (HTML)](surface-memory/index.html)
* [Illustrated guide (1-page PDF)](surface-memory/illustrated-guide.pdf)
* [Full manuscript (17-page PDF)](surface-memory/surface-memory.pdf)
* [Offline HTML edition (MathML)](surface-memory/paper.html)
* [Standalone LaTeX source](surface-memory/surface-memory.tex)

Two quantum memories with the exact same one-round error law over the whole code can have exponentially different lifetimes ($\exp[\Theta(d)]$ for frozen rates vs. $\exp[\Theta(s_a(d))]$ for refreshed rates), for both syndrome-only and oracle decoders. Four stationary Gaussian environments agree exactly on any prescribed finite space-time window yet yield four distinct asymptotic `(one-round risk, lifetime)` laws.

## Verify locally

All deterministic checks for `surface-memory` use only the Python 3.10+ standard library:

```sh
cd surface-memory/source
python3 checks.py
python3 verify.py
python3 rectangle.py
```
