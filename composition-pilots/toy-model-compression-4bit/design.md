# When should 4-bit weights enter training?

Compare four passes using 4-bit weight values in every model calculation against three full-precision passes and a final pass with 4-bit values. The 256-neuron architecture, initial weights, data order, optimizer schedule and final 29,232-byte encoding must match per seed. Train with no transfer from an existing model. For context also switch after one or two full passes, and quantize only after four full passes.

The 4-bit representation uses a separate table with 16 values per parameter array. Fit the tables to each run's own weights at the first quantized step. During the first three passes refresh them after 1, 2, 4, 8, 16, 32, 64, 128 and 256 quantized steps and every 512 steps thereafter. This lets the initially zero biases acquire a range. Refit at the start of pass four and freeze for that pass, as in the review. The final conversion control fits its tables at the end instead. No table or numerical parameter comes from another training path.

Use straight-through gradients and float32 master weights, matrix operations and Adam state throughout. The test constrains the weight values used for prediction during learning and the final file size. It does not constrain the total working memory to 4 bits per parameter.

Use seeds 17, 29 and 43 and the original training windows. Evaluate accuracy, average log loss and changes of the top prediction on a fourth disjoint set of 384 stories, or the next complete pool if the count differs. Also report all three previous evaluation sets. The primary contrast is 4-bit from the first step minus the final-pass-only adaptation. Report a paired story bootstrap on the fourth pool and differences for every seed. Do not optimize on any evaluation set.
