# Three trainable layers in dense coordinates

[Summary](README.md) · [Exact four-coordinate example](FOUR.md) · [Implementation](limits.py) · [Test means](results/controlled.csv) · [All rates at step 60 on validation data](results/fixed_step.csv)

The two tasks start with exactly the same new logits on paired examples. Both have a solution that preserves the old task. We deliberately arrange whether a fixed protected space permits this solution. These experiments test the mechanism in a network with dense weights. The proof for ordinary Adam in the separate four-coordinate example does not extend to this network.

## Construction

Draw four independent orthogonal frames $Q_0,\ldots,Q_3$ from Gaussian matrices by QR with positive diagonal in the triangular factor. The three trainable matrices are $W_i=Q_i\,\mathrm{diag}(s)\,Q_{i-1}^T$ for $i=1,2,3$. The entries of $s$ decrease linearly from 1.2 to 0.8. All layers are linear. A fixed readout multiplies each relevant final coordinate by $5/s_j^3$ and sums the channels for each of four classes.

Each channel consists of four columns of the current frame. Use columns 1–4 for $A$, 5–8 for $B$, the last four for $C$, and, in the follow-up, 9–12 for $D$. Write $Az$ for the embedding of a four-vector into that channel. Choose balanced class $y$ and $z=e_y-\mathbf{1}/4+\xi$ with independent uniform jitter between −0.16 and 0.16 in each coordinate.

| Input | Initial logits | Joint solution |
|---|---|---|
| Old, $Az$ | $5z$ | Keep $A$ fixed |
| Old with competing cue, $Az+0.6Dd$ | $5(z+0.6d)$ | Keep $A,D$ fixed |
| Favorable, $-4Az+Cz$ | $-15z$ | Multiply the first layer's gain on $C$ by 5 |
| Unfavorable, $-3Bz$ | $-15z$ | Multiply the first layer's gain on $B$ by −1/3 |

The competing cue is $d=e_{i\bmod 4}-\mathbf{1}/4$ for zero-based row $i$. The class order is randomly shuffled independently of this index. With the competing cue, the initial correct logit exceeds every rival by at least $5(1-0.32-0.6)=0.4$. We added this test after seeing that SFT weakened the old classifier without changing its top predictions. The extra channel also participates in the readout during training. The new inputs contain no signal in that channel.

Fixed SST updates annihilate every protected right singular vector. Since each layer passes its initial leading directions directly into the next layer's protected inputs, **all old logits stay fixed** by induction. The same proof freezes every unfavorable logit. Adam may propose a change elsewhere, but none of these inputs can see it. The favorable solution is allowed if all four $C$ coordinates are free. We verify its projection in code. The proof only covers the fixed basis. A refreshed basis can move.

## Measurements

Use the [original protocol](PLAN.md) for the first two rows below. The other four follow the [exploratory protocol](FOLLOWUP.md). Each entry is **new / old** test accuracy in percent, averaged over 12 paired draws with 1,024 independent test items for each task per draw, balanced by class. Choose each checkpoint on validation data. The random control projects onto fixed independent random spaces of the same dimensions as 90% SST. Refresh recomputes the singular vectors after each ten steps.

| Design | New input | SFT | SST 90% | SST 99% | Refresh 90% | Random 90% |
|---|---|---:|---:|---:|---:|---:|
| Width 128 | Favorable | 100 / 100 | 100 / 100 | 50 / 100 | 100 / 100 | 94.7 / 33.8 |
| Width 128 | Unfavorable | 98.4 / 100 | 0 / 100 | 0 / 100 | 0 / 100 | 93.2 / 100 |
| Width 128, cue | Favorable | 100 / 24.6 | 100 / 100 | 50 / 100 | 100 / 100 | 96.2 / 24.6 |
| Width 128, cue | Unfavorable | 100 / 100 | 0 / 100 | 0 / 100 | 0 / 100 | 92.9 / 85.1 |
| Width 320, cue | Favorable | 100 / 24.6 | 100 / 100 | 100 / 100 | — | — |
| Width 320, cue | Unfavorable | 100 / 100 | 0 / 100 | 0 / 100 | — | — |

* The original favorable result was an accuracy tie at 90% protection. Mean old log loss was 0.927 for SFT and 0.024 for SST. Mean forward KL was 0.807 and effectively zero. With the cue at width 128, SFT kept 22.8–25.6% across draws. No SFT validation checkpoint among the five rates and 12 checks per rate reached both 80% new and 95% old in any draw with the competing cue on the favorable task. This is a finite search result.
* At width 128, 99% protection leaves two free singular directions. Two of the four class coordinates of $C$ are protected. At width 320 it leaves four. Increasing width also changes the parameter count and optimization. The explicit joint solution isolates a sufficient condition. The observed 50% is not an upper bound on every learner.
* Old KL values below $10^{-10}$ in fixed SST are numerical roundoff. The original selection rule compares raw KL before applying the loss tie-break. The particular selected step can therefore depend on numerical precision. The exact old-logit invariant is independent of that choice.

Each rate gets 60 updates with 64 examples per step. The validation rule compares five rates and checks every five steps. The two width-128 experiments use distinct seeds. The width-320 run reuses the follow-up seed numbers, with different matrix dimensions and random draws. Full records are in [initial](results/limits.json), [competing cue](results/cue.json) and [width 320](results/wide.json).
