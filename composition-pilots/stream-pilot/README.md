# Does each new problem get cheaper?

**Yes, when new problems share parts.** Starting with only three neural operations, the learner discovered its own reusable blocks. On a stream containing only 13-step problems, the average search time fell from 32.85 ms for the first 12 tasks to 4.17 ms for the last 12. A fixed solver stayed near 35 ms on the same tasks. The learned blocks saved time in all five streams. Some late tasks still required full search.

The best method used bidirectional search over a growing set of programs. A neural beam search and a small student network both fell short in the first experiment. The experiment measures the cost of finding a program in a small, nearly reversible world. It does not establish a comparable gain in training a language model.

[Cost curve](curve.csv) · [Fresh comparison](fresh-summary.csv) · [Paired differences](paired.csv) · [Two predictions](examples.csv) · [Audit](audit.json)

## Start with the hardest tasks

I removed all 56 introductory tasks and started each stream with the original three operations. Each task had a hidden 13-step rule. The learner saw 64 inputs and target records. It identified a program, verified it and searched its own successful traces for useful blocks. It had no list of these blocks, no intermediate labels and no task-depth signal. It could add at most eight blocks.

Each row below covers 12 tasks per stream and five streams. A task passed if the program returned the correct full 16-bit record on at least 95% of 1,024 fresh cases. A missing program counted as a failure and all of its examples counted as incorrect. The time and work averages include failures.

| Position in stream | Fixed ms/task | Growing ms/task | Growing transitions/task | Solved via library | Passed |
|---|---:|---:|---:|---:|---:|
| 1–12 | 35.28 | 32.85 | 725,748 | 5/60 | 56/60 |
| 13–24 | 35.62 | 6.67 | 121,357 | 52/60 | 59/60 |
| 25–36 | 35.37 | 2.34 | 11,018 | 60/60 | 60/60 |
| 37–48 | 35.34 | 4.17 | 52,732 | 57/60 | 57/60 |

First to last, the growing solver used **13.76 times fewer paired state transitions** and ran **7.88 times faster**. It sped up in all five seeds. Three costly misses in the last group occurred in seed 43. The other four seeds passed all 48 of their final-group tasks combined. The curve has an upturn at the end.

Across all 240 deep tasks, starting cold took 11.51 ms per task and passed 232. The fixed solver took 35.40 ms and passed 229. Starting after the easier curriculum took 3.01 ms per deep task and passed 235. The last figure excludes the introductory tasks. Their costs are included in the next table.

This is an ablation on the same deep problems used in the follow-up. The cold run used one pass per seed. The comparison runs used the median of three passes. [Plan](cold-plan.md) · [Cold starts](cold.csv) · [Code](cold.py)

## Count the whole curriculum

Each of five fresh streams contained 24 four-step tasks, 32 seven-step tasks, 48 thirteen-step tasks and 12 unrelated thirteen-step controls. The full comparison used the same search and examples across three memory policies. Each policy had the same neural transition cache. Times are sums of the median full-stream run for each seed.

| Memory policy | Passed / 580 | Exact records | Transitions | Search and updates |
|---|---:|---:|---:|---:|
| Fixed operations | 565 | 97.22% | 235.52 million | 10.65 s |
| Remember eight recent whole solutions | 565 | 97.22% | 273.30 million | 12.36 s |
| Mine recurring blocks | 572 | 98.41% | 56.79 million | 3.10 s |

Mining saved a factor of **3.44 in elapsed time** and **4.15 in transitions** across the full stream. All five streams were faster, with elapsed factors from 2.81 to 3.70. Seven more tasks passed. No previously passing task failed. The gains include time spent evaluating 2,605 candidate spans, updating the library, attempting unsuccessful calls and falling back to primitive search.

