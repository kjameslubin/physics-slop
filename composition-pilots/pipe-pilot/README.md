# First test of an interchangeable learned component

Can a model publish one adapter and compose with partners it never saw during fitting? In this small world, yes. The sender and receiver must agree on reference examples or on the meaning of a message. This test supplies that agreement.

## Experiment

Keep A and C fixed. Replace B with one of three already-trained implementations of the same switch operation from [fork-pilot](../fork-pilot/README.md). Each of the three networks comes from a different seed. Rotate through five assignments. Use the same partners and the same inputs for every method within an assignment. Each endpoint fits its adapters locally on the same 64 reference records. The networks and the partner adapters never change when B is replaced. There is no training on composed programs. The script supplies the call order, initial state and controls. The interface is used only when the active specialist changes.

| B representation | Reference weights | Eight real scores | Eight decisions | Full dictionary |
|---|---:|---:|---:|---:|
| Learned | 94.11% | 92.86% | 99.98% | 99.82% |
| Raw sensor | 86.24% | 96.34% | 100% | 100% |
| Explicit bits | 98.37% | 98.45% | 100% | 100% |

Accuracy is exact final record after 12 operations on 4,096 fresh programs repeated over five assignments. All primitive input triples are held out from the corresponding specialist training. The same 256 possible states recur. This is a small exploratory check. The three representations share the same state semantics and network design. They are not independent real-world skill packages.

## What goes across a boundary

* **Reference weights.** With X the sender's reference matrix augmented by a constant column, send [state, 1] times the pseudoinverse of X. The receiver multiplies those 64 coefficients by its own reference matrix. This factors the old pairwise least-squares map. No model needs another model's weights. On the original shared representation run the factored version matched all 144,000 saved step predictions. It uses a wider message than the original 16-number representation.
* **Eight real scores.** Each sender uses linear regression to predict the eight signed switch values. The receiver fits its encoding from the eight values, their pairwise products and a constant. These scores are not calibrated probabilities.
* **Eight decisions.** Use the same regression and the same receiver but threshold each score at zero before transfer. This discards uncertainty. It is appropriate here because all eight switches have definite states. It uses extra semantic supervision relative to the reference method.
* **Full dictionary.** Decode to the nearest known record and send its ID. This uses all 256 possible records. This control differs from the prior snapped baseline because the old code also decoded between consecutive calls to the same specialist. That difference changed 24 of 144,000 old step predictions.

To reproduce, use Python with NumPy and run `python3 -B check.py` and `python3 -B fresh.py` from this directory. Keep the sibling fork-pilot files. [Original cases](scores.csv) · [Fresh cases](fresh.csv)
