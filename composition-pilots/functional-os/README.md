# A learner that can follow a configuration file

**The learner combined three programs learned in separate lessons and a count operation.** It found the nearest project marker, followed the relative path in that file and counted matching regular files recursively. The search had no fixed order for directory operations and stream transformations.

It succeeded on all six runs with varied demonstrations. The same search without neural ranking also succeeded with the library. With no learned calls, neither method solved the job. This is evidence for reuse when the curriculum supplies the right pieces. It leaves open how to choose those lessons and how to reuse parts of a computation.

## Run the example

From this directory run `python3 -B demo.py`. It reconstructs the saved question in a fresh temporary directory. It does not need to read a personal project.

```text
Starting directory        work/p14/sub0
Marker                    root.txt
Contents of marker        code
Requested suffix          .js

First hypothesis   work/p14 → work/p14/code → 22 paths → 22
Surviving program  work/p14 → work/p14/code → 13 paths → 13
Independent shell answer                                  13
```

Both programs matched the six demonstrations. In those trees every file in the source directory matched the suffix. The first program simply counted all files. The learner evaluated 12 competing programs on 16 candidate trees and selected tree 15, which maximized pairwise disagreement. It received one count from the environment. It kept the earliest program that agreed. The generator supplied the variations and the disagreement rule was hand-written. The learner did not invent a tree generator. [Exact questions, programs and predictions](trial-82507-1.json)

## How the solution was built

The following names are explanations of the learned code. The search used numeric function names. With the marker in slot 0 the selected program was `f10 f12 f8 count`.

| Saved expression | Body actually discovered | Effect |
|---|---|---|
| `f10` | `closure(up) filter(join0 file) first cd` | Look for the marker from here upward, then change to the nearest matching directory. |
| `f12` | `join0 read trim resolve` | Read the marker and resolve the path relative to the current directory. |
| `f8` | `closure(entries) filter(dir not) sort filter(base ends1)` | Traverse the source tree, remove directories, sort by path and keep filenames with the suffix. |
| `count` | Primitive | Return the list length. |

Swapping the operands gave `f11 f13 f9 count`. The library stores both argument bindings for a discovered program. The input and output expose no intermediate step in this final task. Final success is the correct integer on **all 24 additional projects** per run.

### What was supplied

* A typed functional language over paths, text, lists, integers and booleans. There are 109 typed choices, including mechanically generated combinations. Each operation transforms a value and a current directory. A path read from disk can drive the next operation. The directory is interpreter state. Files, listings and metadata use real local filesystem calls with caching.
* A generic breadth-first closure with a visited set, an initial value and a limit. It can follow `up` or `entries` to a fixed point. Map and filter are generated from compatible unary functions and short predicates. The learner selected these operators. It did not invent recursion, a type system or an unrestricted programming language. User-defined calls are finite compositions with a path input.
* An eight-lesson curriculum. Each lesson gives five demonstrations, two unlabeled inputs for keeping distinct search states and five additional labeled checks. A fitting program can become a definition only after passing the latter checks. Lessons for entering a directory, listing it, filtering and counting lines, listing files recursively, filtering by suffix, ascending to a marker and resolving a local configuration were deliberately selected. Three lessons align directly with the final task. No completed project program was provided.
* A small attention model queries the last four actions with the observed value and goal features. The raw model trained on 10,838 next-action examples. The expanded model trained on 10,576 and has 6,699 parameters. Labels come from short successful random executions, with at most one saved call in a training trajectory. The guide controls ordering from the first step. The search also reserves room per type and prioritizes exact value and cardinality matches.

The original development run found the source directory by using the deepest branch without reading the configuration. Another program estimated matching lines by subtracting three from total lines. I varied source depth, added decoy directories, varied the number of unmatched rows and adjusted beam diversity and priority during development. [Initial attempt](initial.json) · [Intermediate attempt](stratified.json) · [Final lesson traces](lessons.json)

## Frozen comparison

There is **one composite task**. Three data seeds each have two argument orders on the same fixtures. The six runs are not six independent problems. Each seed has 24 fresh verification projects shared across conditions, for 72 distinct trees. Starting depth ranges from zero to eleven. New marker names, suffixes, spaces, decoy markers, multiple source depths, empty matches and directories named like matching files are included. The marker and its relative source path always exist. No symlinks are present.

| Six varied demonstrations | First fit passes / 6 | After one chosen question / 6 | Total search attempts | Total search seconds |
|---|---:|---:|---:|---:|
| Raw operations, neural guide | 0 | 0 | 144,000 | 2.00 |
| Raw, neural guide, narrow beam for more depth | 0 | 0 | 52,559 | 0.64 |
| Raw, fixed order | 0 | 0 | 144,000 | 1.98 |
| Saved calls, neural guide | 6 | 6 | 144,000 | 2.32 |
| Saved calls, fixed order | 6 | 6 | 144,000 | 2.61 |

