# Can learning E make F cheaper to discover?

**Yes, when F reuses E.** With a library of three trained neural operations, a discrete controller learned a reusable three-step operation E. A second controller discovered how to call E twice with different arguments. Across 30 follow-up runs, it got 122,297 of 122,880 fresh records right (99.53%). It received only the starting inputs and the correct final record for each training example.

The strongest comparison depends on the metric. Reuse took **10.0 times less arithmetic** than finding the repeated block within F and **2.12 times less** than a competitor that cached all 256 possible states. Including the cost of discovering E reduces these factors to **7.53** and **1.60**. Both competitors used the same frozen neural library.

This is a result about the incremental cost of program search. The experiment supplied the operation boundaries, two control slots and a task with repeated structure. The system did not discover the interface. It did not need fewer F labels. The cost of F with E still exceeded the cost of E itself.

[Follow-up results](challenge-summary.csv) · [All tasks](challenge.csv) · [First experiment](summary.csv) · [Examples](examples.csv) · [Verification](audit.json)

## What the learner did

The world has 256 records. Each record represents eight switches. A trained encoder represents each record with 16 real numbers. We used the learned shared representation from [fork-pilot](../fork-pilot/README.md) and its frozen neural operations A, B and C. A rotates the switches, B flips selected switches and C exchanges selected adjacent pairs. The controller has no access to those rules.

Each example supplies an initial record x, two control records u and v, and a final answer. The controller searches for a single program per task. It selects the operation and the source of its control. Stopping acts as identity. It never gets a sequence label or an intermediate target. The selection method is discrete enumeration, with no gradient through the call decisions. There is no input-dependent branch. The networks pass continuous values between calls and decode only the final record during execution.

On the first task all five seeds learned the following programs. The argument order on the second call matters.

```text
E(x,u,v) = B(C(A(x,u),v),u)

F(x,u,v)
    h = E(x,u,v)
    h = C(h,u)
    return E(h,v,u)
```

A suffix 0 on a primitive selects u and 1 selects v. E0 takes u,v and E1 takes v,u. The raw F program is `A0 C1 B0 C0 A1 C0 B1`. The controller with E discovered `E0 C0 E1`. Replacing E1 with E0 at evaluation reduced accuracy from **99.37% to 1.42%**. Omitting the second E left **0.26%** correct.

### What counts as a correct prediction?

The decoded record must match **all eight switches**. One wrong switch gives zero credit. Uniform guessing gives 1/256, or 0.39%. Each row below comes from the first seed at 64 labels. The first two are consecutive test rows. The last two show errors, selected to expose different behavior.

| Test row | x | u | v | Correct | Nested E | Distilled E | Direct network |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | 7 | 68 | 42 | 195 | 195 | 195 | 224 |
| 1 | 208 | 153 | 78 | 50 | 50 | 50 | 212 |
| 184 | 136 | 108 | 185 | 61 | 61 | 63 | 98 |
| 1064 | 17 | 4 | 197 | 69 | 197 | 69 | 27 |

For the first row the simulator goes from 7 to 199 after E, then to 203 after C, then to 195 after E with reversed arguments. Only the final answer was a training target. [Examples with all simulator steps](examples.csv)

## Stronger comparisons on fresh tasks

After the first run, I gave the repetition baseline a cache for shared prefixes and added a finite-state competitor. I also reduced unnecessary full training checks for all methods. This is a separate follow-up. Within each of five seeds, all six permutations of A, B and C defined E. Each permutation got a random pattern using both controls. F used E, one random call, then E with reversed arguments. The middle call could not match either neighbor. This gives 30 task and seed pairs within one favorable family. Each used 64 labeled examples per learned task and 4,096 fresh tests. All four methods passed 95% on all 30 runs.

