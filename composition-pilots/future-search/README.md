# What did the search learn?

**Three learned calls let the search solve 20 of 48 new tasks, up from 17.** On the second ordering the change was 18 to 20. A person who picked three similar calls got 19 and 20. All three repeatable wins came from one operation, finding the second distinct row in sorted order. The evidence for a useful shortcut is stronger than the evidence for automatic selection.

The new calls also reduced search time. The first run took 593 ms across all 48 tasks instead of 758 ms, including failed attempts. Screening the calls cost 21.46 seconds. That expense did not pay for itself in this test.

## Follow one decision

Task 32 asked for the second distinct row, in byte order, that contains argument 2. Search saw six examples and three argument values per example. It had to infer the operation. In the first example, the arguments were `vine`, `sand`, and `brick`. These were the rows that contained `brick`, in input order.

```text
vine sand brick
vine ink dock brick
mint brick blue blue plum sand
sand dock brick
sand dock brick
brick amber vine
```

The correct output was `mint brick blue blue plum sand`. The inferred program was

```text
arg2 has keep  →  [unique sort]  →  dropfirst  →  first
```

Brackets mark a call learned from past solutions. It runs both operations. The search keeps eight states at each depth. If it did the two operations separately, the filtered, distinct, sorted rows ranked **36th of 175** at depth 3. The search discarded them and spent all 1,600 proposals. When the two operations formed one call, the same rows ranked **3rd of 220** at depth 2. Their score was unchanged. The competing states had changed. The search finished after 881 proposals in 14.53 ms. The program passed all 20 checks.

| Task | State under consideration | Primitive rank | Rank with calls | Effect |
|---|---|---:|---:|---|
| 32 | Keep matching rows, deduplicate and sort | 36 | 3 | Solved |
| 34 | Reject matching rows, deduplicate and sort | 25 | 7 | Solved |
| 35 | Deduplicate and sort before filtering | 12 | 2 | Solved |
| 42 | Reject matches for argument 0 | 8 | 9 | Lost |

In task 42 the new call `unique left unique length` ranked fourth. It displaced a useful first move. Task 7 changed for a different reason. The first search returned only the last match. The new search found a correct first fit. This gain disappeared with the second ordering. [Recorded ranks and competing programs](audit.json) come from a replay of the primary order. The replay checked the original decisions and work counts.

## Frozen test

Each task has **six demonstrations** and **20 independent checks**. Success requires exact standard output on all 26. A false fit matches the six and fails at least one check. Search stops at the first fit, with no feedback from the checks. It can also run out of proposals. The 60 ms deadline applies to search only. We measure elapsed wall time on the same local CPU. Each cell counts distinct tasks out of 48.

| Ranking rule and available calls | 1 ms | 3 ms | 10 ms | 25 ms | 60 ms | 120 ms | False fits at cap | No fit at cap | Second order at 60 ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Blend, primitives | 0 | 0 | 0 | 17 | 17 | 17 | 17 | 14 | 18 |
| Blend, mined calls | 0 | 0 | 8 | 20 | 20 | 20 | 19 | 9 | 20 |
| Blend, same calls by action table | 0 | 0 | 8 | 20 | 20 | 20 | 19 | 9 | 20 |
| Blend, hand-picked filters | 0 | 0 | 0 | 15 | 15 | 15 | 17 | 16 | 16 |
| Blend, hand-picked deduplication | 0 | 0 | 4 | 19 | 19 | 19 | 17 | 12 | 20 |
| Review heuristic, primitives | 0 | 0 | 1 | 15 | 15 | 15 | 16 | 17 | 16 |
| Review heuristic, mined calls | 0 | 0 | 8 | 19 | 19 | 19 | 15 | 14 | 18 |
| Neural only, primitives | 0 | 0 | 0 | 5 | 6 | 6 | 19 | 23 | 7 |
| Neural only, mined calls | 0 | 0 | 4 | 9 | 9 | 9 | 14 | 25 | 10 |

The 60 ms counts also equal the results at the full proposal cap. The three interleaved repeats agreed on every 60 ms result. The primary ordering uses seed 1009. The second uses 2017 on the **same problems**. Both change the order of primitive choices, including tie breaks. [All curves, all 13 configurations and both orders](scores.json) include per-repeat counts. The raw records include [order 1009](test-1009.json) and [order 2017](test-2017.json).

### Where the changes occurred

There are eight reserved families, two operation patterns per family and three rotations of the argument positions per pattern. The resulting tasks share structure. The test is too small to establish a general gain. The program patterns were designed in advance, with no pattern repeated across development and test after argument normalization.

| Family, six tasks each | Primitives | Mined | Hand-picked deduplication | Primitives, second order | Mined, second order |
|---|---:|---:|---:|---:|---:|
| Include and exclude | 2 | 2 | 2 | 2 | 2 |
| Select a column, then filter | 0 | 1 | 0 | 0 | 0 |
| Split into words, then filter | 0 | 0 | 0 | 1 | 1 |
| Discard an end row before filtering | 1 | 1 | 1 | 1 | 1 |
| Change case before filtering | 3 | 3 | 3 | 3 | 3 |
| Second distinct row from either end | 0 | 3 | 3 | 0 | 3 |
| Use three arguments | 6 | 6 | 6 | 6 | 6 |
| Exclude, then change case | 5 | 4 | 4 | 5 | 4 |

