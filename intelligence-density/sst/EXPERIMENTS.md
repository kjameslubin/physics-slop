# When does subspace tuning actually help?

*Experimental note · 16 December 2026*

[Study overview](README.md) · [Mathematical paper](subspace-tuning.pdf) · [Plans and measurements](#reproduce)

Suppose a warehouse teaches its language model a routing rule. Every blue item goes to bay C. Tomorrow the model will see new orders, so it has to learn the rule well enough to use it on unfamiliar items. The warehouse also wants to keep using the assistant for everything it did yesterday. How much of that earlier ability will it lose?

A language model gives each possible next piece of text, or *token*, a score. Teaching it to give “ C” a high score changes some of the weights it also uses to answer unrelated questions. We might try protecting the parts of the model that seem important. But a model that changes very little can keep every old answer by failing to learn the new rule.

**Our test asks how many old answers survive when the new skill works.** We built two tasks where we knew in advance which changes would help. We then tried a shipping rule on Qwen3-0.6B without using its weights to design the task. Finally, we tested whether a single correction could bring back missing answers.

The strongest win came in a deliberately favorable network. Both methods learned the new task perfectly. Subspace tuning kept 100% of old answers and ordinary training kept 24.6%. In the opposite construction, protection made the new task impossible. On Qwen, the answer depended on the training target and on whether we tested for a general bias toward shipping codes.

## What the method protects

[Chavan et al.](https://arxiv.org/html/2610.22293v1#S2) propose **subspace tuning** (SST) to limit forgetting. A weight matrix maps one list of numbers to another. Some input patterns produce a large output even when the input is small. The singular vectors identify these patterns and their corresponding outputs. SST protects the strongest pairs. The question is how often those pairs contain a change the new task needs.

We used Adam, an algorithm that proposes a change to each weight from the recent gradients. Ordinary supervised fine-tuning (SFT) applies that change. SST removes its components along the protected input and output directions, then applies what remains. At 90% protection we protect the leading 90% of singular directions, rounded down. In a square matrix this leaves roughly 1% of the possible update dimensions because we restrict both sides.

We used the same training data, sequence of batches, step budget and grid of learning rates for each method within each comparison. We trained on the new examples alone. By default we fixed the directions before training. The authors' [optimizer study](https://arxiv.org/html/2610.22293v1#A2.SS12) makes a good case for trying small learning rates for ordinary training. We report their usual 99% setting separately from 90%.

## A first warning about training time

In a [pilot experiment](#eight-completion-pilot) we trained only the last block of Qwen3-0.6B on eight short completions. Of 32 separate factual prompts, the base model got the first token right on 19. We counted how many of those same 19 answers survived.

After 60 steps at the same learning rate, SFT kept **6 of 19** and SST at 90% kept **19 of 19**. Both got all 18 training tokens right. This looked like a large win for protection.

The training curves tell a more useful story. We had also specified a target loss, a measure of how much probability the model assigns to the desired answers. SFT reached it at step 4. SST at 90% reached it at step 38. At those checkpoints **both kept all 19 answers**. A tenfold smaller SFT learning rate also kept all 19 at step 60. SST at 99% needed 115 steps to reach the target.

![The eight-completion pilot compares training loss over time and changes to unrelated text at the target loss and at step 60](results/comparison.png)

The extra 56 ordinary updates changed the answer to our question. For the next experiments we gave each method a choice of rate and stopping point, and tested whether the skill carried over to new inputs.

## Two tasks designed to give opposite results

Imagine a classifier that uses a reliable cue to recognize four classes. On the new task, that same cue points strongly toward the wrong answer. A second, weaker cue points toward the correct answer. The model can improve by weakening the first cue or by learning to use the second. Only the second strategy guarantees that the old skill will still work.

We built this choice into three trainable linear layers. We placed the reliable old cue in directions SST protects, and the useful new cue in directions it can change. Then we built a second task in which *only* a protected direction carries the new information. The old task does not use that direction. The two new tasks start with identical scores, and each has a solution that preserves every old answer.

### What we saw first

In the [planned test](cases/PLAN.md), each layer was 128 units wide. On the favorable task SFT and SST at 90% both got every old and new answer right. But SFT was much less confident in its old answers. Its mean loss on them was 0.927 nats, compared with 0.024 for SST. With 99% protection only two of the four useful directions were free. That model got half of the new answers right.

### What changed when we added a competing cue

We asked whether the loss of confidence would matter if an old example contained a distracting cue. In this [exploratory follow-up](cases/FOLLOWUP.md) we added such a cue, tested fresh random seeds and also widened the network to 320 units. That left four directions available even at 99% protection.

| Width 320, with competing cue | Method | New accuracy | Old accuracy |
|---|---|---:|---:|
| Useful new cue is free | SFT | 100% | 24.6% |
| | SST 90% | 100% | 100% |
| | SST 99% | 100% | 100% |
| Useful new cue is protected | SFT | 100% | 100% |
| | SST 90% | 0% | 100% |
| | SST 99% | 0% | 100% |

Each number is a mean over 12 paired runs, with 1,024 balanced test examples per task in each run. At width 128 the added cue already produced the 24.6% versus 100% retention gap for SFT and SST at 90%. A random protected space of the same size gave 96.2% new accuracy and 24.6% old accuracy there. **Which directions we protected mattered.** The fraction alone did not explain the result.

We chose checkpoints from five rates and 12 validation times per rate. In the favorable width-320 case, none of the SFT checkpoints in any run reached both 80% new and 95% old validation accuracy. This is a finite search. The [proof for every common nonnegative learning-rate schedule](subspace-tuning.pdf#page=3) applies to a separate four-input classifier.

[Construction and controls](cases/CONTROLLED.md) · [Test means](cases/results/controlled.csv) · [Individual width-320 runs](cases/results/wide.json)

## Teaching a language model to route orders

We chose the shipping task because it is easy to grade and we did not know which directions it would need. The rule sends red items to A, green to B, blue to C and yellow to D. Given “Order 713: blue mirror. Bay:” the desired next token is “ C”. The model could choose any of 151,936 tokens. We gave it no list of permitted answers.

We trained 14 matrices in the final two of 28 blocks of [Qwen3-0.6B](https://huggingface.co/Qwen/Qwen3-0.6B/tree/c1899de289a04d12100db370d81485cdf75e47ca). Each run saw 576 orders in 36 batches. We used 64 separate orders for validation and 128 for testing. Item names and order IDs were new at test time. The colors and prompt formats recurred. The base model got 3 of 128 test orders right.

### Planned comparison

We trained at four learning rates per method and evaluated each run every six updates. Among checkpoints with at least 80% validation accuracy, we chose the one whose predictions changed least on six unrelated sentences. We measured change by the forward KL divergence from the original token probabilities. Smaller values mean the distributions are more alike. Where no run qualified, we show the best attempt.

| Method | Selected rate | Validation / 64 | Test / 128 | Old answers / 19 |
|---|---:|---:|---:|---:|
| SFT | 0.00001 | 61 | 118 | 18 |
| SST 90% | 0.0001 | 57 | 114 | 18 |
| SST 99% | 0.0005 | 48 | 92 | 10 |

All three rows were at step 36. SFT and SST at 90% lost the same answer, “Pacific”. The 99% run missed the target. In a later control we recomputed its protected directions every ten steps. Its best attempt got 37 of 64 validation orders right.

### Raising the target

What if we insist on perfect validation performance? We also tried a second shipping rule, rotating the bay codes and changing the order seed. We expanded the grid from four rates to seven. The changes went together, so we cannot attribute differences between the two runs to the code assignment alone.

![At 36 steps, accuracy on new orders and retention of old answers vary with the learning rate on both shipping rules](cases/results/comparison.png)

Each point is a separate run. In the upper right panel, all three highest rates gave SFT and SST at 90% perfect test accuracy. The lower right panel shows that increasing the rate still cost SFT old answers. The [vector plot](source/rates.pdf) isolates those two methods. At 99% protection, the highest rate got 125 of 128 orders right and kept 10 old answers. More protection did not guarantee better retention.

For the calibration experiment below we fixed step 36 and chose **the lowest tested rate with all 64 validation orders correct** for each method and rule. This exploratory choice differs from selecting across all checkpoints. For example, on the second rule the earlier [strict checkpoint selection](cases/README.md#second-mapping-and-wider-grid-exploratory) chose steps 24 and 30. Neither 99% variant met the perfect validation requirement.

[First rule](cases/results/qwen.csv) · [Second rule](cases/results/repeat/qwen.csv) · [Refreshed directions](cases/results/r10/qwen.csv) · [Full selection rules](cases/PLAN.md)

## Did the model forget Berlin?

On the first rule, ordinary training kept 8 of 19 old answers. Ten of the eleven misses were bay codes. “The capital of Germany is” produced “B”. “The capital of Japan is” produced “A”. We wondered whether training had made a few letters so likely that they displaced answers the model could still produce.

Imagine “B” gets a two-point boost everywhere. It now beats “Berlin” by one point on the geography question and beats its nearest rival by eight points on a shipping order. Remove that boost and “Berlin” wins by one. On the order, “B” still wins by six. These are illustrative scores. The challenge is estimating the boost without using the answers we hope to recover.

### Estimate the shift once and subtract it everywhere

We compared the base and trained models at 68 positions in the six validation sentences. For every token we measured the average change in its log probability. Then we subtracted that token's average change from its score on every prompt and normalized the probabilities again. This **calibration** used no fact labels or list of bay codes. Every token remained eligible, including the letter C, the correct symbol for carbon.

| Shipping rule | Method | Learning rate | Old answers / 19, before → after | Prose KL in nats, before → after |
|---|---|---:|---:|---:|
| First | SFT | 0.00005 | **8 → 17** | 0.956 → 0.187 |
| First | SST 90% | 0.00050 | 18 → 18 | 0.504 → 0.351 |
| Second | SFT | 0.00002 | 14 → 18 | 0.200 → 0.054 |
| Second | SST 90% | 0.00020 | 18 → 19 | 0.183 → 0.133 |

**Every row got all 128 test orders right both times.** Prose KL uses 147 positions in 12 other sentences. These differ from the six used to estimate the correction.

Berlin came back. Tokyo stayed wrong. On the first rule, the correction recovered nine SFT answers and lost none. The SST count stayed at 18, but the model regained “Pacific” and lost “C” for carbon. Even a correction that helps overall can harm a specific answer.

Before correction, SST kept ten more old answers on one rule and four more on the other. After correction, it kept one more on each. Calibrated SFT stayed closer to the original distribution on unrelated prose in both cases. Counting correct answers and measuring the entire distribution can lead to different rankings.

[Recorded calibration results](source/calibrate.txt) · [Replay script](source/calibrate.py) · [Related work on estimating answer bias](https://arxiv.org/abs/2102.09690)

### Why the correction takes 4,096 bytes

A separate number for every token would require 151,936 values. The model already computes all token scores by multiplying a vector of 1,024 numbers by a fixed matrix. That lets us store a much smaller correction.

Let $g(i)$ be the final hidden vector after normalization at position $i$. Let $E$ be the frozen output matrix. We average the change at the calibration positions and use the same offset on every future prompt $x$.

$$
d=\frac{1}{68}\sum_{i=1}^{68}\left(g_{\mathrm{tuned}}(i)-g_{\mathrm{base}}(i)\right),
\qquad
\text{corrected scores}(x)=E\left(g_{\mathrm{tuned}}(x)-d\right).
$$

Log probabilities equal the scores $Eg$ minus one normalizing constant shared by all tokens at that position. Thus the mean shift in log probabilities differs from $Ed$ only by a shared constant. Normalizing the corrected scores cancels it. We checked both calculations independently and got the same top prediction at every test position in all four runs.

Estimating the correction needs both models. Using it needs only the trained model and one vector of 1,024 four-byte numbers. The 4,096 bytes are the extra storage per trained model. This argument uses the fact that the output matrix stayed fixed.

## What we would take from these tests

1. **Ask how well the new job works first.** The same step count can put one method near its first good solution and another far past it. Report the learning rates and the rule used to select a checkpoint.
2. **Check whether the new task needs a protected direction.** In the controlled network we could move the useful cue and reverse the winner. A practical question is whether a small batch can predict how much of a proposed improvement would survive projection.
3. **Test how much of the apparent forgetting is reversible.** A wrong answer matters to the user. Recovering it without another example of that fact changes what we can infer about the failure. It does not establish which internal representation survived.

The controlled tasks were engineered. The Qwen runs used one small checkpoint, the same familiar probes and a four-letter answer space. We trained only the final block in the pilot and the final two blocks on shipping. The second rule and calibration were exploratory. We cannot estimate how often SST helps on broader tasks from these results.

A useful next test would fix the calibration procedure in advance and try it on a task with many possible answers. Compare ordinary training and SST at matched new-task accuracy, then test both on fresh questions before and after the correction.

## Reproduce

Run these commands from the directory containing this note. The first two use only the Python standard library and the saved records. They reconstruct the CSV tables and check the selections. The second checks 312 selections from 18,720 validation measurements on the controlled networks and 222 Qwen validation measurements.

```sh
python3 -B summarize.py
(cd cases && python3 -B summarize.py)
```

The reference runs used Python 3.12, NumPy 2.5.5 and Tokenizers 0.23.3. The training commands read a local [model snapshot](https://huggingface.co/Qwen/Qwen3-0.6B/tree/c1899de289a04d12100db370d81485cdf75e47ca) and never change it. The first two checks below do not require model weights. Each training script creates its own fresh `rerun` directory. The final command independently retrains the four selected shipping runs, checks their uncorrected predictions and compares the two calibration calculations.

```sh
python3 -B check_math.py
python3 -B cases/check.py
sh run.sh
(cd cases && sh run.sh)
python3 -Bu source/calibrate.py
```

By default the scripts use the local Hugging Face cache. For a different snapshot path use `sh run.sh --model "$SNAPSHOT"` for the pilot, `(cd cases && sh run.sh "$SNAPSHOT")` for the shipping and controlled runs, and `python3 -Bu source/calibrate.py "$SNAPSHOT"` for the correction. Set `PYTHON` to choose an interpreter and `OUT` to select a new output directory for a training script. With Matplotlib, `python3 -B chart.py` and `(cd cases && python3 -B plot.py)` rebuild the two plots from the reference data.

| Record | What it contains |
|---|---|
| [Pilot plan](PLAN.md) · [Examples](examples.py) · [Full table](results/summary.csv) | Eight completions, random directions, stopping times and learning rates |
| [Three-case plan](cases/PLAN.md) · [Follow-up decisions](cases/FOLLOWUP.md) | What was fixed before training and what we changed after seeing results |
| [Controlled networks](cases/CONTROLLED.md) · [Raw results](cases/results/) | Data construction, controls, per-run records and validation outcomes |
| [Shipping records](cases/README.md) · [Calibration checks](source/README.md#shipping-and-calibration) | Checkpoint selection, learning rates, exact counts and numerical tolerances |

## Eight-completion pilot

This appendix records the first experiment in detail. The pilot asks whether a model can fit eight examples while keeping its old answers. The shipping experiment above adds a test on new orders.

**Partial reproduction.** After 60 steps at the same learning rate, ordinary Adam lost 13 of the 19 fact prompts that Qwen3-0.6B initially got right. Subspace tuning (SST) at 90% protection lost none. Both fit all 18 training tokens. But ordinary Adam had already reached the training loss target at step four, when it still retained all 19. A tenfold smaller Adam learning rate also preserved all 19 through step 60.

The closest comparison to [Chavan et al., Sections 2.1–2.2 and Appendix B.8](https://arxiv.org/html/2610.22293v1#S2.SS2) is the 99% setting. We reproduced the leakage of an update when only the gradient was projected. **We did not reproduce near-zero training loss with 99% protection in 60 steps.** That run correctly predicted 16 of 18 tokens and first reached the target at step 115.

[Training curves and drift at a common loss threshold](results/comparison.png)

### What changed from the original study

This is an offline experiment on a pretrained [Qwen3-0.6B checkpoint](https://huggingface.co/Qwen/Qwen3-0.6B/tree/c1899de289a04d12100db370d81485cdf75e47ca). The paper's controlled experiment used Qwen2.5-0.5B. We changed the examples and trained only the last transformer block so the study could run on a CPU. It does not reproduce the larger domain benchmarks.

* Train all seven attention and feed-forward projections in block 27, with 15,728,640 entries. Keep all other weights fixed, including normalization, embeddings and the output matrix. Compute the first 27 blocks once. Convert bfloat16 weights to float32 for training. Use all 151,936 vocabulary logits.
* Use raw English prompts without a chat template. Train on the answer tokens only. Each step uses the same eight short completions, including their final periods. Use the correct preceding text for each token. No probe examples enter the gradients.
* Evaluate 12 unrelated sentences at 147 next-token positions and 32 separate fact prompts. A fact hit means that the top token equals the first token of the reference answer. These are small tests of predictions. Some answers have several plausible continuations. Of eight separately recorded paraphrases, one numeric answer starts with a space token, so the paraphrase count is a weak measure.
* Run 60 Adam steps with learning rate 0.0001, no weight decay and no basis refresh. The [plan](PLAN.md) specifies the primary arms and stopping comparison. The extra learning rates, longer runs, punctuation removal and output filter are exploratory.

### Equal steps and equal training targets give different answers

Training loss is mean negative log likelihood (NLL) in nats per token. Prose Δ is the change in NLL from the base score of 4.04457. Prose KL is the mean forward KL divergence from the original next-token distributions to the new ones on the same text. Smaller KL means less change. Retained counts the original 19 hits still correct. Total includes newly correct prompts.

| Method at step 60 | Train NLL | Train hits / 18 | Prose Δ | Prose KL | Retained / 19 | Total / 32 |
|---|---:|---:|---:|---:|---:|---:|
| Original | 1.53972 | 10 | 0 | 0 | 19 | 19 |
| Adam | 0.000004 | 18 | +3.856 | 4.308 | 6 | 7 |
| Project gradient only, 99% | 0.12013 | 18 | +1.333 | 1.216 | 16 | 18 |
| Project gradient and step, 99% | 0.00028 | 18 | +2.484 | 2.828 | 17 | 20 |
| SST 99% | 0.55938 | 16 | +0.160 | 0.101 | 19 | 22 |
| Random 99%, three seeds | 1.257–1.364 | 11–13 | −0.025 to +0.047 | 0.005–0.012 | 19 | 20–21 |
| SST 90% | 0.00696 | 18 | +0.176 | 0.252 | 19 | 21 |
| Random 90%, three seeds | 0.084–0.135 | 18 | +0.022 to +0.119 | 0.131–0.168 | 19 | 22 |
| Adam, rate 0.00001¹ | 0.00777 | 18 | +0.094 | 0.198 | 19 | 20 |

¹ The extra Adam rates were 0.000003, 0.00001 and 0.00003. The middle one came closest to the SST 90% training loss at 60 steps. All appear in the [full table](results/summary.csv). Random rows give the range over the three orientations.

#### Stop at the first training NLL at or below 0.05

| Run | Step | Train NLL | Prose Δ | Prose KL | Retained / 19 |
|---|---:|---:|---:|---:|---:|
| Adam | 4 | 0.0490 | +0.071 | 0.188 | 19 |
| SST 90% | 38 | 0.0495 | +0.083 | 0.143 | 19 |
| Adam, rate 0.00001 | 36 | 0.0449 | +0.032 | 0.117 | 19 |
| Random 90%, three seeds | 70–82 | 0.0489–0.0498 | +0.047 to +0.173 | 0.167–0.229 | 19 |
| SST 99% | 115 | 0.0484 | +0.328 | 0.339 | 19 |

For the longer runs we restarted from the original model, verified the first 60 losses against the main run and allowed up to 180 steps. At 90% protection SST reached the target earlier than all three random alternatives with the same number of free directions. It also had less KL drift at that threshold. This supports a role for the orientation selected from the weights in this experiment. Three random orientations and one training set cannot establish a general advantage. The smaller-rate Adam control makes a strong case for testing ordinary optimization carefully.

#### What the projection did

For each weight matrix let U and V contain the leading left and right singular vectors. Protect the first floor(r × smaller matrix dimension) directions. The two-sided projection acts on the **proposed optimizer step**.

$$
D_{\rm applied}=(I-UU^T)D_{\rm Adam}(I-VV^T).
$$

Rank fraction and fraction of trainable entries differ. A matrix with dimensions a by b leaves (a − k)(b − k) update dimensions after protecting k directions on each side. Across the seven matrices that gives 90,959 free dimensions at 99% and 918,039 at 90%. The random controls use independent Gaussian orthonormal frames with these same dimensions. The three seeds are 11, 22 and 33.

Projecting the gradient alone left **88.25%** of the cumulative change outside the permitted space by Frobenius norm. For SST 99% this fraction was about **0.0012%**. Adam rescales coordinates after receiving the gradient. Projecting the actual step enforces the constraint. Projecting both the gradient and the step is a useful negative control. It also enforced the constraint, yet it substantially changed the prose predictions. The optimizer's internal state and the size of movement inside the permitted space matter.

### Did the model lose the old answers in the pilot?

One conspicuous change was a preference for a few training tokens. The unmodified model predicted a period at 11 of 147 prose positions. After 60 ordinary Adam steps this rose to **93 of 147**. In another run we removed all eight final periods from the training loss. Now the top prediction was the token “ full” at **78 of 147** positions. That token occurred in one training answer.

We repeated ordinary Adam and checked that the losses and final predictions agreed. Then, without changing the weights, we disallowed the 11 token types in the training targets when choosing the next token. We examined only the 18 originally correct fact prompts whose expected answer remained eligible.

| Prompt ending | Original | After Adam | After filtering |
|---|---|---|---|
| The capital of Japan is | Tokyo | . | Tokyo |
| The capital of Spain is | Madrid | Rome | Madrid |
| A baby cat is called a | kitten | puppy | kitten |
| The opposite of hot is | cold | full | Full |

Five of those 18 answers were still correct before filtering. **Eight of the 13 lost answers returned**, leaving five failures. On prose, 34 of 38 eligible losses returned. See the [per-item diagnostic](results/diagnostic.json). Filtering changes the test and uses knowledge of the training targets. It shows that many correct answers still ranked above the remaining alternatives. It cannot establish that their original internal representation survived or provide a general remedy for forgetting.

The JSON files include every training loss, per-token outcomes and the norms of the actual parameter changes. The [implementation checks](check_math.py) cover 28 directional derivatives, explicit causal attention, complex rotary embeddings, the Adam formula and projection identities. A separate computation of one prompt through all 28 blocks agreed on “ Rome”. The relative difference at the frozen boundary was about 0.00000123. The [main experiment](experiment.py), [extended runs](followup.py), [punctuation test](punctuation.py) and [filtered predictions](diagnose.py) can be reviewed separately. No modified weights are distributed.
