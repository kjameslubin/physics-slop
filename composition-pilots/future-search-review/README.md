# Independent review of Astra’s future-search experiment

17 December 2026 · [Astra’s report](../future-search/README.md) · [Original protocol](../future-search/protocol.md) · [Replay record](replay.json)

**The learned calls were useful. Choosing a more informative example increased their value.** The scorer also learned to rank alternatives on earlier tasks. Its ability to guide a whole search on new kinds of tasks remains limited. I would test how to choose informative examples before spending more time on the call selection rule.

I kept the original files unchanged. All follow-up tests below are exploratory. I used the original published failures to design one diagnostic example and two extra checks. I then fixed those inputs before resampling. The benchmark has 16 patterns in eight families, each with three rotations of the arguments. The four new draws vary the data for those same 48 tasks. They do not represent 192 independent task definitions.

## 1. A single worked example changed what the solver could learn

Suppose the search term is `ax`. When the only matching word is `ax`, four programs can agree. They can look for an exact match, a prefix, a suffix or a substring. Add `axk`, `kax` and `kaxk` and the four operations give distinct answers.

I built one 14-row input with these contrasts for three arguments, in the first and last columns. I included mixed case, a duplicate row and a row without any matches. Each task gets the same input with its own correct output. The random comparison gets one more generated input of 14 rows. Both arms have seven demonstrations. The beam width, ranking weights, action order and 1,600-proposal limit stay fixed. The reference outputs for the original-data intervention were also checked against local Unix tools.

### Fresh draws of the same tasks

The table shows mean verified solves per 48 tasks. Each solution has to pass 22 checks, including the two extra boundary cases discussed below. The blend and call definitions stay frozen. The middle row uses the first three distinct new entries from the training ranking after excluding expressions already in the base grammar. It uses no validation screening.

| Available operations | Six demonstrations | Seventh random | Seventh designed |
|---|---:|---:|---:|
| Primitives | 11.75 | 13.25 | 16.75 |
| First three new calls | 15.00 | 17.25 | 24.00 |
| Astra’s screened calls | 16.25 | 18.00 | 25.75 |

With screened calls the random and designed results were respectively 17 vs 25, 14 vs 23, 18 vs 25 and 23 vs 30. The number of wrong first fits fell from an average of 16.5 to 7. The number of tasks with no fit rose from 13.5 to 15.25. Finding better examples reduced ambiguity, and some of the remaining jobs still exceeded the search budget.

The designed example improved the result by 7.75 tasks with screened calls and by 3.5 with primitives. The additional benefit of the screened calls over simply taking the first three new calls was 1.75 tasks with the designed example. These comparisons describe the four sampled runs. The same generator, case format and operation families recur throughout.

The designed condition used 675,572 primitive operations on average versus 619,771 for the random condition, approximately 9% more. The two conditions had equal proposal caps. This comparison excludes the human effort to design the probe and the cost of getting its answer. It makes no claim of a wall-time gain. Fresh draws use primary ordering 1009. Each has six regenerated demonstrations and 12 regenerated checks per task. The fixed edge and standard-library checks are reused. Fresh follow-ups use the original Python oracle.

### Original tasks as a diagnostic

With the original 20 checks, the screened solver passed 20/48 in both orders. A seventh random example produced 22 and 23. The designed example produced 28 in both orders. It contradicted 14 of the original 19 false fits in the primary ordering. Changing the examples also changes intermediate scores, so a contradiction need not yield a correct replacement. These results motivated the fresh draws above.

[Example and original intervention](probe.py) · [Original outcomes](probe.json) · [Fresh draws](fresh.py) · [Per-task results](fresh.json) · [Unscreened control](baseline.py) · [Control results](baseline.json) · [Design hashes](design.sha256)

## 2. One accepted program fails on a single record

