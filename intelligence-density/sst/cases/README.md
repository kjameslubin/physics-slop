# Experiment records for subspace tuning

[Experimental note](../EXPERIMENTS.md) · [Study overview](../README.md) · [Four-coordinate proof](FOUR.md) · [Dense networks](CONTROLLED.md) · [Initial plan](PLAN.md) · [Follow-up decisions](FOLLOWUP.md)

When we teach a model a new task, we change some of the same weights it uses for its old tasks. We could prevent every loss by freezing all the weights. We would also prevent learning. The practical question is whether we can identify **which changes are safe** before we start.

Subspace tuning (SST) makes a specific bet. A weight matrix amplifies certain patterns in its inputs more than others. Protect the strongest of these patterns and try to learn with what remains. If an old skill depends on a strong pattern and the new skill needs a weak one, this might work very well. Reverse their roles and the protection itself could become the obstacle.

We designed two tasks to test those extremes. We then chose a third task, a shipping rule, without using the model's internal structure to choose the rule. For each case we ask how well the model learned the new answers **and** how many old answers it kept. The third case is one example of what can happen when we don't know which patterns matter in advance.

**Why can't we tell from the original answers?** In the [four-input proof](FOUR.md), two classifiers make identical predictions with identical confidence on every input. They even have the same singular values and follow the same predictions throughout ordinary Adam training. Swapping two columns changes which input reaches the one adjustable weight under SST. One classifier can then learn a task on which the other cannot change a single answer.

## What we compare

Ordinary supervised fine-tuning (SFT) uses the update proposed by Adam, the training algorithm. SST projects that **proposed update** on both sides to protect the leading singular directions of each weight matrix. Both methods train on the new task alone. A protected fraction counts directions. It does not count individual weights.