With the ranking family removed after the experiment, the score is 17/42 for both methods, then 18/42 for primitives against 17/42 with mined calls. Search still takes less time on those 42 tasks. The totals are 614.5 versus 492.0 ms, then 634.5 versus 506.1 ms. These times include early failures.

### Why the network result matters

The earlier [independent review](../stream-transfer-review/README.md) identified a shortcut in the labels. This run gave the network only **unfinished** states. For each sampled next move it measured whether a further search could finish the problem. Each continuation had the same limits of 144 additional proposals, width 3 and five layers. A wrong fit scored zero. The two targets were verified success and verified success discounted by the fraction of the proposal budget used. The discount was at most 80 percent.

* A search with the review heuristic found 53 verified solutions in 68 prior tasks. The sampler used prefixes of these solutions and the starting state of unsolved tasks. It sampled up to eight distinct unfinished alternatives, including known continuations when available, high-ranked moves and random moves. It tried 188,767 proposals in 1,568 continuations. Of these, 260 succeeded, 21 gave a wrong fit and 1,287 found no fit.
* The network had 21 input features, 32 hidden units and 770 trainable parameters. Features describe counts, overlap, endpoints and other properties of the six demonstration states. The scorer cannot see program text, family names, future states or check data. On 368 branches from a reserved subset of history tasks, its success output had a ranking AUC of 0.963 versus 0.842 for the heuristic. This measures how often a positive example ranks above a negative one, counting ties as half. It does not measure the probability of solving a task.
* The network was then fitted to all 1,568 labels. Search used its **discounted** output. On 18 separate calibration tasks the review rule solved 12, the network solved 13, and the blend solved 14. Calibration selected the blend, which adds twice the discounted output to the review score. The neural rule alone solved only 6 of 48 new tasks with primitives. The targets describe short continuations under the review rule. Using the network repeatedly in a different search on new task families is a harder test.

### Which calls earned a place

The miner extracted repeated sequences from verified programs, replaced argument names with slots in first-use order, and recovered observed bindings. It saw 81 templates. Forty bound proposals met recurrence and compression requirements. It tested the first ten in priority order against the current library on the same 27 fresh validation problems. Promotion required at least as many solves and over 2% more solves per charged second.

| Accepted call | Validation solves before and after | Relative throughput change |
|---|---:|---:|
| `unique length` | 19 → 20 | +17.1% |
| `unique sort` | 20 → 20 | +4.3% |
| `unique left unique length` | 20 → 20 | +3.8% |

None of the argument-bound candidates passed. The third call has a redundant initial deduplication. We kept the selected definition unchanged. The last two selections depend on small timing differences. Repeatedly using one validation set can also bias selection. Fourteen of the 20 successful primary programs actually called a selected operation.

The first hand control exposes three literal filters, one per argument. The grammar already completes each filter in one proposal. After seeing validation, before the test freeze, we added a stronger hand control using the next three entries on the original list, `unique sort`, `left unique` and `right unique`. It shares the most useful operation. The comparison provides little evidence that automatic selection beats a reasonable human choice here.

### What changed in the executor

All configurations keep the 35 original primitives. The supplied grammar completes legal operand and predicate chains before scoring, giving 47 record expressions and five integer expressions. Extra calls go first. The learner uses a beam of eight, at most eight layers and 1,600 complete expression proposals per task. Each proposal runs on all six demonstrations. Equal states on those demonstrations share one search entry. This can remove a different program that would generalize better.

The three selected calls have no corresponding old event policy. For them we compared direct execution with a program counter that reads the same actions from a table. **All 288 paired outcomes** across rules, orders and tasks had identical programs, decisions and work counts. This checks whether the implementation affected the result.

We also tested the actual earlier learned loop and earlier event table with the same three literal filter calls. Both matched all 48 decisions of the hand-filter control and solved 15. The loop ran 44,442 times over three repeats. Both engines performed 2,351,379 VM steps, with the same 801 direct fallbacks on records that cannot cross the old byte interface. The search totals were 1,004 ms with loops and 973 ms with the table. The original cross-file assertion compared Python tuples with JSON lists and stopped. [The replay adapter](replay_legacy.py) converts both sides to JSON arrays before the unchanged equality checks. The frozen code and main results were untouched. [Legacy measurements](legacy.json)

## Costs

