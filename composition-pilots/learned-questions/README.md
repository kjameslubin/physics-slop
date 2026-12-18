# Can the learner discover a good seventh example?

**It found questions that expose mistakes. The hand-designed question still won the frozen test.** On 180 attempts with the earlier screened calls, a random seventh example gave 36 verified solutions, a learned input selected for the current problem gave 53, and the review's fixed input gave 62. Active selection took about twice the online work of the fixed example.

There are **60 new program definitions** in ten groups. Each had three fresh draws of the data. The 180 attempts are correlated. Each solution had to pass all 34 additional checks. The learner saw only the demonstrations and the answer to one question. All methods used the same solver. We also tested two other vocabularies.

## What the learner asked

A useful question can be as simple as one line with two matches. On task `892631.06`, these two programs gave the same counts on all six demonstrations, in order 6, 2, 9, 9, 2, 15.

```text
First fit     Count rows that contain the argument.
Rival         Split into words. Count words that contain the argument.
```

The learned input contained this actual row. The argument was `mu`.

```text
V UDmu dv numu dv nu
```

Both `UDmu` and `numu` match. Across the 14 rows, the first program predicted **4** and the rival predicted **5**. The Unix answer was **5**. The learned bank's default input already made the distinction here. Despite having just evaluated the right program, the original procedure started search again. It exhausted its budget. Keeping the surviving rival solves this case.

### Where the learned question beat the human one

Task `892631.01` extracts first fields that contain the argument, removes duplicates in encounter order, then reverses the result. A wrong program sorts the distinct matches in descending order. Both agreed on the first six examples.

| Seventh input | Distinct matching first fields in encounter order | Correct reverse | Wrong descending sort |
|---|---|---|---|
| Random | red | red | red |
| Human, argument by | by, byk, kby, kbyk | kbyk, kby, byk, by | kbyk, kby, byk, by |
| Active, argument nu | nukv, nu, dnu, nupi | nupi, dnu, nu, nukv | nupi, nukv, nu, dnu |

The human example put these fields in alphabetical order. The active method switched from input 9 to input 12. Its new order made the two programs disagree. Search recovered the correct program. This example was selected after viewing the results. [Actual inputs and computed predictions](example.json)

## Frozen comparison

The learner started from 161 prior problems, including the previous experiment's test problems. For each first fit it tried local edits to the program. It kept up to 12 programs that agreed on all six examples. It obtained 136 groups of rivals. For an unlabeled input, the score is the fraction of program pairs that produce different answers, averaged over groups. Logically equivalent rivals can remain in a group.

We gave the input generator three arguments, three other atoms, 14 rows and operations for editing strings. It made 16 initial inputs and tried 96 edits per input. It kept edits that maintained or increased the disagreement score. The best initial score was 4.1%. The best final score was 20.8%. No extra Unix labels were used in that optimization. The independent review's example was outside the learned bank.

The **blind** control uses the same initial values, types of edits and step count. It accepts every edit. Its static choice is uniform across the bank. The **learned** static choice uses the highest prior disagreement score. Each **active** method selects one of its 16 inputs using its current rivals. Ties favor its static choice. Without a first fit, the active method uses the static question. Each seventh example has 14 rows. Byte lengths vary.

| Method with screened calls | Draw 1 | Draw 2 | Draw 3 | Verified / 180 | Wrong fit | No fit | Online primitive steps | Online seconds |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Six examples | 13 | 12 | 10 | 35 | 74 | 71 | 2,173,122 | 2.75 |
| Random seventh | 12 | 11 | 13 | 36 | 71 | 73 | 2,599,905 | 3.18 |
| Review's fixed input | 24 | 18 | 20 | **62** | 52 | 66 | 2,706,340 | 3.46 |
| Blind, static | 14 | 12 | 15 | 41 | 66 | 73 | 2,637,761 | 3.22 |
| Blind, active | 16 | 17 | 18 | 51 | 48 | 81 | 5,269,467 | 6.51 |
| Learned, static | 16 | 14 | 13 | 43 | 48 | 89 | 2,989,350 | 3.76 |
| Learned, active | 20 | 15 | 18 | **53** | 41 | 86 | 5,358,290 | 6.77 |

Active selection changed the learned default 50 times. It gained 13 solves and lost three relative to that default. Compared with active choice from blind edits, the learned bank gained ten and lost eight. Compared with the human example, it gained four and lost 13. The evidence is stronger for selecting among diverse inputs than for the particular offline learning rule.

### Why catching more errors produced fewer solutions

| Original result with six examples | Attempts | Verified after human question | Verified after learned active question |
|---|---:|---:|---:|
| Already verified | 35 | 34 | 31 |
| Fit demonstrations but failed checks | 74 | 20 | 20 |
| No program found | 71 | 8 | 2 |
| Total | 180 | 62 | 53 |

Of the 74 incorrect fits, the human input contradicted 51 and the learned active input contradicted 55. Search corrected 20 of the 51 and 19 of the 55. In one additional case, the learned question changed search enough to correct an answer even though the old program also fit the question. Both methods corrected **20 of 74**. The entire nine-solve gap came from keeping three more initial successes and finding six more solutions where the initial search failed.

### The result by vocabulary

| Available operations | Six | Random | Human | Blind static | Blind active | Learned static | Learned active |
|---|---:|---:|---:|---:|---:|---:|---:|
| Screened calls | 35 | 36 | 62 | 41 | 51 | 43 | 53 |
| First three unscreened calls | 33 | 36 | 63 | 41 | 52 | 43 | 55 |
| Primitives alone | 40 | 41 | **71** | 49 | 60 | 50 | 60 |

