# Is a new instruction worth keeping?

17 December 2026 · [Protocol](protocol.md) · [All 816 evaluation searches](runs.csv) · [Totals by task](totals.json) · [Selection ledger](selection.json)

**The path instruction paid for itself during search on related problems. The selection procedure has yet to recover its own cost.** The strongest simple search found the same 32 correct programs with and without the instruction. It found eight of them only after the 10,000-attempt mark when it lacked the instruction. All eight arrived before that mark with the instruction.

These are 12 new goals on disposable filesystem trees. Each goal appears in two data draws and two argument orders. The 48 runs share structure. A second experiment revisits eight familiar goals. I used the stronger tests below for the main interpretation. The locked scores appear separately.

## An example

Start inside a project. Find the nearest configuration file above the current directory. Read its relative path. Return the last line of the indicated file. The learner gets the configuration filename, a second string argument, and six examples of the required result. It cannot inspect the reference path. Only executing an operation gives it information about the files.

| Available calls | First program found | Proposals |
|---|---|---:|
| Original 14 | `f10 f12 read lines last` | 9,373 |
| Also allow the path call | `f14 read lines last` | 4,985 |

This example uses seed 729379 with the marker in slot 0. The saved expression `f14 = f10 f12` expands to exactly the same instructions. The first function walks up and changes directory. The second reads the marker and resolves its contents. The extra call moves the program one search level closer to the start. Execution still performs the directory walk and the read. The slot-swapped version is `f15`.

## How much did the call save?

A proposal is one attempt to extend a partial program across the examples. A first fit earns its proposal number as cost only if it passes every check. A wrong answer or a failure costs 24,000. The 10,000 column applies a second cutoff to the same first fits. I fixed both budgets before the test. I added the matched newest-first control without the path pair after the frozen run. The table includes subsequent stress checks.

| Search and added calls | Correct by 10k | Correct by 24k | Charged proposals |
|---|---:|---:|---:|
| Newest first, none | 24/48 | 32/48 | 563,484 |
| Newest first, path pair | 32/48 | 32/48 | **494,926** |
| Progress only, selected four | 26/48 | 26/48 | 593,266 |
| Neural guide and progress, none | 18/48 | 22/48 | 698,111 |
| Neural guide and progress, path pair | 22/48 | 22/48 | 667,894 |
| Neural guide and progress, selected four | 22/48 | 22/48 | 668,042 |
| Neural guide and progress, all eleven | 22/48 | 22/48 | 671,201 |

For newest-first search, all 32 paired successes had identical expanded code. All four successful configuration tasks got cheaper in both data draws and both slot orders. This saved 68,678 proposals. All four successful plain directory or text tasks got slightly more expensive, adding 120 proposals. The remaining 16 failures cost the same. The net saving was **68,558 proposals, or 12.2%**. Newest-first changes the order of path operations only. It puts recent calls before older calls and primitives.

I also [ran the solver with a real stop at the first fit](strict-early.json). Newest-first used 254,270 actual proposals without the pair and 151,584 with it. Primitive operations fell from 12.38 million to 6.73 million. Summed search time fell from 5.58 to 3.38 seconds. Times are indicative because four workers shared the machine. These figures include the time spent finding wrong answers. The separate 24,000 penalty prevents early errors from looking like an improvement. With the original search for up to 12 candidates, every main test search spent the full 24,000 proposals.

## Did the system learn what to keep?

[The miner](common.py) reconstructed the path pair from previously selected programs, without using the verification flag. It also proposed every two-operation tail of an earlier lesson that starts with a string, a list of strings, or a list of paths. The VM now accepts definitions that start with any of its six types. I tested 1,169 successful calls against their bodies, including working directory changes.

[Selection](evaluate.py) tried seven groups in a fixed order, grouping swapped arguments. Each comparison used 12 separate validation goals in both argument orders. A group had to reduce total charged proposals without reducing first-fit solves. The procedure kept these four calls.

| Additions | Effect on validation | Charged proposals |
|---|---|---:|
| Original library | 18/24 | 231,734 |
| Add `f14` and `f15` for configured paths | 20/24 | 168,298 |
| Add `f16` and `f17` for splitting and filtering text | 20/24 | 159,040 |

Every remaining group increased cost. The chosen calls are also the first four proposals. This run cannot show that screening beats that shortcut. On the new tasks the two text calls added 148 charged proposals over the path pair alone. The full screen consumed 648,822 actual proposals, including 465,064 beyond the initial validation control, and 30.86 million primitive operations. The selected set saved 30,069 charged proposals over the guided base on the new tasks. The selection expense remains material. Actual work and a failure-adjusted score use different accounting.

