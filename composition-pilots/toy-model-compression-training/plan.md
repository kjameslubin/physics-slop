# Test plan for learning before pruning

## Main question

For a final model with 128 hidden neurons and 8-bit weights, does starting with 256 neurons give better next-character predictions than starting with 128 neurons?

Use the three original seeds and original training windows. Keep the original and review measurements intact. Make two comparisons for each seed.

1. Match the examples and updates. Train for three passes at the starting width and one pass at the final width. Use the original optimizer, batch order, learning rate schedule, optimizer reset, and symmetric 8-bit storage in both cases.
2. Match the estimated work in the two dense layers. Train at the final width for six passes followed by one pass. Each 256-neuron pass has twice as many dense matrix multiply-accumulates as a 128-neuron pass. Reuse the same data. Keep a final one-pass optimizer reset.

Repeat at widths of 64 and 32 with adjusted pass counts. At width k the computation control has 3 × 256 / k initial passes and one final pass. Compare within a width. The final weight files must be exactly equal in length. Report wall times separately. Optimizer updates and embedding lookups are outside the dense arithmetic count.

## Evidence

Use the same three training seeds as the other experiments. Score next-character accuracy and bits per character after saving and reloading each model. Compare the predictions to the corresponding uncompressed parent, to each other and to the labels. Separate differences in which character wins from differences in correctness. Report per-seed differences.

Use a third, disjoint sample as the primary evaluation, drawn after excluding all normalized stories in the two existing evaluation pools and training pool. Use the same sampling procedure and 262,144 predictions. Use the earlier two samples for comparison. Do not select checkpoints or settings using test scores.

Reproduce the original compressed parents and narrow models. Replay the review and verify both its prediction-change counts and 4-bit findings. Include its 256-neuron learned-table 4-bit model as a storage comparison. Its architecture differs from the narrow models, so it does not answer the main question.
