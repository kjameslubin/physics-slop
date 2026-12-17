# Can a new skill reduce the cost of learning the next one?

Use the five frozen shared-code checkpoints from fork-pilot. Only the simulator gets a program. Each learner gets examples with three encoded inputs x, u, v and one final target. It knows which input is the state. No operation label, intermediate, inverse or symbolic transition table enters search. One discrete controller per task, shared by all rows. A0 means apply A to the current state with u. A1 uses v. Stopping implements identity. Never replace an intermediate by a dictionary entry.

## Tasks

* E is A0 C1 B0.
* F is E0 C0 E1. E0 passes u,v and E1 passes v,u. This is a deliberately favorable test of reuse.
* G is A1 B0 C0 A0 C1 B1 C0. It has the same primitive counts and argument counts as F, in a different order without E.

For each seed use disjoint triples from 24-bit sampling without replacement. Use nested sets of 4, 8, 16, 64, 256, 1,024 labels per task and 4,096 fresh triples per seed. Use different input sets for E, F and G. Primary comparison at 64. Success means at least 95% exact final records on fresh examples. Report failures and compute at all budgets, both aggregate and per seed. Compare arithmetic only for methods that reach the threshold. Report separate costs for discovery, acquiring E, the initial library and inference. Report measured search times separately. Count dense network products including nested calls, backward products and teacher generation. Count distance decoding separately. No speed claims from search-space size alone.

## Fixed learners

* Enumerate primitive programs by length, up to seven for F and G and three for E. Rank by mean squared latent error on the first four examples. At each depth, rescore the best four on the entire training set. Stop at the first depth with at least 95% exact training accuracy. Break ties by latent error. Otherwise return the best so far. No partial credit for bits. Cache continuous prefixes within a depth expansion.
* Promote the learned E if it passes the training check. Try all programs up to three calls with E available in either orientation. If none passes, fall back to the full primitive search and charge for both attempts. Save the pre-fallback results too.
* Give a strong rival the knowledge that a block of one to three unknown calls repeats with an optional intervening primitive. Try both argument orders for its second use. No E examples. Same screening and fallback. This gives the rival extra structure about F.
* Flat baselines see the same encoded inputs and true endpoints. Fit the existing 96-wide two-hidden-layer ReLU model using Adam, batch min(64,m), learning rate 0.003, 1,024 updates per budget. No operator inputs.
* At 64 labels distill the recovered E into one 96-wide block using 16,384 separate unlabeled triples, continuous targets, 80 epochs, batches of 256, rate 0.003. Compare direct and distilled E, then repeat F acquisition with the student in place of E. Also substitute the student in the recovered F controller without further search.
* Keep test predictions closed until the procedures are fixed. No selection by test accuracy. A high multiplier on F alone does not establish lower total cost or a reduction in labels.