The earlier vocabulary advantage reversed on this mix. The highest frozen score came from primitives with the review's fixed input. For example, the screened solver got zero of 18 tasks that requested a field from an extreme sorted row, regardless of question. A useful question alone does not guarantee that the solver can construct the program. [Per-group results, paired changes and time curves](results.json)

### Costs and controls

| Online work limit per attempt | Random | Human | Blind active | Learned static | Learned active |
|---|---:|---:|---:|---:|---:|
| 12,000 primitive applications | 29 | 45 | 2 | 33 | 2 |
| 24,000 | 36 | 62 | 36 | 43 | 36 |
| 36,000 | 36 | 62 | 51 | 43 | 53 |
| 48,000, primary | 36 | 62 | 51 | 43 | 53 |

A primitive application is one original operation on one example. A call pays for its full body. A direct static question can skip the six-example search. Active methods pay for that search, up to 256 local edits, scoring the candidate questions and a new search. Each synthesis uses the same blend, beam width eight, depth eight and 1,600 proposal cap. The work limits are applied to completed traces. One active attempt exceeded the primary ceiling and already had no valid solution. No verified count changed with that ceiling.

Collecting prior programs and rivals took 2.36 seconds. Evolving 1,509 distinct candidate inputs took 12.79 seconds and 16.45 million primitive applications. The earlier solver and human design work are outside these costs. The active learned run spent 3.06 seconds on the first search and selection and 3.71 seconds on the second search. The direct human input needed one search. Timings are single-run measurements on the same local CPU. Online totals include local Python answers. They exclude separate verification of proposed programs and the 59.64 seconds of Unix reference checks. The latter covered 8,058 distinct task and input pairs, counting shared examples once within each task. Time varies with row length and operation.

## Exploratory replay after the frozen comparison

The initial rival set contained a program that passed all checks for only **28 of the 74** wrong first fits. In 46 cases, even a perfect choice among the retained rivals would have failed. In seven cases, however, the first surviving rival was correct and restarting search lost it. [Rival diagnostics](rivals.json)

Using the same saved answers, we tried keeping the first program consistent with the seventh answer. This gives priority to the original fit, then its alternatives. Only when no program survives does search start over. We charged for forming the rival set in every method, testing candidates and running any fallback search. This change was motivated by the observed failures, so it needs a new test.

| Screened calls | Original restart | Keep first survivor | After 12 extra checks of survivors |
|---|---:|---:|---:|
| Random | 36 | 38 | 38 |
| Review's fixed input | 62 | 62 | 62 |
| Blind active | 51 | 60 | 59 |
| Learned static | 43 | 56 | 55 |
| Learned active | 53 | 63 | **62** |

The learned active replay kept 54 initial fits, used 34 other candidates, and restarted 92 times. It saved 17% of its original online primitive work, using 4.44 million applications. Eleven tasks improved and one regressed. Six of the seven gains from a different surviving rival were rotations or draws of the same word-count problem.

**One apparent win failed a new test.** On task `892631.48`, the candidate removed a row before changing case. For arguments `AX BY CZ` and a single row `BY AX`, the correct count was 1 and the candidate returned 0. We checked all ordered argument pairs in both cases against every accepted program. The 720 supplementary Unix checks removed one learned-active replay win. All frozen results remained unchanged. Passing a finite test suite does not prove exact program equivalence. [Exploratory replay](reuse.json) and [extra checks](stress.json)

The next clean test would freeze the survivor rule and measure whether more diverse rival programs cover the 46 missing solutions. The hand-designed input with primitives is the control to beat.

## Evidence and reproduction

* [Protocol](protocol.md), [freeze](freeze.json), [test definitions](qsets.py), [learner](train.py), [prior programs](prior.json), [question bank](bank.json), [selection](qplan.py) and [test driver](evaluate.py).
* [First draw](draw-892631.json), [second draw](draw-892632.json) and [third draw](draw-892633.json) contain the actual questions, predictions, search results, failed checks and costs. [Summary](results.json) and [worked example](example.json).
* The first Unix verification stopped on the fourth task. On whitespace-only rows, awk's `$NF` becomes `$0`. The specified last field is empty. [The audit amendment](amendment.json) explicitly returns an empty field when NF is zero. We restarted from the beginning with the original frozen tasks, model, questions, labels and search unchanged. [Corrected checker](verify_unix.py)
* Inputs are finite byte streams. Verification uses exact stdout on 12 larger generated inputs, two basic edge cases, six standard-library text samples, two review boundary cases and 12 independent short-string cases. Groups share existing commands and subexpressions. The test reserves complete program patterns. It does not test arbitrary Unix behavior or learning new primitive operations.

Use Python 3.14.6 with NumPy 2.4.1 and the adjacent original experiment and review directories. All work used local generated data, allowlisted standard-library text and Unix commands. To audit the stored results from this directory, run

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -B results.py
python3 -B inspect_rivals.py
python3 -B reuse.py
python3 -B stress.py
python3 -B reproduce.py
```

The final script compares the [same implementation's replay](reproduction.json) against the stored prior programs, bank histories and all test decisions and work counts. It ignores elapsed time. To generate an independent copy of the measurements, use an empty sibling directory with these Python sources and protocol. Run `train.py`, `seal.py`, then `verify_unix.py` before the audit commands. The corrected checker runs the full evaluation. Keep the stored experiment intact.
