# Follow-up after seeing the first 128-neuron result

The original comparison gives the pruned model one pass in its final shape and gives the small model four. To test whether this explains some of the gap, compare equal numbers of passes in the final shape. Restrict this check to width 128.

- One pass. Compare the existing pruned result with a random start using the same one-pass schedule and example order. Add a random start with the higher initial learning rate used for ordinary training.
- Four passes. Give the pruned model the same four-pass schedule, order and optimizer as the existing four-pass small model. This costs three additional large-model passes. Compare to the existing seven-pass small model for equal total exposure and a ten-pass small model for equal dense-layer arithmetic.
- Use the same three seeds and three evaluation sets. Report every run. This is an exploratory follow-up on the same data.
