# Computational composition · What gets cheaper after the first lesson?

*Interim research note · 16–17 December 2026 · Local experiments and replications*

**Reusing earlier solutions cut the number of state transitions during search by 77% across 580 tasks.** All the savings came from 240 long programs built from familiar pieces. On 60 unrelated programs, trying the library cost 11% extra. Both methods solved the same tasks.

Can experience make a *different kind* of computation cheaper to learn? We often changed the available operations ourselves, so that question remains open. My favorite experiment suggests a way forward. The learner saved a way to ask a question and used it again.

## 1. A question worth keeping

Start with seven ordinary text files in one folder. Ask a program to count them. An answer of seven tells us very little. Now let the learner change a copy of the folder before it asks again.

| Possible rule | Original folder | After eight edits |
|---|---:|---:|
| Count all entries at the top level | 7 | 11 |
| Count only files at the top level | 7 | 8 |
| Count files at every depth | 7 | **10** |
| Count files ending in `.txt` at every depth | 7 | 5 |

The learner moved a file into a folder, copied it into another, changed names and added entries. On earlier examples it selected the sequence that made the most pairs of candidate programs disagree. We supplied the edit operations and scoring rule.

Only one of the four rules gives **10**. Of 107 candidate programs, 30 returned 10. **All 30 passed the 24 saved checks for counting files at every depth.** The learner could choose any of them and pass.

How often did the question alone resolve the ambiguity? I compared a [fixed folder designed by hand](evidence-search-review/questions.py) with one saved edit sequence per output type. The original rule took the first matching program. I also checked whether *every* matching program passed, using the same [lists](experimental-design/fresh-lists.json), [counts](experimental-design/fresh-counts.json) and [names](experimental-design/fresh-scalar.json).

| Output | First match passes, fixed question | First match passes, saved question | Every match passes, fixed | Every match passes, saved |
|---|---:|---:|---:|---:|
| List of names | 80/80 | 80/80 | 80/80 | 80/80 |
| Count | 32/64 | 64/64 | 0/64 | **40/64** |
| One name | 48/64 | 64/64 | 0/64 | **0/64** |
| Total | 160/208 | 208/208 | 80/208 | 120/208 |

**All 40 additional successes under the stricter test came from counting.** For single names, the first program matching the saved question always passed and the last always failed. Search order decided which one we kept.

The 208 interpretations share 48 sets of examples. Each got its own reference answer. Output type identified the family. Finding the alternatives took 409,128 proposals plus 890 extra trials for names. We have yet to show a net saving here.

[Edit selection](experimental-design/confirm_edits.py) · [Eight-edit replay](experimental-design-count-check/run.py) · [Independent check of search order](experimental-design-astra-review/README.md)

## 2. The clearest saving, and how to make it disappear

Three frozen neural networks implement simple switch operations. A solver sees 64 input and output examples of a hidden program. Every four tasks, it looks for short sequences that recur in its solutions. It can try those sequences as single calls. Executing a call still runs the original operations.

At first the library seemed to solve seven extra tasks. Raising the candidate check limit from 32 to 1,024 changed **565 versus 572** to **575 versus 575** on the [same 580 tasks](composition-review/cap-summary.csv). In one case the plain solver needed candidate 62.

At the higher limit, both solvers passed the same **579 of 580** tasks on [five fresh streams](composition-review/replication-scores.csv). A pass required at least 95% exact answers on 1,024 new inputs. I counted each elementary operation on one record as one state transition.

| Task group | Both passed | Plain search, transitions | With library, transitions |
|---|---:|---:|---:|
| Short and medium programs | 280/280 | 709,888 | 709,888 |
| Long programs with shared pieces | 239/240 | 189,065,216 | 2,877,088 |
| Unrelated long programs | 60/60 | 44,700,448 | 49,686,688 |
| Total | 579/580 | 234,475,552 | 53,273,664 |

The library added work on unrelated programs in all five streams. Overall, recorded search and update time fell from **10.51 to 2.92 seconds**. Both solvers used the same precomputed neural predictions. The times exclude training the networks and building those tables.

The [order test](composition-review/transfer-summary.csv) kept the same 13 operations, changed their order and recomputed the target. This separate test allowed five library calls and 32 candidate checks per search split.

| Placement of the extra operation | Tasks solved through the library before fallback | Plain time ÷ library time |
|---|---:|---:|
| Between two familiar six-step blocks | 237/240 | 12.97× |
| Inside the first three-step block | 117/240 | 1.64× |
| Alternate the two blocks, extra operation in the middle | 0/240 | 0.91× |

On a [different machine](template-review/README.md), the learner inferred a repeating interleaving and used it on 159 of 160 later cases. When all solvers checked partial answers early, a simpler library with one open slot finished the full run faster, 15.89 versus 18.10 ms.

In the [filesystem search](typed-search-review/README.md), moving a shortcut to the end of the action list cut successes from 32 to 16 out of 48. The solver marked a state as visited, rejected the old route to it, then discarded the shortcut’s continuation. [Allowing the old route back](typed-search-review/revisit.json) restored all 16.

## 3. Two experiments that made the computation visible

**What passes between specialists?** Three networks learned to rotate, flip or swap eight switches. We supplied the call order. With independent encodings they got 11,999 of 12,000 first steps right. After twelve steps they got **38** right. Fitting a linear map with an offset on 64 corresponding states raised that to **11,303** with the same networks. Separate networks trained on a common sensor format got **12,000**. The trials repeat 2,400 programs over five assignments in a world of 256 states.