## What fixed the eight earlier goals?

| Method | First fit /32 | After one question /32 |
|---|---:|---:|
| Old order and path pair | 8 | 8 |
| New neural guide and path pair | 8 | 8 |
| Newest first and path pair | 24 | 28 |
| Continuous progress and path pair | 24 | **32** |
| Neural guide, progress and path pair | 26 | 30 |
| Neural guide, progress and selected calls | 28 | **32** |

Each row covers the same eight familiar goals, twice per slot order. All six previously missed goals passed every time with progress alone and the path pair after a question. The old 2/8 result corresponds to 8/32 here. For subdirectory counts, search found `f14 closure(entries) filter(file not) count minus1`. The subtraction excludes the start directory that the traversal visits. For distinct names it found `f14 f8 map(base) unique count`.

[Progress](beam.py) compares partial outputs with the desired values. Integer goals give credit for close counts, including list length, distinct string count and line count. List goals give credit for size and overlap. These projections are hand-written. I added the distinct and line projections after failures on a development draw. For the question bank I also used the review's inverted filename order. This explains why the familiar test measures the effect of targeted fixes.

[Neural practice](learn.py) used 7,800 random walks of up to eight actions, including 141 with multiple calls and 42 ending in an integer after a working directory change. The guide gets 34 features, including argument, case and uniqueness information. It trained on 25,324 decisions in 0.30 seconds after 1.25 seconds of data generation. The 6,987-weight guide grew to 7,526 weights with all calls. Each new output copies its first operation and splits that operation's probability mass. The largest measured discrepancy after recombining probabilities was below 0.000001. No extra gradient updates followed expansion.

Practice excluded walks combining upward closure and path resolution. [A separate audit](overlap.json) checked 8,202 distinct expanded prefixes against six other examples per argument order. None matched a familiar goal or a new configuration goal. Four plain goals had some behavioral overlap with practice, including accidental matches. Removing all four still leaves 369,252 versus 300,662 charged proposals for newest-first, with 24 successes in each arm. The audit cannot rule out all equivalences.

## Why the original checks overstated accuracy

The [frozen run](lock.json) used 24 regular and 24 stress checks per problem. Under that definition, guided search scored 34/48 both before and after selection. Charge fell from 461,351 to 412,642, a 10.6% reduction. The newest-first path pair scored 40/48. I then inspected the actual programs and added [12 boundary checks](challenge.py) and [12 more varied checks](strict.py). I replayed the candidates without tuning or reordering them. The stricter 72-check scores above replace the initial estimates for interpretation. They are still finite tests.

- Each plain directory had one uppercase suffix. Counting lowercase matches and adding one worked. Varying uppercase counts exposed the error.
- A program searched from the current directory and ignored the requested subdirectory. An outside file named `wrong.js` exposed that error.
- Matching files had lowercase names. `MiXeD.js` showed that a program skipped lowercasing. Another candidate sorted uppercase names and converted them to lowercase afterward. With `_mark.js`, uppercase and lowercase sorting give different orders.

I tried [one additional hand-designed question in place of the original question](question-new.json) on the saved candidate lists. Newest-first rose from 32 to 36 correct runs. In one example the first two candidates returned `wrong.js`. The third entered the requested directory and returned `alpha.js`. All four recoveries came from this single goal. The alternate capitalization program still failed the punctuation check. This exploratory intervention used full search and a human-designed question.

## Reproduce

The original files remain in the sibling `functional-os` directory. Python and NumPy suffice. Run `python3 -B verify.py` here to check the input hashes and recompute the accounting from saved searches. For a clean rebuild, use a fresh sibling directory so timing-dependent files and the original lock stay intact.

```sh
mkdir ../typed-search-replay
cp *.py protocol.md ../typed-search-replay/
cd ../typed-search-replay
python3 -B learn.py
python3 -B evaluate.py
python3 -B final_run.py
python3 -B audit.py
python3 -B challenge.py
python3 -B early.py
python3 -B strict.py
python3 -B question.py
python3 -B totals.py
python3 -B verify.py
```

The environment uses generated files and bounded read-only VM operations. The test does not establish general Unix competence. The conditional savings suggest a next experiment. Learn when to enable a call from observations available before search. Compare it against newest-first with the path pair always enabled, and include the cost of making that decision.
