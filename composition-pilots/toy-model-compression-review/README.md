# What did the 4-bit model lose?

The choice of weight values changed the result. At about 29 KB, the original 4-bit model kept all 256 neurons and lost 10.32 percentage points against the 128-neuron 8-bit model. A different 4-bit format kept the same neurons and finished 0.41 points ahead without further training. Its lead was 0.30 points on a second sample of stories.

## Accuracy on the next character

Each column gives the mean for seeds 17, 29 and 43. Each sample has 262,144 predictions. The fresh sample uses 384 other stories from the same TinyStories validation split. The code excludes exact normalized duplicates of stories in training and the first sample. Contexts can overlap. The test compares the same positions for each model.

| Method in [results](review.csv) | Weight bytes | Extra passes | Original sample | Fresh sample |
|---|---:|---:|---:|---:|
| original | 232,576 | 0 | 65.52% | 64.11% |
| continued | 232,576 | 1 | 65.88% | 64.54% |
| int8 | 58,164 | 0 | 65.49% | 64.06% |
| int4 | 29,092 | 0 | 51.90% | 51.03% |
| int4_mse | 29,092 | 0 | 59.95% | 58.47% |
| continued_int4_mse | 29,092 | 1 | 59.58% | 58.18% |
| aware_int4_mse | 29,092 | 1 | 61.69% | 60.31% |
| mixed8, pruned to 128 neurons | 29,364 | 1 | 62.22% | 61.07% |
| table4 | 29,232 | 0 | 62.64% | 61.36% |
| aware_table4 | 29,232 | 1 | 63.34% | 62.01% |

### What changed

- The original 4-bit format uses 15 evenly spaced signed levels. The largest absolute weight sets the scale for each array. The `int4_mse` method selects the scale that gives the smallest mean squared error among 161 choices, even if it clips some large weights.
- The `table4` method fits 16 values per array with one-dimensional clustering. Each weight stores a 4-bit index. The five tables each hold 16 half-precision numbers. They replace five 32-bit scales and add 140 bytes. Both methods use only the original weights to select levels. The table changes the spacing, the number of levels and the permitted asymmetry. This test does not isolate those effects.
- The `aware_` runs use the fixed levels during one additional pass over the same training data. They apply updates to full precision weights with a straight-through gradient estimate. They use the same training order, optimizer and learning rate schedule as the pruned model. The `continued_int4_mse` control quantizes after a conventional extra pass. Equal passes can require different amounts of computation.
- Every test decodes the weight bytes before scoring. The new formats keep all 256 neurons. I did not time them. The [original CPU test](../toy-model-compression/README.md) measured inference after conversion to 32-bit floats.

### How to interpret the result

The best full-width 4-bit model had a mean loss of 1.839 bits per character on the fresh sample. The pruned 8-bit model had 1.889. Lower loss means that the model assigned higher probability to the observed characters on a geometric mean basis. Both accuracy and loss favor the full-width model here.

The test is exploratory. Both samples come from one data source and the same three starting checkpoints. The differences between seeds do not quantify uncertainty on a new corpus. For a test of what pruning preserved, compare the 128-neuron model with a model of the same width trained from scratch. Match the training examples and report the computation used.

### Replay

Use the [original experiment](../toy-model-compression/README.md) environment with NumPy, PyArrow, the cached data and the saved checkpoints. Run these commands from this directory.

```sh
cd ../toy-model-compression
python3 -B ../toy-model-compression-review/review.py > ../toy-model-compression-review/replay.csv
```

The [script](review.py) verifies the original data hashes and checks the scoring of five saved models per seed. It verifies that each new format decodes to the quantized weights. The fresh sample SHA-256 is `b80159fc65f412e49a4767ef55cf8645fe4da1356468c48f4309cc43a91f9a10`. The CSV counts changes in the most probable character against the original model for the same seed and sample.
