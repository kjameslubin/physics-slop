# Does a common ancestor make specialists cheaper to combine?

**A common representation worked. A common ancestor was optional.** Separately trained neural transitions composed almost perfectly in this small world. A single joint model was at least as good for the first three skills. Adding a fourth operation to an existing model was cheaper when we retained the base and trained one new branch. The model grew.

[Final programs and predictions](programs.csv) · [Training and update costs](confirmation.json) · [Replay checks](audit.json)

## What the models learned

Each record holds eight switches. The sensor presents 16 real numbers, an orthogonal mixture of the switch values and products of neighboring values. At each step a network gets the current record and a control record. It predicts the next record. Each operator has 4,096 one-step training examples. The networks never train on multi-step programs.

| Operation | Rule used by the simulator |
|---|---|
| A | Rotate one place. The low control bit selects the direction. |
| B | Flip each switch selected by the control. |
| C | Swap adjacent pairs selected by the even control bits. |
| D | Reverse the switch order and then flip the selected switches. |

The program supplies the operation order and argument locations. A learned 16-number output goes directly into the next network. For scoring, find the nearest legal record. Every switch must match. Every true transition in each test is a held-out operator, state and control triple. Some control bits do nothing for A and C, so an unseen triple can implement a familiar effective action. Each combination of the eight switches was available in interface training. There is no search or language. The models do not have to infer which function to call.

**Example from mixed program 0.** The state starts at 19. The requested operations are A, B, D, D, A, C. The control records are 194, 201, 69, 247, 27, 13. The correct states in decimal are:

    19 → 137 → 64 → 71 → 21 → 42 → 37

All five new branches finished at 37. On mixed program 180, two of five branches predicted 118 where the correct answer was 126. One incorrect switch fails the whole program.

## First test — recombination without integration training

A parent network learns to read the switches from the sensor. Freeze its hidden code and use it as the common input and output representation. Train three separate 96-unit, two-hidden-layer networks. Each sees only one operation. For the independent comparison, rotate the parent families used for A, B and C across the five seeds. This uses exactly the same trained specialists in aggregate. It changes the representation at the boundaries. There are 2,400 programs repeated across those seeds.

| System | 1 step | 3 steps | 6 steps, primary | 12 steps |
|---|---:|---:|---:|---:|
| Common learned parent | 99.99% | 99.97% | 99.81% | 97.88% |
| Same random parent before training | 44.40% | 1.63% | 0.62% | 0.36% |
| Independent parents directly connected | 99.99% | 0.32% | 0.37% | 0.32% |
| Independent, affine map with 32 shared examples | 99.99% | 99.29% | 95.72% | 83.93% |
| Independent, affine map with 64 shared examples | 99.99% | 99.89% | 99.02% | 94.19% |
| Independent, convert to public state ID after each step | 99.99% | 99.97% | 99.95% | 99.90% |
| Separate networks using the common raw sensor | 100% | 100% | 100% | 100% |
| Single joint network, similar parameter count and compute | 100% | 100% | 100% | 99.95% |

At six steps the common parent used 57.47 billion training multiply-accumulates (MACs) and the comparable joint network used 58.22 billion. The shared random control was weak even on one step. The cleanest alignment comparison uses the identical specialists connected across families. Each affine map used the same set of corresponding records, with no example programs or answer labels. ID conversion uses the full finite 256-state dictionary and discretizes the output. That extra information and operation make it a separate condition.

In a diagnostic test I replaced the predicted state after three steps with another program's predicted state, then kept the original remaining controls. The resulting answer matched the simulator's counterfactual answer in 99.68% of cases. The intermediate signal mattered.

[Initial plan](plan.md) · [All arms and five seeds](scores.csv) · [Detailed metrics](results.json) · [Evaluation](evaluate.py)

## Second test — the price of a new operation

Start with the same 180-wide joint model for A, B and C. Append one new 96-wide network for D, or update the original network with old and new examples. Both use the original sensor representation. A third option retrains the four-operation model from scratch. Each mixed program contains D twice and all three old operations.

The first comparison used coarse checkpoints. A follow-up tried both learning rates for all methods, checked every 4,096 × 4 training examples and selected the least arithmetic that reached 99% old and 95% mixed accuracy on the development sets for every seed. Selection was saved and hashed before scoring 2,400 fresh old and 2,400 fresh mixed programs. All counts below are per model, averaged across five seeds.

| Selected update | Old | Mixed | Update GMAC | Total GMAC | Update CPU time | Parameters after |
|---|---:|---:|---:|---:|---:|---:|
| New specialist | 100.00% | 98.39% | 3.15 | 61.36 | 0.058 s | 55,988 |
| Continue joint, half old examples | 99.61% | 99.33% | 19.46 | 77.68 | 0.203 s | 42,136 |
| Rebuild from scratch | 99.68% | 99.86% | 46.71 | 104.93 | 0.492 s | 42,136 |

Both the branch and continued joint model saw 81,920 new-example presentations. The joint model replayed another 81,920 old examples. The branch changed zero old answers. Continued training changed 47 of 12,000 old answers. The mixed-program deficit for the branch was 0.94 percentage points. A 95% paired interval from resampling whole programs across the fixed seeds is 0.67 to 1.21 points. The rebuilt model missed 99% old accuracy on one test seed.

The branch used **6.19 times less update arithmetic** and took about **3.49 times less update time** than continued joint training. Including the initial three skills gives a **21.0% reduction in arithmetic**. The final system had **32.9% more parameters**. It needs an external operator selector.

An exploratory check reused the longer branch checkpoint from the first update experiment. On the same final mixed programs it reached **99.94%** at **5.03 GMAC**, or 3.87 times less update arithmetic than the selected replay model. This was checked after seeing final scores. A fresh, accuracy-matched comparison would be needed to use this as the main result.

One MAC is one multiply and accumulate in a dense matrix product. Costs include forward and backpropagation products. They exclude activation functions, optimization, generating labels, validation, lookup and routing. Times are short local training measurements. Total includes the first model even when discarded for a rebuild. The validation sweep itself used 1,166.08 GMAC and 12.87 training seconds across all methods and seeds, separate from the cost of running a chosen recipe. No comparison here establishes a general tenfold training gain.

[First update plan](addition-plan.md) · [Initial update results](new-summary.json) · [Confirmation plan](confirmation-plan.md) · [Validation curves](validation-curves.json) · [Selections](selected.json) · [Final test code](confirm.py)

## Verification and reproduction

The plans and selection hashes are local records. The independent simulator checked each transition and a second inference implementation reproduced 648,000 saved predictions. No confirmation transition occurred in training, development or either earlier test. The update development programs shared 408 transitions with steps 7–12 of the earlier three-skill experiment. They shared none with the update evaluation or final confirmation. All choices for the initial three-skill experiment preceded development of the fourth.

The saved run uses Python 3.14.6 and NumPy 2.4.1. To verify existing outputs, run the two commands below in this directory.

```sh
shasum -a 256 -c *.sha256
python3 -B audit.py
```

To retrain, run the following in a copy of this directory. Checkpoint archives contain timestamps. Regenerated files need not match original byte hashes.

```sh
python3 -B machine.py
python3 -B fit.py
python3 -B evaluate.py
python3 -B addition.py
python3 -B report.py
python3 -B confirm.py fit
python3 -B confirm.py test
python3 -B audit.py
```
