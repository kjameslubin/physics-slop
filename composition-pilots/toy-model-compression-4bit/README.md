# Can the model learn with 4-bit weight values from the start?

**Yes, for this task and training method.** Both paths produced the same 29,232-byte file size. Across nine random starts, using 4-bit values throughout training scored 62.265% on the fifth story sample. Starting with three full-precision passes and switching for the final pass scored 62.200%. The two paths chose different next characters on 23.14% of predictions.

The model kept all 256 neurons. Four-bit indices selected 16 values for each of five weight arrays. Each run learned its own tables. Every pair had the same initial weights, four passes, batch order, optimizer settings, architecture and final encoding.

**The main limitation is training memory.** The network used the selected weight values in the forward and backward calculations. Adam still updated 32-bit copies. The arithmetic and optimizer state also used 32 bits. These results show that training can start with a restricted set of weight values. They leave open whether a learner restricted to the final file size can find those weights.

## What replicated

Each pool contains 262,144 predictions from 384 stories in the TinyStories validation split. The fourth and fifth pools exclude exact normalized matches to the training stories and every earlier pool.

| Pool and group | 4-bit from step one | 4-bit in final pass | Difference in points | Different top choices |
|---|---:|---:|---:|---:|
| Fourth, first 3 seeds | 62.430% | 62.636% | −0.206 | 23.47% |
| Fifth, first 3 seeds | 62.091% | 62.301% | −0.210 | 23.46% |
| Fifth, 6 new seeds | 62.351% | 62.149% | +0.202 | 22.99% |
| Fifth, all 9 seeds | 62.265% | 62.200% | +0.065 | 23.14% |

The first three seeds favored starting in full precision on average. One seed accounted for most of that advantage. All six new seeds favored 4-bit values throughout. The nine paired differences on the same fifth pool ranged from −0.715 to +0.444 points. The direction depended on initialization. The results give no reliable accuracy advantage to a full-precision start. They do not prove equivalence.

The first three seeds gave a paired story bootstrap interval of −0.295 to −0.117 points for the fourth pool. This interval describes variation across stories for those three trained pairs. The six new runs show why it cannot describe uncertainty across random starts. On the fifth pool, nine-seed mean log loss was 1.807 bits per character with 4-bit values throughout and 1.816 after the late switch. Lower is better.

## When the switch happened

The exploratory comparison below uses the fourth pool and the first three seeds only. The model refitted its 16-value tables during the first three passes whenever it was using 4-bit values. It held them fixed in pass four. The conversion-only control fitted them after all training.

| Full-precision passes | Passes with 4-bit values | Accuracy | Final bytes |
|---:|---:|---:|---:|
| 0 | 4 | 62.43% | 29,232 |
| 1 | 3 | 62.73% | 29,232 |
| 2 | 2 | 62.45% | 29,232 |
| 3 | 1 | 62.64% | 29,232 |
| 4, then convert | 0 | 62.09% | 29,232 |
| 4, keep full precision | 0 | 65.21% | 232,576 |

The one-pass start had the highest mean in this small set. Only the zero-pass and three-pass starts went into the replication. All models used the same number of dense operations. More frequent rounding and table fitting added work. These results give no evidence of equal training times.

## What changed when the 8-bit model disagreed?

I also compared the 8-bit model with its original 32-bit parent. The following counts pool the three original seeds. The gap is the difference between the two highest probabilities assigned by the parent.

| Original probability gap | Original test cases | Changed predictions | Change rate |
|---|---:|---:|---:|
| Below 1 point | 20,037 | 7,483 | 37.35% |
| 1 to under 5 points | 68,733 | 7,337 | 10.67% |
| 5 to under 10 points | 63,335 | 1,164 | 1.84% |
| 10 to under 25 points | 120,624 | 155 | 0.13% |
| 25 points or more | 513,703 | 0 | 0.00% |

The 8-bit model changed 16,139 choices. Of those, 15,390 went to the original second choice (95.36%), and 14,820 occurred with a lead below five points (91.83%). On the fourth sample those shares were 95.62% and 91.81%. One of 510,878 cases with a lead of at least 25 points changed in that sample.

For example, after ` likes to pr`, the parent gave **e** 32.29% and **o** 31.83%. The 8-bit version gave **e** 31.66% and **o** 32.35%. The observed character was **e**. This is original sample index 359, seed 17.

Two separate training runs also disagree without a change in precision. On the fourth pool, the three pairs of independent seeds using 4-bit values from the start disagreed on 25.82% of predictions on average. This is a useful reference for interpreting the 23.47% disagreement between training paths on that pool.

## Evidence

[Initial design](design.md) · [Replication rule](replication.md) · [Replay instructions and code](replay.md)

[All nine pairs](results/replication.csv) · [Timing of the switch](results/summary.csv) · [Per-seed scores](results/scores.csv) · [Fourth-pool comparisons](results/fourth-comparisons.csv) · [Between-seed comparisons](results/between-seeds.csv) · [8-bit probability gaps](results/margins.csv)