* **Deep tasks that shared blocks.** Time fell from 8.497 to 0.722 seconds, a factor of **11.76**. Work fell from 189.46 million to 6.46 million paired transitions, a factor of **29.32**. Passes rose from 229 to 235 of 240. All 235 used the library.
* **Unrelated controls.** Both methods passed 57 of 60. The extra library search increased time from 1.995 to 2.235 seconds, about 12%. The system had no learned decision rule for when to skip the library.
* **Shared setup.** The original three specialists and parent cost 57.469 GMAC per seed in [fork-pilot](../fork-pilot/README.md). Building forward and reverse tables took another 3.523 GMAC per seed for neural products and decoding and about 0.44 seconds for all five seeds. Adding that table build to both totals gives about 3.14 times faster execution. The original training cost is common to both and outside the timed stream.

The follow-up used fresh streams after seeing the first beam results. It omitted proposal training and student compilation. It used bidirectional search because the primitive baseline had already shown that reverse search was effective. [Follow-up plan](followup.md) · [Algorithm](nested.py) · [Task logs](fresh-scores.csv) · [Repeated timings](timings.csv)

## What the learner invented

In fresh seed 17 the following pieces appeared without labels. The names below are program tokens. The suffix 0 selects control u and 1 selects v. The suffix `.swap` exchanges the two controls throughout a call.

| After problem | Token | Definition |
|---:|---|---|
| 4 | S1 | C0 B1 A1 |
| 8 | S2 | B0 C0 A1 |
| 20 | S3 | A0 C1 B0 |
| 32 | S4 | S3 S1.swap |
| 36 | S5 | S1 S3 |

On problem 57 it found **S5.swap A0 S4**. The expanded sequence was `C1 B0 A0 A1 C0 B1 A0 A0 C1 B0 C1 B0 A0`. These three calls still execute thirteen paired transitions per record through the cache. The saving is in discovering the solution.

| Initial state | u | v | After S5.swap | After A0 | Predicted | Correct |
|---:|---:|---:|---:|---:|---:|---:|
| 28,561 | 39,647 | 38,603 | 11,222 | 40,357 | 64,157 | 64,157 |
| 15,058 | 46,890 | 44,819 | 48,841 | 29,933 | 54,371 | 54,371 |

These are the first two fresh examples. The intermediate values come from replay of the target rule for inspection. The learner saw only endpoints during acquisition. The program got all 1,024 fresh cases right. [All intermediate values](examples.csv) · [Learned definitions](choices-mined-17.json)

## First attempt with neural proposals

The first experiment used different streams and the same frozen checkpoints. I trained a small network on verified traces and synthetic replays. It scored next calls from the previous two calls and pooled current-to-target features. It used 32 hidden units, one-hot regression, and a softmax over available calls. It retrained every eight tasks. The beam retained up to 128 different prefixes. It screened four rows, verified promising candidates on all 64, and stopped after a full layer reached 250,000 paired transitions or 13 calls. An unsuccessful search paid for the bidirectional fallback. The random version used random beam priorities. All arms used the same fallback.

| Policy | Initial hits on 240 deep tasks | Total passed / 580 | Total seconds |
|---|---:|---:|---:|
| Bidirectional primitives only | — | 563 | 9.85 |
| Neural beam, fixed vocabulary | 2 | 563 | 12.76 |
| Random beam, growing vocabulary | 54 | 565 | 10.95 |
| Neural beam, growing vocabulary | 77 | 564 | 10.89 |

Guidance helped the beam find more deep solutions before fallback. The extra work cost more time than the fixed bidirectional solver. Training and running the growing neural proposer took 2.174 GMAC across the five streams. [Initial plan](plan.md) · [Beam and mining code](policy.py) · [Results](summary.csv) · [Per-task data](scores.csv)

### Lazy compilation

I replayed actual invocation counts from the guided run in order. For each new block, I triggered one student fit when past usage could have repaid the cost at uncached neural rates. Counts include attempted search calls even when a candidate failed. Each student used a 96 → 96 → 96 → 32 network, 4,096 teacher examples, 20 epochs and 2,048 verification probes. The break-even calculation includes teacher work, fitting and validation. It does not assume that past demand will recur.

All 40 blocks crossed the trigger. **None met the 99% fidelity requirement.** They matched only 9 of 81,920 full teacher outputs combined. The fit and verification products cost 183.63 GMAC plus teacher lookups. The attempts added 4.13 seconds and would bring the guided total to 15.01 seconds. No student replaced a working program. The CPU executor already had a fast cache. The uncached trigger overstates the case for dense compilation on this CPU.