| One-time work | Elapsed time |
|---|---:|
| Prior solution discovery, 100 attempts | 1.584 s |
| Continuation sampling and verification | 2.697 s |
| Diagnostic network fit and evaluation | 49.4 ms |
| Final network fit | 31.5 ms |
| Mining and ranking calls | 0.45 ms |
| Scorer calibration | 1.948 s |
| Paired screening of ten candidates | 21.460 s |
| Prior Unix spot checks plus calibration and screening setup | 0.816 s |
| Final Unix reference checks on 1,248 examples | 9.337 s |
| Timed comparison, 13 configurations, two orders, three repeats | 60.927 s |
| Separate old loop and table comparison, successful replay | 6.260 s |

These are stage timers. They exclude process startup, file serialization outside the timers, exploratory checks, aborted attempts and the subsequent audit. Calibration and screening include repeated controls and checks. There was no GPU job. Docker access was blocked, so this used local macOS tools with generated bytes and allowlisted Python standard-library text. Python 3.14.6 and NumPy 2.4.1 were used.

| Blend, primary order | Proposals | Primitive steps | Search ms | Actions inside search ms | Scoring inside search ms | Verification ms | Solves per charged second |
|---|---:|---:|---:|---:|---:|---:|---:|
| Primitives | 49,303 | 621,636 | 757.7 | 523.7 | 197.8 | 53.7 | 8.02 |
| Mined | 38,696 | 492,246 | 592.6 | 406.4 | 158.9 | 64.1 | 10.48 |
| Same calls by table | 38,696 | 492,246 | 592.0 | 406.5 | 158.2 | 63.9 | 10.48 |
| Hand-picked filters | 50,988 | 659,610 | 795.9 | 568.8 | 191.6 | 53.8 | 6.80 |
| Hand-picked deduplication | 40,958 | 513,930 | 609.0 | 427.5 | 153.0 | 59.8 | 9.60 |

Search is the sum of per-task median elapsed times, including failed attempts. Actions and scoring are components of search. The remainder includes state lookups, comparisons and control. Verification is separate. Primitive steps count the expanded body on all six demonstrations. The first-order total across the three repeats ranged from 755 to 770 ms for primitives and 590 to 596 ms for mined calls. In a separate audit, one replay of all successful expanded programs over all 20 checks per task took about 25 ms for 17 primitive solutions and 28 ms for 20 mined solutions.

The screening metric **charges every miss 60 ms**, even if an incorrect solution stops early. It charges actual fit time for a success. This prevents quick failures from inflating throughput. The values 8.02 and 10.48 use that convention. A separate calculation uses actual search time. Saving 165 ms per 48 tasks would offset the screening cost alone after about 6,200 comparable tasks, assuming the same mix and timings. That projection excludes changes in accuracy, verification and future library maintenance.

## The largest remaining error

The selected system failed 28 primary tasks. It stopped on a wrong answer in 19 and ran out of search in nine. A single additional random generated check exposed only five of the 19 wrong fits. The full set of 12 generated checks exposed 14. The six source files exposed 17. The two sets overlap and differ in size and content.

On task 6 the scorer accepted a suffix test instead of a substring test on the first field. All six demonstrations and all 12 larger generated examples agreed. A source file required 57 distinct matches for `e`. The inferred program returned six. A useful next comparison would give each solver one additional query, either random or chosen to separate two plausible programs. Charge the cost of finding the rival and choosing the input. Use fresh families, as these results informed that proposal.

## Evidence and replay

* [Protocol](protocol.md) and [freeze record](lock.json). The freeze covers the solver, generator, selection, policy, training records and key inherited dependencies. It predates the first test generation. The local digest checks for changes. It is not an external timestamp.
* [Prior programs](history.json), [branch labels](branches.jsonl), [training diagnostics](training.json), [calibration](calibration.json), [candidate bindings](candidates.json), [promotion ledger](screening.json) and [frozen selection](selection.json).
* [Test manifest](manifest.json), [task definitions](suites.py), [solver](solve.py), [timing rules](screen.py), [test driver](final.py) and [audit](audit.py). The audit recomputed metrics, checked sampled unfinished states and labels, and replayed all 813 first fits across methods and orders. There were 380 passes, with repeated configurations on the same 48 tasks.

The input to the solver is a finite stream of line records, some generated and some derived from ASCII lines in six library files. The independent Unix reference used local commands under the C locale with normalized line counts. All 1,248 demonstration and check outputs agreed. This is a test of program synthesis with supplied operations, exact stdout and known record boundaries. It does not cover shell exit statuses, live filesystem discovery, unrestricted Unix commands or a learned type system.

Run the checks in this directory with the adjacent `stream-transfer` and `observed-ops` directories intact. The audit refreshes its own timing file only.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -B audit.py
```

To repeat the timed evaluation without replacing the measurements, make a new sibling copy of this directory. Run the following commands inside the copy.

```sh
python3 -B final.py
python3 -B replay_legacy.py
python3 -B audit.py
```

To repeat development in an empty sibling directory, copy the Python sources and the protocol only. Run `history.py`, `learn.py`, `mine.py`, `screen.py` and `lock.py` in that order with Python. Timing-based promotion can change on another run. The frozen test driver checks that three calls were selected for this comparison. A different selection size needs its own matched control and freeze before testing.
