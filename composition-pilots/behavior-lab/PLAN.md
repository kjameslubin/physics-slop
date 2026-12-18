# One observable in a real editor

**Question.** Does reuse of learned cursor motions reduce the number of examples needed to predict a new command? Can the learner choose better probes from the same pool?

The teacher runs local GNU Emacs in a new text buffer. Its only observation is the final cursor offset after a private command or sequence. Each request starts from a specified buffer and offset. There is no source, command name, intermediate trace, text mutation, persistent editor history or user configuration in the observation. At a movement error, keep the position reached and stop that sequence. Use printable ASCII, tabs and line feeds only. The learner may compute freely on earlier experience. It cannot consult any editor during prediction.

## Fixed first comparison

- Ten prior motions, each with 1,024 labeled states. Fit a shared neural network to predict a position for each motion. Make the argmax of each head a callable operation. No human-written motion implementations in the solver.
- Twenty new tasks. Eight are pairs of prior motions, four have three or more steps, eight are native motions omitted from training. Score families separately. Use the same tasks and cases in every arm. Inclusion in a family does not guarantee minimal program length.
- Each task starts over with no labels. Reveal at most eight answers, each for one of 32 fresh inputs. The first eight in random order define the passive control. Active selection maximizes disagreement among the currently weighted program predictions. Both use the same pool. No feedback on test cases.
- At 0, 1, 2, 4 and 8 answers, predict 48 fresh states and 32 longer states per task. Measure mean negative log probability of the correct cursor in bits, and exact cursor accuracy. Also count perfect tasks for the single leading program. An exact pass means every sampled case passed.
- Compare position prediction from a new linear head using raw features or a frozen learned representation, without search. Compare a library of ten individual motions with all one- and two-call programs, and compare active against passive choice for this larger library. Include unchanged cursor and uniform-position controls. Make no test-dependent changes to the first comparison.
- Primary contrasts at eight answers on ordinary states are composition versus single calls for pairs, and active versus passive for all three groups. Check longer states separately. No claim of time savings. Report the prior training cost, oracle calls and probe selection work. The teacher can calculate outcomes in batches. Only charged observations reach the learner.

One author constructed the benchmark and the solver. The interface enforces a data split by construction, without security isolation. This is a pilot. Any further architecture choice requires another set of hidden tasks for confirmation. Keep AWK and the previous labs out of all fitting, selection and grading.