The [earlier student](../callable-pilot/README.md) had one register, four times the examples and four times the epochs. This test changed multiple variables. It shows that this cheaper recipe failed on the coupled machine. It does not isolate the cause. [Invocation thresholds and checks](jit.csv) · [Distillation code](distill.py)

## Interpretation and methods

1. **World.** The existing neural operations rotate, flip or swap selected switches. They run separately on the two bytes of the state, using the corresponding byte of the selected control. Each network produces a 16-dimensional vector. The decoder chooses the closest byte record and the machine exchanges the low four bits between registers. This fixed coupling and projection are supplied. The old continuous multi-step experiment did not use this projection.
2. **Cache.** Compile all 196,608 one-byte state, control and operation predictions from the neural weights. Form an approximate inverse by taking the first preimage, with zero for missing entries. The two tables use 384 KiB per seed. The learner has no exact simulator table. The finite structure still offers a powerful shortcut. Three seeds have lossless inverse tables. Two have 112 and 4 inverse failures respectively. The network output tables remain fixed throughout.
3. **Structure.** Each stream has three hidden three-operation blocks and four hidden pairs of them. Short and middle tasks add one outside action. Deep tasks place one action between two hidden pairs. Either orientation is possible. Unrelated tasks exclude all planted triples. The generator deliberately favors reuse. The learner knows the maximum depth, two control slots and a hard-coded search strategy. A new program is fixed across all examples of its task.
4. **Mining.** Every four tasks, parse past solutions with the fewest available calls. Count recurring spans of two or three calls, up to seven primitive steps. Treat a global control exchange as equivalent. Require three distinct prior programs and positive estimated token savings after the definition. Promote the best one per update, with both argument orders. The stored definition expands into primitive calls. Before the deep phase the fresh miner had found all 15 possible planted triples across the seeds and 19 of the 20 planted pairs.
5. **Search.** The fresh comparison expands primitives from the input and the estimated inverse from the goal. It matches two training records in the middle. At each length it checks up to 32 distinct matched programs on all 64 training examples. After a miss through raw depth seven it tries up to five calls in the extended vocabulary before resuming primitive search through 13. The full raw length cannot exceed 13. The held-out test is separate. No test example enters promotion or selection.
6. **Cost.** One paired transition updates both registers in one direction for one example. It performs two learned byte lookups. The count includes search and verification. Elapsed times include array operations, fallback, mining, replay and training where used. They exclude generating tasks, saving logs, scoring test cases and the common setup listed above. A GMAC is one billion dense multiply-accumulates. The fast lookup counts are not dense MACs. No reduction in required label count was tested.

The next test should vary the fraction of unrelated tasks without revealing it to the learner. The current policy pays for a library attempt even when it has little chance of helping. A second useful test is a many-to-one world where inverse search loses its advantage.

## Verification and reproduction

A separate [replay](audit.py) recomputed all 983,040 one-byte decisions in double precision, checked all 4,403,200 stored prediction entries using an independent register implementation, verified training and test separation within each task and checked all 160 promotion events against past solutions. It also replayed the 40 student networks. It reuses the split generator. The audit is local. Hash files provide a consistency check. [Audit totals](audit.json)

Run from this directory with the sibling `fork-pilot` present. Python 3.14.6 and NumPy 2.4.1 were used. Check the saved hashes before training. Training overwrites outputs. Use a copy to repeat the experiment. Runtime measurements will differ.

```sh
shasum -a 256 -c plan.sha256 selected.sha256 followup.sha256 confirmation.sha256 cold-plan.sha256 cold-selected.sha256 results.sha256
python3 -B audit.py
```

To fit and evaluate from the saved upstream models in a copy, run the following commands.

```sh
python3 -B engine.py
python3 -B run.py
python3 -B score.py
python3 -B distill.py
python3 -B nested.py
python3 -B -c 'from score import report; from nested import ARMS, SHIFT; report(ARMS,"fresh-",SHIFT)'
python3 -B cold.py fit
python3 -B cold.py score
python3 -B compare.py
python3 -B audit.py
```