We follow [Chavan et al., Section 2](https://arxiv.org/html/2610.22293v1#S2). Their [optimizer study](https://arxiv.org/html/2610.22293v1#A2.SS12) motivates checking a range of learning rates, including small ones for SFT. Their [main experiments](https://arxiv.org/html/2610.22293v1#S3) use 99% unless specified. We keep that setting separate from 90%.

## The three cases

| Case | What the model must do | Result |
|---|---|---|
| Favorable | Ignore a misleading old cue and amplify a useful signal in the free directions. | Both learn 100% of new labels. SST keeps 100% of old labels. SFT keeps 24.6%. |
| Unfavorable | Change a protected direction that the old task does not need. | SFT gets 100% on both. SST retains all old labels but stays at 0% on new ones. |
| Middle, chosen by judgment | Teach a pretrained Qwen a fictional shipping convention with no inspection of its singular vectors to design the task. | At the original target SFT gets 118/128 new orders and SST 90% gets 114/128. Both retain 18/19 original fact hits. A second mapping shows a retention advantage for SST 90% at high acquisition. |

The first two rows use the same **exploratory** width-320 network with a competing cue, over 12 paired draws. Both SST fractions give the reported outcomes. The first favorable design at width 128 actually tied on accuracy for SFT and SST 90%. SFT reduced confidence on old examples. We then added the competing cue and repeated the experiment on fresh seeds. The [dense-network results](CONTROLLED.md) include this original tie, the width-128 failure at 99%, random directions and basis refresh. The [four-coordinate proof](FOUR.md) gives a separate, exact explanation for how such a tradeoff can occur.

The middle case is one plausible low-complexity skill. Its two mappings share a task family, language model and retention probes. They cannot estimate the average effect of SST across tasks or models.

## A new convention for Qwen3-0.6B

An order gives an item, a color and a numeric ID. The answer is one token. In the original mapping a red item goes to bay A, green to B, blue to C, and yellow to D. For example, after “Order 713: blue mirror. Bay:” the desired completion is “ C”. Only the color matters. The [generator](orders.py) balances codes and four prompt formats in every batch. It holds out item names and IDs within each run. This tests applying a new convention to different fillers. The colors and formats recur.

We used the [same local Qwen checkpoint](https://huggingface.co/Qwen/Qwen3-0.6B/tree/c1899de289a04d12100db370d81485cdf75e47ca) and trained all 14 attention and feed-forward matrices in its last two transformer blocks. That gives 31,457,280 entries. We froze the rest, including normalization and the output head. We used raw prompts and scored the top token across all 151,936 logits. The base got 3 of 128 correct on either mapping. No filtering or punctuation targets were used.

* Give each method the same 576 training orders, 16 per step. Start each rate from the same initial weights with fresh Adam moments. Stop after one pass. Use constant rates, no weight decay, betas 0.9 and 0.999, and epsilon 1e-8. The methods have equal data, update counts and search budgets per variant. SST also pays for singular vectors and projections.
* Check every six steps. Select the checkpoint with the smallest change on six validation sentences among those that get at least 80% of 64 validation orders correct. If none qualifies, show the best attempt and flag it. [Tie rules](common.py) use validation outputs only. Save decisions before scoring the 128 test orders. Each SST fraction has its own row. We never select the best fraction as another competitor.
* Report new-order accuracy and negative log likelihood (NLL). For retention, count how many of the base model's 19 correct first-token predictions on 32 fact prompts stay correct. Also measure mean forward KL divergence from the base model on 147 positions in 12 prose sentences. NLL and KL use nats per token. Smaller is better. Prose KL measures change, which can include improvement. The [old tests](../examples.py) recur from the previous study. They never enter training or checkpoint selection.

### Original four-rate grid

| Method | Rate | Step | Validation orders / 64 | Test orders / 128 | New NLL | Facts kept / 19 | Prose KL |
|---|---:|---:|---:|---:|---:|---:|---:|
| SFT | 0.00001 | 36 | 61 | 118 | 0.825 | 18 | 0.067 |
| SST 90% | 0.0001 | 36 | 57 | 114 | 0.842 | 18 | 0.077 |
| SST 99% | 0.0005 | 36 | 48, missed | 92 | 1.037 | 10 | 0.471 |
| SST 99%, refreshed every 10 steps¹ | 0.0005 | 36 | 37, missed | 69 | 1.506 | 18 | 0.137 |

¹ This additional run used the same four rates after both mappings had been evaluated. We recomputed the singular vectors after steps 10, 20 and 30, keeping optimizer moments. [Fixed-basis measurements](results/qwen.csv) · [Refreshed measurements](results/r10/qwen.csv)

The small SFT rate worked well. Both SFT and SST 90% missed the same original fact, “Pacific”. The 99% runs fell short of the validation target. At step 36, one of four rates for each of SFT and SST 90% met both 80% validation accuracy and at most 0.25 nats of validation KL. Neither 99% variant met both at any of the four rates at step 36.

### Second mapping and wider grid, exploratory

We changed the random order seed, shifted each bay code by one letter cyclically and added three rates for every method. We also tried requiring all 64 validation orders correct. The [follow-up plan](FOLLOWUP.md) records which observations motivated these changes. The effects of the seed, mapping and grid cannot be separated from this comparison.

| Method | Validation target | Rate | Step | Validation orders / 64 | Test orders / 128 | New NLL | Facts kept / 19 | Prose KL |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| SFT | 80% or 100% | 0.00002 | 24 | 64 | 127 | 0.647 | 14 | 0.151 |
| SST 90% | 80% | 0.0001 | 36 | 58 | 115 | 0.919 | 18 | 0.072 |
| SST 90% | 100% | 0.0002 | 30 | 64 | 128 | 0.284 | 18 | 0.167 |
| SST 99% | 80% or 100% | 0.001 | 36 | 61, missed 100% | 125 | 0.314 | 10 | 1.002 |

**At the strict target, SST 90% kept four more old facts and got one more order right.** It took six more updates and changed prose predictions slightly more. At the same 36-step endpoint, the lowest rates that achieved perfect validation accuracy for SFT and SST 90% were 0.00002 and 0.0002. Each got 128/128 on test. They kept 14 and 18 old hits, respectively, with prose KL 0.200 and 0.183. The corresponding new NLL values were 0.020 and 0.048. At step 36 the joint validation criterion held at one of seven SFT rates, two of seven SST 90% rates and zero of seven SST 99% rates. [All second-mapping measurements](results/repeat/qwen.csv)

The 80% cutoff matters. The lowest SFT rate got 51/64 validation orders right, one short of qualifying. That endpoint got 101/128 test orders and kept 17 old hits. At the selected SFT checkpoint, three of the five lost facts became bay codes. Tokyo became A, cold became C, and Ag became A. The count measures a change in the model's first answer. It cannot determine whether a fact was erased. The raw test records include predictions and target IDs for [mapping one](results/test.json), [mapping two](results/repeat/test.json) and [refresh](results/r10/test.json).

![All Qwen test endpoints by rate after 36 steps. The top panels show orders correct and the bottom panels show old fact hits retained.](results/comparison.png)

## What to retain

1. **The strongest result is the exact representation swap.** An initial capability test and even the complete ordinary Adam prediction path miss information about how easily a protected model can learn. In this example the location of the needed input direction determines the outcome.
2. **The empirical question is retention at a stated level of learning.** On Qwen, small-rate SFT was competitive on the original mapping. SST 90% gives a useful retention example on the second. More protection sometimes required a much larger rate and produced more drift. This small study cannot establish how often these effects occur.
3. **The next useful test is prediction before training.** Can a measurement on a small batch forecast which tasks the protected directions block? The four-coordinate example gives two identical starting prediction functions on which such a diagnostic must disagree. A simple test is the fraction of the proposed change in task logits that remains after projection. A one-step estimate can fail when later layers or later updates find a different solution.

## Reproduce locally

Use the Python environment described in the [reproduction instructions](../EXPERIMENTS.md#reproduce). The included outputs require no model download. The training scripts read an existing local checkpoint, check the weight file hash and write temporary arrays outside the checkpoint.

* Run `python3 -B summarize.py` with the standard library to verify selections, reconstruct scores from individual outcomes where available and rebuild the CSV files. Run `python3 -B plot.py` with Matplotlib to rebuild the figure.
* Run `python3 -B four.py` for the exact example and `python3 -B check.py` for finite differences through two transformer blocks and the dense network. These scripts use NumPy and import Tokenizers through the shared experiment module. The [existing checks](../check_math.py) test causal attention, Adam and projection identities.
* Run `sh run.sh` from this directory to repeat the numerical experiments in a fresh directory named `rerun`. An optional positional argument selects a local snapshot directory. Set `PYTHON` for the interpreter and `OUT` for another new directory. Use `python3 -B plot.py rerun` for the figure. The [preparation](prepare.py), [training](routing.py) and [controlled experiments](limits.py) are separate. No trained checkpoint is distributed.

The scripts recompute 312 selections from 18,720 validation checks on the controlled networks and verify 222 validation checks on Qwen. They also check that fixed and refreshed SST 99% agree through their first validation point. This is an internal check. The two-block runs use a smaller model and narrower tasks than the paper's full-model evaluations.
