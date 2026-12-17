# Does starting with a larger network help a small one learn?

**An existing large model gave the small network a head start. Training the large model first did not improve accuracy for a fixed total training budget in this experiment.** When both paths used seven passes, accuracy differed by 0.046 percentage points. The two models still disagreed on 20.18% of next characters.

These results concern a 12-character predictor on TinyStories. The experiment tests one way to remove neurons. It cannot establish how much computation a reasoning model needs to learn a skill.

## A controlled comparison

Each training run used the same 1,572,864 training examples per pass. Each number below is a mean over seeds 17, 29 and 43. The primary test uses 262,144 predictions from 384 additional stories. The code excluded exact normalized duplicates from training and the two earlier test pools. All three pools come from the same corpus.

The **pruned** model trained with 256 hidden neurons for three passes. I kept the neurons with the highest estimated contribution to the output, then trained for one more pass. The **direct** model started at its final width with random weights. It used the same examples, batch order, optimizer, reset and learning rate schedule for four passes. Both used the same 8-bit storage format. The final models in each row have identical architecture, parameter count, and file size.

| Final neurons | Weight bytes | Pruned, 4 passes | Direct, 4 passes | Direct advantage | Direct, equal dense arithmetic |
|---:|---:|---:|---:|---:|---:|
| 128 | 29,364 | 61.82% | 62.53% | +0.70 points | 63.10% in 7 passes |
| 64 | 14,964 | 57.36% | 58.89% | +1.54 points | 59.98% in 13 passes |
| 32 | 7,764 | 51.89% | 54.77% | +2.88 points | 55.76% in 25 passes |

The differences use unrounded scores. At 128 neurons, the direct model's four-pass advantage ranged from 0.55 to 0.89 points across the three seeds. The paired 95% interval from resampling whole stories was 0.62 to 0.80 points. Direct training also had lower average log loss, at 1.821 versus 1.846 bits per character.

Direct training won on accuracy and log loss in all 54 planned comparisons. This counts three widths, three seeds, three test samples and two controls. The comparisons share models and data. They are correlated.

### What the training budget covers

The two dense layers do three matrix products each during training. One computes the forward pass. The other two compute gradients. With hidden width *k*, the count per example is 3 × (192 + 32) × *k* multiply-accumulates. A 256-neuron pass therefore costs twice a 128-neuron pass by this measure. The final column gives direct training the same number of these operations by repeating the same training windows.

For the 128-neuron model, four direct passes used 541 billion dense multiply-accumulates. Three large passes plus one small pass used 947 billion. Seven direct passes also used 947 billion. These counts leave out embedding updates, other optimizer work, neuron selection and conversion. Median wall times were 9.09, 10.92 and 15.39 seconds respectively. Each seed ran in its own process alongside the others. These times describe this run only. More passes also mean more optimizer updates.

## How much does an existing checkpoint help?

I added this check after observing the first result. All files here are 29,364 bytes. The first two columns count full passes through the same data. The last column compares each model to the original 256-neuron parent for its seed.

| Passes at 256 | Passes at 128 | Accuracy | Bits per character | Disagrees with parent |
|---:|---:|---:|---:|---:|
| 0 | 1 | 59.64% | 1.964 | 24.10% |
| 3 | 1 | 61.82% | 1.846 | 18.47% |
| 0 | 4 | 62.53% | 1.821 | 20.62% |
| 3 | 4 | 63.06% | 1.784 | 18.41% |
| 0 | 7 | 63.10% | 1.786 | 20.20% |
| 0 | 10 | 63.40% | 1.772 | 20.11% |

- **If the parent already exists**, one pass after pruning gained 2.18 points over the stronger of the two one-pass random starts. The usual starting rate of 0.004 gave 59.64%. Matching the lower adaptation rate of 0.002 gave 56.53%. With four passes at the final width, the advantage of the existing parent fell to 0.53 points.
- **If training starts from zero**, three large passes plus four small passes and seven small passes gave almost the same accuracy. The difference for pruning minus direct training was −0.046 points. The story interval was −0.124 to +0.034 points. The pruned model had slightly lower log loss. Ten small passes matched the dense arithmetic of the three-plus-four path and led by 0.34 points in accuracy.
- **Behavior still differed.** In the seven-pass comparison, both models produced almost the same number of correct answers, but their top predictions differed on 20.18% of inputs. The pruned model copied the parent's choices more often at 128 neurons. At 64 and 32 neurons the direct four-pass models agreed with the parent more often than their pruned peers.

The three-plus-four path restarts the training schedule at pruning. Its four small passes use the direct four-pass schedule, including the same example order. The seven-pass direct control uses six passes before the final reset. The controls match the total exposure or the main arithmetic. They do not isolate every effect of the learning rate schedule.

## Rechecking the 4-bit result

The [review replay](replay.csv) matched [Astra's original CSV](../toy-model-compression-review/review.csv) byte for byte. The original simple 4-bit scale gave a misleading impression of the accuracy available at that size. On the third test sample, evenly spaced 4-bit weights gave 51.48%. Fitting a table of 16 values for each array gave 61.95%. Training for one more pass with those tables gave 62.67%. The 128-neuron pruned 8-bit model gave 61.82%. The tables changed the spacing, symmetry and number of available levels together.

The 4-bit table model takes 29,232 bytes and keeps 256 neurons. It uses more calculations per prediction than the 29,364-byte model with 128 neurons. It also uses full-precision weights during training. This comparison measures storage efficiency.

On the original test, 8-bit storage changed 16,139 out of 786,432 predictions across three seeds. Of those changes, 4,485 lost a correct answer, 4,249 gained one and 7,405 switched between two incorrect answers. That leaves 236 fewer correct answers, a decline of 0.030 points.

## Evidence and replay

- [Initial design](plan.md) · [Follow-up design](followup.md) · [Data hashes](results/tests.json)
- [Scores for the three samples](results/summary.csv) · [Per-seed scores](results/scores.csv) · [Training costs and model hashes](results/training.csv)
- [Paired comparisons](results/contrasts.csv) · [Intervals](results/intervals.csv) · [Story totals](results/story-differences.csv)
- [Follow-up scores](results/followup-summary.csv) · [Follow-up pairs](results/followup-contrasts.csv) · [Per-seed follow-up](results/extra-scores.csv)

The intervals use 10,000 paired bootstrap samples of 384 whole stories. Each draw uses the same stories with the same multiplicities for both models and all seeds. Each prediction has equal weight. These intervals describe story variation conditional on the three trained pairs. They do not describe variation from new training seeds or a new domain.

Use the original experiment's Python environment with NumPy and PyArrow, the local TinyStories cache, and both adjacent project directories. Run the following from this directory. The replay CSV is already here. To check it independently, run the [review instructions](../toy-model-compression-review/README.md) and compare the result with this copy.

```sh
for seed in 17 29 43
do
    python3 -B train.py "$seed" --out repeat
    python3 -B followup.py --seed "$seed" --out repeat
done
python3 -B score.py --out repeat
python3 -B followup.py --out repeat
python3 -B verify.py --out repeat
```

[Training](train.py) reproduces the original checkpoints and verifies the pruned weights. [Scoring](score.py) checks the earlier test hashes and prediction counts. [Follow-up](followup.py) uses the same final 8-bit encoding. [Verification](verify.py) checks counts and independently reloads every 128-neuron model on the third sample. The saved binary files are in the three seed directories under `results`.