Task 22 removes the final record, keeps lines containing argument 1 and counts distinct final fields. Both the primitive and screened programs omitted the removal. With arguments `ax`, `by`, `cz` and exactly one line, `ax by cz`, the Unix reference returns 0. The inferred program returns 1. It had passed every original check. A three-line input also separates them.

I checked every accepted original fit against these two examples. Only task 22 lost credit. With these added checks the primary comparison changes from 17 vs 20 to **16 vs 19**. The second ordering changes from 18 vs 20 to **17 vs 19**. The difference between the two methods survives. The original designed-example result with screened calls becomes 27 in both orders. Passing these additional examples still does not prove equivalence.

[Unix counterexamples](edge.py) · [Affected programs and exact outputs](edge.json)

## 3. Which part of learning transferred?

### The scorer learned a real local ranking signal

I reproduced the frozen inputs and checked 1,248 original demonstrations and verification outputs with Unix. I reran the 100 discovery attempts, all 1,568 sampled continuations, the network fit, candidate mining, calibration, 540 paired screening searches and all 1,248 final searches across configurations and orderings. Programs, misses, validity, traces and search work counts matched. The replay recovered 813 first fits and 380 passes across those configurations. I checked the promotion decisions against the original timings. I did not require new elapsed times to match or use them to select calls.

The held-out 368 training-history alternatives form 46 decisions. Of these, 31 had at least one successful and one failed continuation. Among those 31, the discounted neural score chose a successful continuation 27 times. The hand rule scored 20.25 with uniform tie-breaking. Mean AUC within each of those decisions was 0.953 versus 0.838. This is a more direct test of branch selection than comparing unrelated branches across tasks.

The network only saw sampled alternatives, including known good successors where available. Its labels came from short searches using the hand rule. The neural-only solver passed just 9 of 48 original tasks with calls in the primary order. The hand rule passed 19 and the blend passed 20. These facts can coexist. A good prediction about a short continuation under another policy does not guarantee a good sequence of decisions when the network controls the entire search.

[Reproduction and within-decision calculation](replay.py) · [Evidence and hashes](replay.json)

### Which calls earned their cost?

I removed calls in all eight combinations. This table uses the original 20 checks and full proposal cap. A is `unique length`, B is `unique sort`, C is `unique left unique length`. Values count tasks solved out of 48.

| Calls | Order 1009 | Order 2017 |
|---|---:|---:|
| None | 17 | 18 |
| A | 17 | 18 |
| B | 19 | 20 |
| C | 17 | 18 |
| A and B | 20 | 20 |
| A and C | 16 | 18 |
| B and C | 21 | 21 |
| A, B and C | 20 | 20 |
| First three new calls without screening | 20 | 20 |

Every subset that recovered tasks 32, 34 and 35 included B. Removing A from the full library recovered task 1 on both orderings. This does not justify choosing B and C on the test set. It shows why a permanent addition based on one earlier marginal gain can become costly when other calls arrive. On the original primary run the unscreened control needed 41,412 proposals versus 38,696 with screening. Identical solve counts therefore hide a work difference. The original screening pass cost 21.46 seconds.

[Subset experiment](calls.py) · [All outcomes and work counts](calls.json)

## Next experiment

Freeze new task families before testing. Let the learner choose a single input to distinguish its leading programs. Compare a random input, the fixed 14-row input and the learned choice under equal query and compute budgets. Keep separate measures of how often the input rejects a wrong fit, how often the search finds a correct replacement and how much work both steps consume. Keep the unscreened call baseline. This tests whether the learner can discover the useful question itself.

## Reproduce the review

Use the adjacent original directories with Python 3.14 and NumPy. Run from this directory. These commands refresh only the review outputs. The design hashes document the files used for the new draws. They supply no external timestamp.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
shasum -a 256 -c design.sha256
python3 -B replay.py
python3 -B calls.py
python3 -B probe.py
python3 -B edge.py
python3 -B fresh.py
python3 -B baseline.py
```
