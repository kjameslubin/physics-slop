# Same predictions, different costs of learning

[Five-page note](subspace-tuning.pdf) · [Interactive reading guide](index.html) · [Source and checks](source/README.md) · [Experiment records](cases/README.md)

Suppose you have a language model that writes well and knows some geography. Your warehouse has just changed where it sends incoming orders. You want to teach the model the new routing rule once, keep using the same model for other work, and avoid having to teach it geography all over again. How would you know whether you succeeded?

A language model takes a piece of text and assigns a score to each possible next *token*, which can be a word, part of a word or a single letter. During **supervised fine-tuning** (SFT), we show the model examples with the answers we want. A training algorithm adjusts numbers called *weights* so the model gives those answers higher scores. The model uses the same weights again on the next question, even if that question has nothing to do with the warehouse. This is where a new skill can interfere with an old one.

One way to limit interference is to put some changes off limits. The weights are arranged in tables called matrices. Each matrix takes a list of numbers as input and produces a new list. It amplifies some input patterns more than others. [Chavan and colleagues](https://arxiv.org/html/2610.22293v1#S2) propose protecting the patterns the original matrices amplify most. This is **subspace tuning** (SST). The idea is appealing if the protected patterns support the old skills and the new rule can use the rest. What if the new rule needs one of the same patterns?

That question led to two tests. In a [four-number machine](#why-two-equally-capable-models-can-learn-differently) we can trace exactly which changes a new example needs. In a small language model we can test a consequence that matters to a user. **Once two models can do the new job equally well, which old answers can we still get from each of them?**

## What happened to Berlin?

We gave Qwen3-0.6B a fictional rule with just four entries. Red goes to bay A, green to B, blue to C and yellow to D. A blue mirror and a blue notebook should both go to C. With a task this simple we can hold out item names and order IDs, then check each answer exactly. We also gave the original model 32 unrelated questions. It predicted the correct first token on 19. Those 19 are the answers we can check for loss.

In one ordinary training run, the model routed all 128 new orders correctly. It still got only 8 of those 19 old answers right. Ten of the eleven misses were now bay codes. For example, “The capital of Germany is” produced “B” and “The capital of Japan is” produced “A”.

Consider two possible reasons why “B” beat “Berlin”. The model may have become worse at connecting Germany with Berlin. Training may also have made “B” more likely across many different prompts. In that case we should see some of the same change on sentences about completely unrelated subjects.

We compared the original and trained models on six such sentences. For each possible next token, we measured the average change in its log probability. We subtracted that token's average change from its score on every test prompt and ranked the tokens again. This correction, called **calibration**, used neither a list of bay codes nor the answers to the old questions.

To see why the correction can work, imagine that training gives “B” a two-point advantage everywhere. It now beats “Berlin” by one point on the geography question and beats the next choice by eight points on a real order. Remove the two-point advantage and “Berlin” wins by one. On the order, “B” still wins by six. These are illustrative scores. The same correction applies even when “B” is the right answer.

**Berlin came back. Tokyo stayed wrong.** In the actual run the model recovered nine old answers and still routed every order correctly. A general change in which words the model favors can make it look as if it has forgotten a particular fact. This test cannot tell us how much of the old knowledge survived internally.

## Did protecting the model help?

A method could keep every old answer by leaving the model untouched. That makes a comparison after a fixed number of training steps hard to interpret. We need to check how much each method has learned by then.

We trained the same parts of each model. SFT could adjust every entry of those matrices. For SST we removed the parts of each proposed update that used protected input or output patterns. “90% protection” refers to the fraction of directions protected in each matrix. It says nothing directly about the fraction of old answers that will survive.

**Our planned comparison was close.** We set aside 64 orders to choose a learning rate and stopping point for each method. These are the validation orders. Among runs that got at least 80% of them right, we chose the one that changed predictions on unrelated text the least. On the first shipping rule, ordinary training got 118 of 128 test orders right and SST with 90% protection got 114. Both kept 18 of the 19 old answers. With 99% protection, the model missed the 80% target.

**We then asked a stricter question.** What if we require all 64 validation orders to be correct? For each method and rule, we took the lowest tested learning rate that met that target after 36 updates. No run at 99% protection qualified. The Berlin example is the first row below.

| Shipping rule | Training method | New orders correct before and after correction | Old answers kept before → after |
|---|---|---:|---:|
| First | Ordinary | 128/128 | 8 → 17 |
| First | SST 90% | 128/128 | 18 → 18 |
| Second | Ordinary | 128/128 | 14 → 18 |
| Second | SST 90% | 128/128 | 18 → 19 |

**Why did the gap grow?** On the first rule, increasing the ordinary learning rate fivefold raised the test score from 118 to 128. At the same time, the model lost ten more old answers. Increasing the SST learning rate fivefold raised its score from 114 to 128 while it kept all 18 old hits. In this comparison, protection let us train more aggressively.

**How much of the gap remained?** Before correction, protection preserved ten more answers on the first rule and four more on the second. After correction, the advantage was one answer on each. Even an unchanged count can hide a trade. In the first SST run the model recovered “Pacific” but lost “C” for carbon. That letter was a legitimate answer as well as a bay code.

The correction fits in **4,096 bytes per trained model**. The model uses a fixed table to turn 1,024 numbers into scores for every possible next token. We can subtract the average change in those 1,024 numbers before that step. Each number takes four bytes. We [checked both calculations](source/calibrate.txt) and got the same top answer on every test prompt. Computing the correction requires both models.

This follow-up reused the old questions and trained only the final two of 28 blocks. The two shipping rules share the same task format. See the [full comparison and learning rates](cases/README.md) for what changed between runs.

## Why two equally capable models can learn differently

The warehouse experiment leaves a question open. Could we tell in advance whether the changes a model needs will be among the ones we allow? Let's build a machine small enough to see every step.

Start with a machine that adds four numbers. Inside, each input goes through a multiplier. The four multipliers are 4, 3, 2 and 1. A second, fixed stage divides each result by its original multiplier and adds the four results. For example, the second input goes through “multiply by 3, then divide by 3”. The two operations cancel.

Now swap the wires carrying the second and fourth inputs into the machine. Each number still gets multiplied and divided by the same amount. Adding in a different order leaves the sum unchanged. Even a test of **every possible input** would miss the swap.

Here is where the wiring matters. Apply the protection rule to the first stage and protect the three directions with the largest multipliers. Only the multiplier that starts at 1 can change. In the original machine that multiplier sees input 4. After the swap it sees input 2. The divisors in the second stage stay fixed during learning.

Give both machines the numbers **(−4, 0.01, 0, 0.99)**. They sum to −3. We want a score of +1, so each machine must gain four points. The old examples use only inputs 1 and 3. Changing the weight on input 2 or 4 keeps those old scores fixed.

The original machine can adjust only the weight on 0.99. Increasing that weight by one adds 0.99 to the score. The swapped machine can adjust only the weight on 0.01. The same increase buys just 0.01.

| Machine | What can change? | Gain per unit of weight change | Minimum change for four points |
|---|---|---:|---:|
| Original | Influence of input 4 | 0.99 | 4 ÷ 0.99 ≈ 4.04 |
| Swapped | Influence of input 2 | 0.01 | 4 ÷ 0.01 = 400 |

The swapped machine needs **99 times as much weight change**. Divide the useful signal equally and each machine needs eight units. Put all the signal in input 4 and the swapped machine cannot learn the example at all. Remove the protection rule and their minimum costs agree.

This is a proof about how far the weights must move. It makes no prediction about training time or the number of examples. [Try the slider](index.html) or [read the proof on pages 1–3](subspace-tuning.pdf).

---

## Original experiment · Can a small Qwen learn eight answers without losing old ones?

[Theory index](../INDEX.md) · [Plan recorded before training](PLAN.md) · [Examples](examples.py) · [All measurements](results/summary.csv) · [Run locally](#reproduce)

**[Follow-up with three cases](cases/README.md)** gives an [exact example](cases/FOUR.md) and compares both methods on unseen shipping orders. It trains two transformer blocks and uses the same learning-rate grid and validation rules for each method.

**Partial reproduction.** After 60 steps at the same learning rate, ordinary Adam lost 13 of the 19 fact prompts that Qwen3-0.6B initially got right. Subspace tuning (SST) at 90% protection lost none. Both fit all 18 training tokens. But ordinary Adam had already reached the training loss target at step four, when it still retained all 19. A tenfold smaller Adam learning rate also preserved all 19 through step 60.

The closest comparison to [Chavan et al., Sections 2.1–2.2 and Appendix B.8](https://arxiv.org/html/2610.22293v1#S2.SS2) is the 99% setting. We reproduced the leakage of an update when only the gradient was projected. **We did not reproduce near-zero training loss with 99% protection in 60 steps.** That run correctly predicted 16 of 18 tokens and first reached the target at step 115.

![Training loss over 60 steps and drift at a common loss threshold versus step 60](results/comparison.png)

## What changed from the paper

This is an offline experiment on a pretrained [Qwen3-0.6B checkpoint](https://huggingface.co/Qwen/Qwen3-0.6B/tree/c1899de289a04d12100db370d81485cdf75e47ca). The paper's controlled experiment used Qwen2.5-0.5B. We changed the examples and trained only the last transformer block so the study could run on a CPU. It does not reproduce the larger domain benchmarks.

* Train all seven attention and feed-forward projections in block 27, with 15,728,640 entries. Keep all other weights fixed, including normalization, embeddings and the output matrix. Compute the first 27 blocks once. Convert bfloat16 weights to float32 for training. Use all 151,936 vocabulary logits.
* Use raw English prompts without a chat template. Train on the answer tokens only. Each step uses the same eight short completions, including their final periods. Use the correct preceding text for each token. No probe examples enter the gradients.
* Evaluate 12 unrelated sentences at 147 next-token positions and 32 separate fact prompts. A fact hit means that the top token equals the first token of the reference answer. These are small tests of predictions. Some answers have several plausible continuations. Of eight separately recorded paraphrases, one numeric answer starts with a space token, so the paraphrase count is a weak measure.
* Run 60 Adam steps with learning rate 0.0001, no weight decay and no basis refresh. The [plan](PLAN.md) specifies the primary arms and stopping comparison. The extra learning rates, longer runs, punctuation removal and output filter are exploratory.

## Equal steps and equal training targets give different answers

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

¹ The extra Adam rates were 0.000003, 0.00001 and 0.00003. The middle one came closest to the SST 90% training loss at 60 steps. All appear in the [full table](results/summary.csv). Random rows give the range over orientations, not a confidence interval.

### Stop at the first training NLL at or below 0.05

| Run | Step | Train NLL | Prose Δ | Prose KL | Retained / 19 |
|---|---:|---:|---:|---:|---:|
| Adam | 4 | 0.0490 | +0.071 | 0.188 | 19 |
| SST 90% | 38 | 0.0495 | +0.083 | 0.143 | 19 |
| Adam, rate 0.00001 | 36 | 0.0449 | +0.032 | 0.117 | 19 |
| Random 90%, three seeds | 70–82 | 0.0489–0.0498 | +0.047 to +0.173 | 0.167–0.229 | 19 |
| SST 99% | 115 | 0.0484 | +0.328 | 0.339 | 19 |

For the longer runs we restarted from the original model, verified the first 60 losses against the main run and allowed up to 180 steps. At 90% protection SST reached the target earlier than all three random alternatives with the same number of free directions. It also had less KL drift at that threshold. This supports a role for the orientation selected from the weights in this experiment. Three random orientations and one training set cannot establish a general advantage. The smaller-rate Adam control makes a strong case for testing ordinary optimization carefully.

### What the projection did

For each weight matrix let U and V contain the leading left and right singular vectors. Protect the first floor(r × smaller matrix dimension) directions. Apply the two-sided projection to the **proposed optimizer step**:

$$
D_{\rm applied}=(I-UU^T)D_{\rm Adam}(I-VV^T).
$$

Rank fraction and fraction of trainable entries differ. A matrix with dimensions a by b leaves (a − k)(b − k) update dimensions after protecting k directions on each side. Across the seven matrices that gives 90,959 free dimensions at 99% and 918,039 at 90%. The random controls use independent Gaussian orthonormal frames with these same dimensions. The three seeds are 11, 22 and 33.

Projecting the gradient alone left **88.25%** of the cumulative change outside the permitted space by Frobenius norm. For SST 99% this fraction was about **0.0012%**. Adam rescales coordinates after receiving the gradient. Projecting the actual step enforces the constraint. Projecting both the gradient and the step is a useful negative control. It also enforced the constraint, yet it substantially changed the prose predictions. The optimizer's internal state and the size of movement inside the permitted space matter.

## Did the model lose the old answers?

One conspicuous change was a preference for a few training tokens. The unmodified model predicted a period at 11 of 147 prose positions. After 60 ordinary Adam steps this rose to **93 of 147**. In another run we removed all eight final periods from the training loss. Now the top prediction was the token “ full” at **78 of 147** positions. That token occurred in one training answer.

We repeated ordinary Adam and checked that the losses and final predictions agreed. Then, without changing the weights, we disallowed the 11 token types in the training targets when choosing the next token. We examined only the 18 originally correct fact prompts whose expected answer remained eligible.

| Prompt ending | Original | After Adam | After filtering |
|---|---|---|---|
| The capital of Japan is | Tokyo | . | Tokyo |
| The capital of Spain is | Madrid | Rome | Madrid |
| A baby cat is called a | kitten | puppy | kitten |
| The opposite of hot is | cold | full | Full |

Five of those 18 answers were still correct before filtering. **Eight of the 13 lost answers returned**, leaving five failures. On prose, 34 of 38 eligible losses returned. See the [per-item diagnostic](results/diagnostic.json). Filtering changes the test and uses knowledge of the training targets. It shows that many correct answers still ranked above the remaining alternatives. It cannot establish that their original internal representation survived or provide a general remedy for forgetting.

## Reproduce

From this directory, use Python 3.12 with NumPy and Hugging Face Tokenizers. The reference run used NumPy 2.5.5 and Tokenizers 0.23.3. No GPU, model server, external requests or credentials are needed. The training code reads an existing checkpoint and never writes to it.

* Run `python3 -B summarize.py` to verify and rebuild the CSV from the saved records using the standard library. Run `python3 -B chart.py` with Matplotlib to rebuild the figure.
* Run `sh run.sh` to repeat all calculations in a new directory named `rerun`. The default is the local Hugging Face cache at the revision above. For another location use `sh run.sh --model /path/to/snapshot`. The directory must contain the original model.safetensors, config.json and tokenizer.json. The script verifies the weights by SHA-256. Set PYTHON to choose an interpreter and OUT to choose a new results directory.
* The [independent checks](check_math.py) compare the vectorized implementation with explicit causal attention and complex rotary embeddings. They check 28 directional derivatives, exact projector identities on rectangular and square matrices, and the Adam formula. A separate computation of one real prompt through all 28 blocks agreed on “ Rome”. The relative difference at the frozen boundary was about 0.00000123. The maximum absolute directional derivative error in the small double-precision test was below 0.000000001.

The JSON files include every training loss, per-token outcomes and the norms of the actual parameter changes. The [main experiment](experiment.py), [extended runs](followup.py), [punctuation test](punctuation.py) and [filtered predictions](diagnose.py) can be reviewed separately. No modified weights are distributed.