| Method for F | Correct | Accuracy | GMAC per search | Elapsed ms |
|---|---:|---:|---:|---:|
| Search primitive programs through length seven | 122,311 | 99.54% | 18.5912 | 300.62 |
| Search for a repeated block with unknown contents | 122,297 | 99.53% | 0.5663 | 21.13 |
| Cache the predictions for all 256 states | 122,307 | 99.53% | 0.1203 | 30.63 |
| Call existing E | 122,297 | 99.53% | 0.0567 | 2.04 |
| Learn E first, then F | 122,297 | 99.53% | 0.0752 | 2.84 |

The last row includes 64 additional labels for E. Each other row uses 64 F labels. Reported times are means of short, local CPU runs. They include Python and array operations in search. They depend on implementation. The table method does more indexing and sorting than the short program search. Its arithmetic and timing ratios differ substantially.

* **Repeated block** knows that the answer can be a block of one to three operations, an optional intervening call and the same block with unchanged or reversed arguments. It does not see E labels. It shares all prefixes. It made exactly the same predictions as the nested controller.
* **Finite-state cache** runs the six possible primitives for every possible input state for each of the first four training rows. It decodes those predictions and searches the resulting tables. It gets no exact transition rules. The final training checks and test runs use the continuous neural networks. It differed from the nested method on 112 answers. This method depends on a small known dictionary.
* **Nested calls** can use any of eight calls and stop after up to three calls. They can execute up to nine underlying transitions. On a training failure the algorithm pays for an additional primitive search. All 30 runs recovered the planted program. Unrestricted search recovered it literally in 22 runs. Different programs can implement the same rule.

The cost of the original encoder and three neural operations was 57.4685 GMAC per seed. Including that once for a single E and F gives 57.544 GMAC, against 57.589 GMAC for learning F directly with the state cache. This is about **0.08%** of total cost saved. The original library would have to serve many tasks for incremental savings to dominate. Even with E available, learning F cost 0.0567 GMAC against 0.0185 GMAC to discover E. This does not establish a declining absolute learning cost.

[Follow-up plan](challenge.md) · [Code](challenge.py) · [Individual results](challenge.csv)

## First experiment and negative control

The first experiment used one fixed E and F across five learned libraries. Tests used 4,096 fresh rows per seed. For the unrelated task G, the simulator used the same counts of operations and control arguments in a different order, `A1 B0 C0 A0 C1 B1 C0`. Each run used different input triples for E, F, G and distillation. Each budget used a prefix of the same training set. Individual switch values and primitive transitions can recur. The experiments test new combinations of known items.

| Labels per task | Direct network on F | Primitive search | With E, including fallback |
|---:|---:|---:|---:|
| 4 | 0.41% | 99.37% | 99.37% |
| 8 | 0.38% | 99.37% | 99.37% |
| 16 | 0.39% | 99.37% | 99.37% |
| 64 | 0.40% | 99.37% | 99.37% |
| 256 | 0.50% | 99.37% | 99.37% |
| 1,024 | 0.57% | 99.37% | 99.37% |

There was **no measured label saving** relative to primitive search. Both methods already worked at four examples. Each example has 256 possible outcomes. Four examples can be highly informative for a constrained program library. At 16 E labels one seed scored 15/16 and narrowly failed the 95% promotion rule. The run paid for full search. The four-seed pre-fallback diagnostic excludes that run. The headline includes it.

At 64 labels, trying E on G first achieved only **1.74%** accuracy. All five runs fell back. They reached 99.62% at 18.756 network GMAC versus 18.674 for primitive search alone. The library added overhead when the task lacked the motif.

The initial search screens all programs at each length on four endpoints. It keeps the four lowest latent errors, verifies each on all training rows and stops at 95% exact accuracy. At 64 labels F cost 18.674 network GMAC over 335,923 candidates, 1.391 for the initial repeat search and 0.090 for 585 candidates with E. The initial repetition method repeated some prefix computations. Use the follow-up for comparisons. In the follow-up, at least three of four screening records must match before full verification. It stops on the first passing program and checks remaining shortlisted candidates if none passes.

[Plan](plan.md) · [Search code](learner.py) · [Training](learn.py) · [Simulator](tasks.py) · [Scoring](score.py) · [All original scores](scores.csv)

