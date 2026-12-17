# How small can a next-character model get?

Storing 8-bit weights cut the file size by 75% and cost **0.03 percentage points** of accuracy. For a file near one eighth of the original size, the best method in this test was to remove half of the neurons, train for one more pass, and then store the weights in 8 bits. That model lost **3.30 points** and processed batches **1.37 times as fast** as the original.

## What the model did

The model used the last 12 characters to predict the next one. It chose from 26 letters, a space and five punctuation marks. The test used 262,144 positions from the TinyStories validation split. Each model saw the same test positions. Accuracy is the fraction of positions where the most probable character was correct. The table gives the mean for three training runs with different random seeds.

| Model | Parameters | Weight file | Accuracy | CPU time for 1 input | CPU time for 256 inputs |
|---|---:|---:|---:|---:|---:|
| Original, 256 neurons | 58,144 | 227.1 KiB | 65.52% | 5.90 µs | 104.32 µs |
| 8-bit storage | 58,144 | 56.8 KiB | 65.49% | 5.91 µs | 104.33 µs |
| 64 neurons, retrained | 14,944 | 58.4 KiB | 57.78% | 4.83 µs | 62.50 µs |
| 4-bit storage | 58,144 | 28.4 KiB | 51.90% | 5.91 µs | 104.63 µs |
| 32 neurons, retrained | 7,744 | 30.3 KiB | 52.33% | 4.78 µs | 39.33 µs |
| 128 neurons, retrained, 8-bit storage | 29,344 | 28.7 KiB | 62.22% | 5.45 µs | 76.37 µs |

**Why the speed and size results differ.** Quantization rounds each weight to a smaller set of values. This experiment restored those values to 32-bit floating point before prediction. The shorter file saved storage. It did not reduce the number of calculations. Pruning removed neurons and their connections, which reduced the work per prediction. The timing excludes file loading and conversion. A system that computes directly with integers could give different results.

## What retraining changed

Each smaller model started from the same full model for its seed. Pruning removed the neurons that contributed least to the output, according to an estimate from the training data. Immediately after pruning, the remaining weights were still set for a network with more neurons. One additional pass over the same training examples let those weights adapt. The 256-neuron row measures the effect of the same extra training on the full model.

| Neurons left | Before extra training | After one more pass |
|---:|---:|---:|
| 256 | 65.52% | 65.88% |
| 192 | 57.40% | 64.48% |
| 128 | 44.83% | 62.28% |
| 64 | 26.61% | 57.78% |
| 32 | 15.66% | 52.33% |
| 16 | 11.10% | 46.34% |

## Try one prediction

For the prompt **“up in the sk”**, the original model in the first run assigned 92.6% probability to **y**. The 4-bit model picked **i** with 48.2% probability. The 128-neuron model with 8-bit weights picked **y** with 78.9% probability. This example illustrates how the predictions can change. The accuracy scores above use all test positions.

From this directory, use Python with NumPy to try a prompt of at least 12 characters. The program uses the last 12 normalized characters. It prints the three most probable next characters for each model.

```sh
python3 predict.py "up in the sk" --factor 8
python3 predict.py "the little g" --factor 4 --seed 29
```

## Reproduce the test

The training run used Python 3.12.13, NumPy 2.5.5 and PyArrow 26.0.1. The scripts use the local cache for [TinyStories at the tested revision](https://huggingface.co/datasets/roneneldan/TinyStories/tree/f54c09fd23315a6f9c86f9dc80f725de7d8f9c64/data). To use another directory, pass `--data` to both commands with the directory that contains the two Parquet files listed in [setup.json](results/setup.json). The scripts do not download data. The following commands keep the original measurements and write new ones to a separate folder.

```sh
python3 experiment.py --output repeat
python3 measure.py --output repeat
```

- **Data.** The program converted text to lower case, standardized apostrophes and replaced unsupported characters with spaces. It collapsed repeated spaces before encoding characters. It removed exact duplicate stories after normalization. It sampled 1,572,864 training positions from a pool of 1,920 stories and 262,144 test positions from a separate pool of 384 stories. Windows can overlap within a story. The same short phrase can appear in different stories.
- **Training.** Each character had 16 learned values. The network joined 12 character vectors, applied one layer of 256 ReLU neurons and produced 32 output scores. Adam optimized cross-entropy for three passes with batches of 512 examples. The starting learning rate was 0.004. The extra pass used a fresh optimizer with a starting rate of 0.002. Seeds were 17, 29 and 43.
- **Pruning.** For each neuron, the program multiplied its root mean square activation on 32,768 training inputs by the Euclidean norm of its outgoing weights. It kept the highest scores and physically removed the other rows and columns. The combined models used the retrained 128-neuron weights.
- **Storage.** The original files contain 32-bit floating-point values. Each integer file has one 32-bit scale for each of five arrays. The program rounded each value to the nearest signed level with a symmetric range. It packed two 4-bit values per byte. Each reported file size includes scales and excludes program code and optimizer state. One KiB is 1,024 bytes.
- **Verification.** The scripts check the alphabet, data hashes, gradient estimates, pruning indices, file lengths and quantization error. They reload all models and verify each correct prediction count.
- **Timing.** Each timed call includes the embedding lookup, matrix operations and selection of the highest score. Inputs were prepared in advance. Each model had 24 warm-up calls per batch size. The reported time is the median of 45 block averages across three seeds and 15 shuffled rounds. Each block had 1,600 calls for single inputs or 128 calls for batches of 256. CPU timing depends on the hardware, library and current load.

The results apply to this small character model, data sample and compression method. They do not measure reasoning or language quality in a large transformer. The seed ranges measure variation across training runs on one fixed test set.

[Summary with seed ranges and timing quartiles](results/summary.csv) · [Per-run scores](results/all-metrics.csv) · [Timing samples](results/timings.csv) · [Training code](experiment.py) · [Measurement code](measure.py) · [Prediction code](predict.py)