With varied demonstrations the learned calls recovered the right behavior before the extra question. The full search continues to collect rivals. A wrong answer and an exhausted search both count as failures. Here the raw methods never found an exact fit. The fixed order uses the same typed beam and goal rules without model scores. The library made the desired computation reachable. Its benefit does not demonstrate an elapsed-time saving on this run.

| Six deliberately ambiguous demonstrations | Before asking | Expected passes with one random question | Passes with one active question |
|---|---:|---:|---:|
| Raw, with or without guide | 0/6 | 0/6 | 0/6 |
| Saved calls, neural guide | 3/6 | 4.625/6 | 6/6 |
| Saved calls, fixed order | 0/6 | 3.25/6 | 6/6 |

The random column averages all 16 possible one-question choices. The active choice used only hypothetical predictions when it chose a tree. The other 15 labels were computed afterwards for evaluation. The guide's three initial failures were exactly the three swapped-slot cases. Slot dependence remains. Both learned and fixed ordering reached six with the active question.

### Work and verification

A search can try 24,000 transitions to depth 16, with beam width 192 or 36 for the deep control. One call costs one search transition but executes its full body. On the varied inputs the learned library used 4.76 million inner operations and 46,112 uncached observations across six runs. The neural raw control used 4.19 million and 35,193. The library's question selection added 56 ms. Timings are single measurements and omit reference generation, training, filesystem construction and grading. The final eight lesson searches took 4.29 seconds. Generating training examples and fitting both models took about 1.12 seconds. This excludes prior development runs.

The default raw beam completed eight levels, while the expanded solution has 13 operations. The narrow control reached 16 levels. In an additional diagnostic the raw search also got 16 levels with width 512 and a tenfold attempt ceiling. It tried 730,028 transitions across six runs without a valid solution. Masking any one of the three relevant saved skills, including both of its argument bindings, removed all six successes. These ablations are post hoc. They show sensitivity to a closely aligned curriculum, not impossibility for other search methods. [Controls](controls.json)

The numerical oracle used Python filesystem traversal and an independent shell using `cd`, `cat` and `find`. A fresh process replay matched both fitted weight arrays, all eight lesson searches and all 60 primary searches, including decisions, costs apart from time, and outputs. It used the same implementation. [Protocol](protocol.md) · [Local freeze](freeze.json) · [Results](scores.json) · [Replay](replay.json)

### Change only the marker

I created a fixed tree from package filenames in the local Python standard library, using empty placeholder files. All candidate source directories were present at once. Changing only the contents of `where.cfg` made every selected program return 29 for email, 13 for unittest, 6 for json, 3 for logging and 35 for asyncio. These matched the independent shell. The original interpreter returned no answer on 260 files because its traversal limit was 256 visited nodes. [The demo](demo.py) gives the same saved program a separate configurable execution limit of 4,096. It returns 260. The original measurements retain the original limit.

## Does the library grow usefully again?

In a secondary check with frozen policies, I requested eight related outputs in both slot orders. The library solved **two of eight** in both orders, counting all files and returning the configured directory's basename. It missed the count of immediate matches, number of subdirectories, sorted distinct basenames, count of distinct basenames, case-insensitive count and matching lines in a configured file. The raw arms solved none. These extra tasks use Python reference labels. [Extra task definitions](transfer.py) · [Results](transfer.json)

Three successful jobs shared the prefix `f10 f12`, or `f11 f13` for swapped arguments. The miner saved these pairs as `f14` and `f15`. They locate the configured source in a single search decision. I compared uniform search with and without the new pair, using the original demonstrations and fresh verification trees. This exploratory test reuses two tasks that supplied the pair.

| Familiar task | Attempt where selected solution first appeared | After saving the pair |
|---|---:|---:|
| Count all files | 4,074 | 505 |
| Return the directory basename | 3,189 | 476 |

These are positions in the search order. They do not measure total runtime or amortized savings. The new pair added **zero** solves on the other six problems. I wrote separate hand solutions to check expressibility. All eight passed in both argument orders. None entered training. On the distinct-name count, the search kept the configured path and the matching files. It generated the correct list of basenames in position 677 of 679, then discarded it before deduplication and counting. [Pair mining](grow.py) · [Growth results](growth.json) · [Hand solutions and recorded cutoff](reach.json)

## Reproduction

Use Python 3.14 and NumPy. The working demo needs no new training. The audit recreates the frozen primary run in a separate temporary directory.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -B demo.py
python3 -B audit.py
```

For a new experiment, copy the Python sources and protocol into an empty directory. Run `solve.py`, `trial.py`, `controls.py`, `audit.py`, `transfer.py`, `grow.py`, and `reach.py` in that order. The original development attempts are historical records. [Interpreter](language.py) · [Guide](guide.py) · [Search](solve.py) · [Fixtures and oracle](worlds.py) · [Evaluation](trial.py)