In the [replacement test](pipe-pilot/fresh.py), each endpoint fitted its own adapter. Sending eight real scores gave 19,017 correct final states out of 20,480 with learned encodings. Taking the sign of each score gave **20,476**. We supplied the meaning of the eight switches.

[Adding a fourth operation](fork-pilot/README.md) as a separate network preserved every old answer. It took 3.15 billion multiply–accumulate operations to train, against 19.46 billion for updating the joint model with replay. The larger system used 33% more parameters and scored 98.39% on mixed programs against 99.33% for replay.

**Find the five other files that change with this one most often.** On anonymized STRATO history, the solver had six instructions. It found this [18-instruction program](computation-lab/smaller/cursor.json) after 180,798 attempts. File 564 exposed the wrong ranking. File 541 exposed the need to exclude the input itself.

```text
next next step
next next next save step step
next mask step
negate
pop pop pop pop pop
```

The program follows a file to its commits and back to their files. It saves the starting rows so it can remove them. The machine adds weights when paths meet. Negating the weights makes the smallest value the most frequent file. Five pops give the answer. The machine already supplied addition, memory and the tie rule.

Search fitted three examples and consulted SQLite on all 309 discovery files. The program matched SQLite in order on **11,982 of 11,982** test files. Optimizing it took [46 full refreshes](computation-lab/compiler/refresh.json) to recover the extra cost over simple native compilation. On the reverse question, finding related commits, [reusing the optimization](computation-lab/compiler/audit.json) cost 425 ms against 968 ms for fresh optimization. Query times differed by less than a millisecond. The saving came from skipping the search for a plan.

[Specialist predictions](fork-pilot/scores.csv) · [Adapter scores](pipe-pilot/fresh.csv) · [Trace file 541](computation-lab/smaller/README.md) · [Compiler comparison](computation-lab/compiler/README.md)

## 4. Where I would stop, and what I would keep

Give the [argument learner](argv-lab/learner.py) a file containing `apple`, `pear` and `banana`, one per line. Ordinary `grep apple` returns `apple`. Adding `-c` returns `1`. Now teach a hypothetical rule called [Sift](sift-lab/lesson.txt). In Sift, `-v` overrides `-c`, so `-cv` must return `pear` and `banana` instead of the ordinary count of `2`.

Every pair of those three examples has a solution. **All three together have none.** Of 29,962,240 programs, 78,480 survive the first two examples. They disagree about the count. Every one predicts a number. The output operation can test only one flag, and the first two examples already require it to test `-c`. A question chosen by disagreement alone can miss a mistake every candidate shares.

I would keep the neural model. The [Unix guide](future-search/history.py) learned to predict whether a search could finish within another 144 proposals. On [31 decisions](future-search-review/replay.json) with good and bad continuations, it picked a successful one 27 times. The hand rule averaged 20.25 with ties split evenly.

On complete tasks the neural guide lost to the hand rule. Yet it found one program the hand rule and the combined guide both missed. It converted text to uppercase, filtered matching lines and counted distinct first fields. The [replay](composition-overview/README.md) confirmed this in both search orders. The three wins were argument rotations of one discovery.

**My next test would give the network a prediction it can make before it knows a program.** With running totals per key, change the first row of `red 3, blue 5, red 4` to `red 8`. The last red total changes from 7 to 12. Blue stays at 5. Can experience predict which later outputs change, then choose a useful test even when every candidate agrees?

Freeze the language and verifier first. Compare prior experience with a fresh model, each with and without the same saved programs. Hold out entire task families. Score detection of missing rules separately from exact solutions. I would expand the project if experience reduces total work at equal accuracy after charging for training, failed searches, reference answers and library construction.

## Code and replay

The first twelve pilots are in `f2d9f4ad4b61d0a72c75aaa935681c61bf89f5b6`. The cumulative snapshot at `a66603dce5e2d6753b2aa03d058ea90ea87363b1` adds 35 sibling folders with code, saved inputs, results and reviews. The original study reports retain their earlier interpretations. The reviews above qualify them. The [editor experiment](behavior-lab/PLAN.md) was still a plan at this checkpoint.

| Follow the code | Start here |
|---|---|
| From compression to separate skills | [Initial log](README.md) · [Specialists](fork-pilot/evaluate.py) · [Adapters](pipe-pilot/check.py) |
| Discover and reuse programs | [Mining](stream-pilot/policy.py) · [Search](stream-pilot/nested.py) · [Replication](composition-review/replication.py) · [Query synthesis](computation-lab/smaller/search.py) |
| Learn from tools | [Parcel recall](relational-pilot/recall.sql) · [Listing](learn-ls/synth.py) · [Changing directories](learn-cd/joint.py) · [Counting lines](grep-count/compose.py) · [Configuration files](functional-os/demo.py) |
| Choose what to try next | [Neural guide](future-search/solve.py) · [Questions](learned-questions/README.md) · [Search order](typed-search-review/trace.json) · [Evidence](evidence-search-review/induce.py) · [Edit operations](experimental-design/edits.py) |

From `composition-pilots/`, run the first command to see the four counts change. The second [recounts the directory and stream results](verify_checkpoint.py). Both leave stored results intact.

```sh
python3 -B experimental-design-count-check/run.py
python3 -B verify_checkpoint.py --replay
```

Tested with Python 3.14.6, NumPy 2.4.1 and local Unix tools. The replay checks 1,160 stream searches and 288 Unix searches, rebuilds the file query and checks the Sift failure. It uses saved weights. The timings above come from the original runs. The Unix cases depend on the Python standard library files. Run the original training and timing scripts in a disposable copy because some replace their output files.
