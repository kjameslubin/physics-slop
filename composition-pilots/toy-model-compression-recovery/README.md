# Recovering a model from compressed weights

**One pass over different stories recovered the original accuracy for both 4-bit models.** Adding neurons to the pruned model helped, but its score remained lower after one pass. These tests measure next-character accuracy. Equal accuracy cannot establish identical weights or identical predictions.

## Accuracy on the original test sample

| Starting model | After decoding | One pass over the earlier training sample | One pass over different stories |
|---|---:|---:|---:|
| 256 neurons, uniform 4-bit | 51.90% | 65.65% | 65.85% |
| 256 neurons, fitted 4-bit tables | 63.34% | 65.91% | 66.09% |
| 128 neurons, 8-bit | 62.22% | 62.86% | 63.08% |
| Same 128 neurons with 128 added | 62.22% | 64.20% | 64.40% |

The earlier 256-neuron full-precision model scored 65.52%. Its score rose to 65.88% after one more training pass. These are [reference scores](../toy-model-compression/results/summary.csv). The recovery runs got an additional pass, and the fitted tables and pruned model already had one adaptation pass. The results do not establish an advantage to compression.

## Accuracy on the second test sample

| Starting model | After decoding | One pass over the earlier training sample | One pass over different stories |
|---|---:|---:|---:|
| 256 neurons, uniform 4-bit | 51.03% | 64.37% | 64.44% |
| 256 neurons, fitted 4-bit tables | 62.01% | 64.61% | 64.69% |
| 128 neurons, 8-bit | 61.07% | 61.70% | 61.75% |
| Same 128 neurons with 128 added | 61.07% | 62.87% | 62.94% |

The full-precision reference scored [64.11%](../toy-model-compression-training/results/summary.csv) on this sample. Each test sample has 262,144 positions. All numbers are means for seeds 17, 29 and 43.

## Method

The only checkpoint inputs were the compressed files `int4-256.bin`, `aware_table4-256.bin` and `pruned-128.bin`. Each output contains 32-bit floats using the original experiment's layout. The 4-bit decoder replaces an index with its stored value. All weights can then vary independently during training.

The wider model keeps the decoded 128 neurons. The 128 new neurons have random input weights, zero bias and zero output weights. This starts each new contribution at zero. The first update can change the outgoing weights. The wider model made zero changes to the top choices across both test sets and all seeds before training.

For each starting model the two training runs were independent. Each used fresh Adam state, 3,072 batches of 512, an initial learning rate of 0.002 and the original cosine schedule. The second training pool contained 1,920 different TinyStories stories. Data preparation used the old sample to exclude exact normalized matches. The update for the different-stories condition used only the new sample. The second training pool also excludes both test samples. Phrases can still repeat. Neither run used a full-precision parent or its predictions.

## Replay

Run from this directory in the original NumPy and PyArrow environment. The scripts need the cached data and the sibling experiment directories.

```sh
for seed in 17 29 43
do
    python3 -B recover.py "$seed"
done
python3 -B summarize.py
```

[Recovery code](recover.py) · [Validation code](summarize.py) · [Means, ranges and log loss](results/summary.csv) · [Seed 17](results/seed-17/scores.csv) · [Seed 29](results/seed-29/scores.csv) · [Seed 43](results/seed-43/scores.csv)

For example, to load the recovered seed 17 model from this directory, use the following Python code.

```python
from recover import HERE, e
blob = (HERE / "results/seed-17/table4-new-256.bin").read_bytes()
weights = e.unpack(blob, 256)
```
