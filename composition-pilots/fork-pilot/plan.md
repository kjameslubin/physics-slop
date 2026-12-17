# Fork test | fixed design before training or scoring

Does sharing a learned internal representation help independently trained neural modules compose? Compare against shared initialization alone, independent cores with cheap alignment, and a single joint network. The test is language-free. The program, operator order, object slots and boundaries are given. The system must learn what the operators do.

## Machine

Each record holds eight binary switches. A fixed 16-channel sensor mixes the eight signed bits and eight adjacent products through one invertible orthogonal matrix. Every learner sees the same sensor. A step reads the current record and a fresh control record. A rotates the current bits left or right depending on the low control bit. B flips exactly the bits specified by the control. C swaps the members of each adjacent pair if its even-numbered control bit is set (bit numbers start at zero). All three operations are reversible given their control. A program mixes these operators, with each block of three a random permutation. The only state shared between steps is a predicted 16-number vector. There is no reset or access to gold intermediate states in the primary comparison.

Use all 256 object patterns for interface training. Train a small neural encoder to recover the eight switch values through a learned linear decoder. Freeze its 16-dimensional hidden representation, centered and scaled globally. Train three separate two-hidden-layer networks from fresh initial weights on one-step transition pairs. They predict the next record in that representation. No specialist receives mixed programs or multi-step supervision. Score by the closest valid code at the requested end step. Also test snapping to the closest valid code between steps as a separate condition.

## Splits and comparisons

For each of five seeds, fit one parent and its three specialists on the same fixed transitions. Train on 16 randomly chosen controls per current state per operator, 4,096 pairs per operator. Every true test transition uses a control excluded at that state for that operator. Use the same 2,400 programs and initial states across all arms. Evaluate exact eight-bit correctness after 1, 3, 6 and 12 steps. The primary endpoint is six steps. Report per-seed values. Do not use test outcomes to choose hyperparameters.

* Shared trained parent. Branches are trained separately and connected without tuning.
* Shared frozen random parent before any training. Use the same specialist initializations, data, schedule and final nearest-code scoring.
* Independent trained parents. Cross the five trained families cyclically to preserve the exact same specialists in aggregate. A from seed i, B from i+1, C from i+2. First try no map. Then fit affine least-squares maps between each pair with nested sets of 8, 16, 32, 64 and 256 corresponding unlabelled records, no program labels. Also test decoding to the public record ID and re-encoding between specialists.
* Separate specialists trained directly on the common raw sensor and on an ideal explicit bit representation. Explicit bits are a privileged comparison.
* Monolithic from scratch. One network with an operation indicator trains on all the same single transitions, using the raw sensor. Evaluate both active-width matched and total-parameter matched versions, the latter also at a similar multiply budget. Include a joint active-width model on the trained parent representation.
* Causal control. Replace the first intermediate state by a different example's prediction and compare with the true program. Report a no-change baseline.

Primary comparisons are paired contrasts of the shared trained parent with the shared random parent, independently trained modules and the monolithic model. Record build and inference costs separately. Count dense training matrix products including the encoder plus printed CPU time. Count anchors as paired observations at integration. No estimate of a 10× or 100× training advantage from search depth alone.

## Settings

Use seeds 17, 29, 43, 61, 83. ReLU, Adam, full-batch 600 updates for the interface, 120 epochs with batch size 256 per specialist (1,920 updates). Specialist widths 96, joint widths 96 and 180. Save outputs from identical schedules. Report the wide joint model at 40 and 120 epochs. The activation and parameter budgets are approximate. Report the exact counts. Include both full and snapped scoring. Timing excludes generation and result serialization. The no-tuning rule applies to the original endpoints.
