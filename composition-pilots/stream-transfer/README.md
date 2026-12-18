# When do executable loops help search?

**The old loops made hard programs discoverable under a fixed breadth-first budget. Improving the search over the smaller language removed most of that advantage.** A simple handwritten filter was competitive. The experiment measures search and generalization on bounded text pipelines. It does not show that a larger vocabulary makes learning cheaper in general.

[Protocol and changes](protocol.md) · [Search evidence](blind.json) · [Programs and held-out results](validation.json) · [Probe comparison](questions.json)

## One executable example

Take a file and three strings. Count lines containing all three, in any order. In one run the search found the following program from eight input and output examples. It received the arguments and output bytes, without the command string or intermediate values.

```text
grep(arg0) → grep(arg1) → grep(arg2) → wc
```

This program matched the Unix pipeline on 48 fresh inputs. The ten-operation raw witness is below. The raw search did not discover it within the blind budget, including the extended run.

```text
arg0 has keep   arg1 has keep   arg2 has keep   countLF
```

For the first fresh input, the four calls returned 5. The old interpreter performed 306 primitive steps, 283 inside its mined loops, and made 91 record requests including end-of-stream requests. The two-filter version used three calls and returned 13. The original program's learned loops actually ran. The [adapter](world.py) hands the prior program an in-memory stream. It invokes the prior [loop interpreter](../observed-ops/vocabulary.py) on reaching a learned trigger and the old action table at the edges. The old wc output becomes an integer. The prior neural network is not needed to run those loops.

## Comparison

Each number below counts verified solves out of **ten tasks in three matched operator orders**. These are repeated searches on the same ten tasks. A candidate must match all 48 fresh outputs for that task. There are 24 generated, eight edge and 16 Python standard library inputs. The same eight generated demonstrations were used for every task. All measured runs used macOS.

| Search | 35 primitives | Add old programs | Add direct filter |
|---|---:|---:|---:|
| Breadth first | 13 | 26 | 28 |
| Beam with learned score | 9 | 24 | 23 |
| Beam with hand-written score | 13 | 28 | 28 |
| Hand-written score, cache invalid types | 13 | 28 | 28 |
| Hand-written score, finish expressions first | 21 | 15 | 21 |
| Hand-written score, both changes | 27 | 27 | 27 |
| Learned score, both changes | 19 | 22 | 19 |

In the blind learned-library column, 19 of 26 successes executed a mined loop at least once on the held-out set. The remaining successes used only the base language. The other control adds three direct filters, one for each argument. It supplies a useful operation by hand and avoids the old interpreter's overhead. The learned library adds eight choices including first-match and identity calls. The languages differ in both breadth and implementation cost.

**What did the tie hide?** The hand-written beam with both changes missed the three-filter count in all three orders, with or without the library. The ordinary hand-written beam with the library solved it in all three, but missed an exclusion task twice. Finishing partial expressions first helped one representation and sometimes hurt another. No automatic rule for picking a strategy was trained.

### Cost and controls

- The blind search shares a queue across ten output targets. It tries 140,000 extensions per order, charging invalid types and merging states with equal intermediate values on all eight demonstrations. The median elapsed times were 0.50 s for primitives, 1.42 s with learned calls and 0.48 s with direct filters. Raising the primitive budget to 450,000 took a median 1.60 s and produced 15/30. These are local timings. The shared queue cannot use target-specific guidance.
- The beam searches each target separately, keeping 16 states at a depth, with a 12-operation limit and 10,000 attempted extensions per target. The hand-written score uses output overlap and count agreement. The [neural scorer](guide.py) has 289 parameters. It trained on 6,480 examples generated from separate streams using at most one filter, with no compound target labels. It scores intermediate results, not action names. It lost to the simpler score. The two searches use different budgets and cannot be compared by solve counts alone.
- The follow-up controls came after the initial fits and before holding the outputs against fresh files. An argument bound to a stream and a Boolean mask cannot render a final answer. The initial scorer used their underlying rows. The follow-up first lets them produce a renderable value. The type cache learns invalid type-operation pairs through attempted executions. Subsequent skips are counted separately. Both controls were repeated individually. With both off, the new code reproduced all 90 original hand-scored outcomes and work records.
- The three-filter program costs ten raw operations and four library calls in this language. We did not pad the primitive route to produce a twelve-to-three example. The ten tasks intentionally favor filtering. Input is already segmented into LF records. Higher-order control, open-ended discovery, error handling and discovery of the original file-reading loop remain outside this pilot. The overall language is a functional pipeline language with runtime value types. It has no task-specific event or action list.

[Task definitions and raw witnesses](tasks.py) · [Breadth-first search](search.py) · [Extended search](extended.json) · [Beam](directed.py) · [Follow-up controls](controls.json)

## A cheaper way to ask a question

I proposed one input for the old seven literal-count programs after reading their definitions and the earlier results. It is an informed suggestion, not a blind model benchmark. The pattern is `x`. There is no newline after the third line.

```text
xxa
axxx
axxxxb
```

The candidates predicted 3, 5, 7 or 8. The real command returned 3 with status 0. Two equivalent candidates survived. Executing the seven candidates cost 103 VM steps plus a single oracle request. This excludes my inference, recovery of the seven programs and a proof of equivalence. The old exhaustive selection used 3,599,000 VM steps including a second sweep checking for residual disagreement. My example has 15 bytes, beyond the old generator's five-byte limit.

[Random sampling](questions.py) drew 100 batches for each of 1, 8 and 32 proposed inputs under the old alphabet, length range and pattern set. Selecting the best split from 32 cost a median 2,172 VM steps and left the same two candidates in 27 of 100 trials. The median remaining count was three. A separate local Qwen proposal could not run because the local inference service could not start. No independent LLM performance is claimed.

## Replay

Use Python 3.14 and NumPy with the neighboring observed-ops and grep-count artifacts. Running the following replaces the pilot's own outputs. The old experiments are read-only dependencies. No personal files or live sessions are observed.

```sh
python3 -B compare.py
python3 -B extended.py
python3 -B directed.py
python3 -B complete.py
python3 -B controls.py
python3 -B validate.py
python3 -B questions.py
python3 -B check.py
```

Use only `check.py` to verify saved fits, totals and control equivalence. Use `validate.py` to rerun all unseen cases against installed grep, sort, uniq, wc, awk and head. The count output removes platform-specific padding. Only stdout is scored. Inputs, runtimes and tie ordering can vary by environment.
