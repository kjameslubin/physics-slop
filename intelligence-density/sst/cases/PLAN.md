# Three small tests of subspace tuning

Written before fitting either model. We deliberately construct the extremes and choose the middle example without inspecting any weight directions. These are mechanisms and one practical judgment about a middle case. They cannot estimate how often SST wins.

## Rules for the comparison

Use full-vocabulary or full-class cross-entropy, ordinary Adam and the same Adam with the final proposed step projected on both sides. SFT means supervised fine-tuning with unrestricted steps. Use the same initial model, minibatch order, maximum number of updates, validation checks and learning-rate grid for each method. The primary protected fraction is 90% for the small networks. Also test the paper's 99% separately. Give each variant its own row. Never choose the better rank for comparison to SFT. The frozen-basis implementation is the default from the paper. On the fast controlled model also test 90% refreshed every 10 steps and a random 90% protected space.

Report two distinct outcomes. Can the run acquire the new behavior? At comparable acquisition, how well does it preserve prior behavior? Log loss and forward KL from the starting model supplement top-1 counts. Score all learning rates at a fixed step budget. Also choose the checkpoint with the lowest old-validation KL among those with at least 80% new validation accuracy. Break ties by lower new validation loss, then fewer steps, then lower rate. If none qualifies, show the best acquisition attempt, breaking accuracy ties by new loss, then old KL. Do not treat preservation without learning as a win. No test scores enter selection. No retention examples in training.

## Middle case chosen by judgment

Teach Qwen3-0.6B a fictional shipping convention. Each short order includes a color, an item and an ID. The color determines one of four arbitrary single-token bay codes. Each code appears equally often in every batch. Use 576 training orders, 64 validation and 128 test. Items and IDs are disjoint by split. The color words and prompt formats recur. No punctuation targets. This tests transfer to new fillers, not inference of an entirely new routing system.

Train both final transformer blocks with all 14 attention and MLP projections. Freeze earlier layers, normalization, embeddings and readout in both methods. Use rate 0.00001, 0.00005, 0.0001 or 0.0005, a batch of 16, one pass of 36 steps, and validation every six steps. Choose independently for SFT, SST 90% and SST 99%. Use fresh prose for validation. Reuse the previous 12 prose sentences and 32 factual prompts only for reporting. Record the number of rates satisfying both 80% validation accuracy and no more than 0.25 nats of validation KL at step 36. This is a descriptive tolerance, not a universal threshold. One frozen model and one order give a case study.

## Two engineered limits

Use a three-layer, width-128 linear network in random dense coordinates. Every matrix is trainable. Four classes and balanced examples. Initialize as a known old classifier, with useful and spare directions at opposite ends of its spectrum. In the favorable case, a misleading old cue conflicts with an independent channel in the spectral tail that can solve the new task. In the unfavorable case, only a previously unused principal channel carries the new signal. Correcting it leaves the old task intact. Equalize the starting predictions on the new examples. Both tasks always have a joint solution for an unrestricted learner.

Use 12 paired rotations and fresh data seeds, 64 examples per step for 60 steps, validation every five steps on 256 items, and independent tests on 1,024 items per task. Try rates 0.0001, 0.0005, 0.002, 0.01 and 0.04 per method. Adam uses betas 0.9 and 0.999 and epsilon 1e-8 throughout. Count joint test success at 80% new and 95% old accuracy. Report the old and new scores separately. Include both a fixed and refreshed control. The constructions are deliberately favorable and unfavorable for fixed SST. Their threshold is a reporting device.

## Scope

The experiments follow [the applied-update projection](https://arxiv.org/html/2610.22293v1#S2) and respond to the paper's [learning rate sensitivity study](https://arxiv.org/html/2610.22293v1#A2.SS12). A frozen two-block Qwen experiment and a small analytic network cannot adjudicate the authors' full-model benchmarks. The earlier eight-example experiment and its exploratory controls remain separate.
