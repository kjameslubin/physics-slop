# Small subspace tuning experiment

The reference is [Chavan et al., Appendix B.8](https://arxiv.org/html/2610.22293v1#A2.SS8).
This is a scaled reproduction of the mechanism. It changes the checkpoint, trained layers and text.

## Protocol before training

Use the local, unquantized Qwen3-0.6B with raw text and teacher forcing. Freeze the input embeddings, blocks 0–26, normalization parameters and output matrix. Train all seven attention and MLP matrices in block 27. Use the full vocabulary in every loss. Run in float32 from bfloat16 weights.

* Use eight short factual completions in one batch. Optimize mean completion-token negative log likelihood (NLL). Take 60 Adam steps at 0.0001 with betas 0.9 and 0.999, epsilon 1e-8, and no weight decay, clipping, dropout or scheduler.
* Start each arm from the same checkpoint. Report ordinary Adam, protected gradient only, protected gradient plus protected step, and SST (protect the final step only). Use the original leading 99% of singular vectors. Fix the basis throughout training.
* Compare SST to three independent random bases with the same protected dimensions at each matrix. Use seeds 11, 22, 33. Also run SST and the same random controls at 90% protection to test whether this small model needs more capacity.
* Separate learning from retention. Report loss on the training completions and the change in NLL on separate prose. Also report change in the model's distribution on those prose contexts (forward KL from the base), next-token accuracy on unrelated fact prompts, and responses to paraphrases of training prompts. No old examples in the gradient. Record training loss over time, update norms, and the share of the final change outside the allowed subspace.
* The primary comparison is at step 60. A method that barely learns cannot count as a win for retention. A useful secondary comparison is the first step at which each method reaches training NLL at or below 0.05, if reached. Record unavailable comparisons. Random seeds change only the orientation of the projections.
* Check analytic derivatives, attention masking, projection geometry and frozen baseline before interpreting a run. Include null or contrary results. This small fixed set measures interference on the chosen inputs. It cannot establish retention of general capabilities.
