# How to run the 4-bit training comparison

Use the Python environment in the [original experiment](../toy-model-compression/README.md) and the same cached TinyStories files. Keep the adjacent original, review and training directories in place. The scripts import their numerical functions and check the original model bytes. Only the first three seeds use these checkpoints for verification. Each training path initializes its own weights and learns its own tables.

From this directory, run these commands to create a separate set of outputs.

```sh
for seed in 17 29 43
do
    python3 -B fit.py "$seed" --out repeat
done
python3 -B evaluate.py --out repeat
python3 -B margins.py --out repeat
for seed in 59 71 83 97 109 127
do
    python3 -B replicate.py --seed "$seed" --out repeat
done
python3 -B replicate.py --out repeat
```

## Files and checks

- [fit.py](fit.py) uses 3,072 batches of 512 examples per pass, four passes and a fresh Adam optimizer for the fourth pass. The starting learning rates are 0.004 and 0.002. The paired schedules start from the same weight arrays and use identical batch sequences. For the three original seeds, the three-plus-one schedule must reproduce the prior 4-bit file exactly. The four-pass full-precision control must reproduce the prior full-precision weights before conversion.
- A file named `full-d.bin` has *d* full-precision training passes before the switch to quantized values. Each file has 58,144 four-bit indices and 80 half-precision table entries. The tables use 160 bytes. The whole file uses 29,232 bytes. All scores use the saved and reloaded version. The full-precision reference models use 232,576 bytes each.
- [evaluate.py](evaluate.py) checks three earlier sample hashes and scores the fourth sample. Each split excludes all earlier normalized stories, including training stories. Repeated short phrases remain possible. The 10,000 bootstrap draws resample whole stories, with the same multiplicities across paired models and seeds. Intervals describe story variation conditional on these trained models.
- [replicate.py](replicate.py) tests the same two schedules on six new seeds. It evaluates all nine pairs on a fifth pool that excludes all four earlier test pools. Each pool uses a separate set of stories from the same source. The six new seeds are the replication group.
- [margins.py](margins.py) compares the original 32-bit model and its 8-bit version with no additional training. It groups cases by the difference between the two highest original probabilities. Lower endpoints are inclusive. Upper endpoints are exclusive. A 101-point upper endpoint includes a possible 100-point lead.

Each reported disagreement rate uses the most probable character. Equal scores use the first character in the vocabulary. A prediction change can preserve correctness if the two guesses are both incorrect. No inference-speed or training-memory claim follows from the file sizes.