## Can E become a single fast operation?

On the initial pair, the student learned from continuous E outputs on 16,384 additional unlabeled input triples. It used two ReLU hidden layers of width 96 and a 16-dimensional output. I trained for 80 epochs in batches of 256. Repeating the student training reproduced the stored weights within tolerance. A separate exploratory comparison gave the same architecture exact answers for E or F on the same 16,384 inputs with the same initialization and training schedule.

| Method | Task | Right out of 20,480 | Accuracy | Forward MACs |
|---|---|---:|---:|---:|
| Execute learned E | E | 20,456 | 99.88% | 41,472 |
| Student trained on learned E | E | 20,380 | 99.51% | 15,360 |
| Direct network with 16,384 true E labels | E | 20,401 | 99.61% | 15,360 |
| Execute F with nested E | F | 20,351 | 99.37% | 96,768 |
| Execute F with distilled E | F | 20,196 | 98.61% | 44,544 |
| Direct network with 16,384 true F labels | F | 2,208 | 10.78% | 15,360 |

Replacing both E calls reduced F forward arithmetic by 54.0%. That cost 0.76 percentage points of accuracy. It changed 381 predictions (1.86%). Searching again with the student available recovered the same controller in all five runs. Distillation added 15,568 parameters while the original three operations remained available. It compressed execution and increased total storage.

Generating teacher outputs and fitting the student cost 55.04 GMAC per seed. At 52,224 MACs saved per F execution, the arithmetic breaks even after approximately **1.05 million F executions**, ignoring the accuracy difference. The direct networks in the first experiment used 1,024 Adam updates with batches up to 64. The additional exact-label control used 5,120 updates. These are results for one architecture and optimizer. No search over architectures was performed.

[Matched training check](dense-check.py) · [Exact-label results](dense.csv)

## Accounting and verification

One GMAC equals one billion multiply-accumulate operations. Count each primitive as 13,824 forward MACs per record, each dense student as 15,360 and each nearest-record comparison across the full dictionary as 4,096. Training counts the forward matrices and both backward products where needed, excluding the gradient of the input. The follow-up table includes dictionary comparisons. The first experiment records network and dictionary work separately in `gmac` and `decode_gmac`. Costs include all calls inside E, failed searches, verification and training for the indicated method. Evaluation, simulator labels, optimizer arithmetic, activations, memory movement, sorting and other scalar work are outside the GMAC totals. Costs are per chosen procedure. Saved predictions from different budgets can duplicate one another. They do not represent independent trials.

[Audit code](audit.py) decodes with double precision and a separate forward implementation. It uses explicit switch arrays to check the simulator. It checked 1,548,288 primary and 614,400 follow-up prediction entries. One prediction changed, on a direct F network with 16 labels. Both values were wrong. No score changed. The audit reuses the split generator. It is a local consistency check. The hashes record local files and selections and do not provide independent timestamps.

### Reproduce

Run in this directory with Python and NumPy. Keep the sibling `fork-pilot` directory. The run used Python 3.14.6 and NumPy 2.4.1. Check the saved files before rerunning. Training scripts overwrite the corresponding choices and measurements. Timing and output archive bytes may vary. Use a copy of this directory for a new training run.

```sh
shasum -a 256 -c plan.sha256 selection.sha256 challenge.sha256 confirmation.sha256 results.sha256
python3 -B audit.py
```

For a full run in a copy, use the following commands.

```sh
python3 -B learn.py
python3 -B score.py
python3 -B challenge.py fit
python3 -B challenge.py score
python3 -B dense-check.py
python3 -B summarize.py
python3 -B audit.py
```

## Next test

Give the learner a stream of tasks without identifying E or announcing which tasks will reuse it. Let it propose reusable blocks from solved traces. Charge for mining, failed proposals, storage, search and execution. Compare cumulative cost against the best cache and repetition baseline on a fixed unseen stream. Vary the fraction of tasks that reuse earlier blocks. That would measure when a growing library pays for itself.
