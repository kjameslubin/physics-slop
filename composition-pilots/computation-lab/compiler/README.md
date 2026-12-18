# When does it pay to optimize a learned program?

[Interactive replay](payback.html) · [Protocol](protocol.md) · [Original machine](../smaller/README.md) · [Learned C program](learned.c) · [Reused C program](transferred.c)

**The extra optimization paid for itself on the 46th refresh in a replay of STRATO history.** On a single pass a simple native compiler cost less. On a second, related task, reusing the saved transformation cut the cost of compiling, checking and running a full pass from 968 ms to 425 ms.

## What changed

The input is the [18-instruction program](../smaller/cursor.json) learned in the earlier experiment. It predicts which five files most often change with a specified file. We supplied the C back end, sparse indexes, a choice of selection algorithms, a way to combine two consecutive steps through a row, and a search over positions of the save and mask operations. No model weights changed.

| Direct translation | Selected by timing |
|---|---|
| Remember all rows containing the input file. | Remember the input ID. |
| Look up commits, then reconstruct their rows. | Go directly from file to commits, then from commits to file counts. |
| Remove the saved rows before counting files. | Remove the single input ID after counting files. |
| Repeatedly remove the smallest signed score. | Keep the five best entries during one pass. |

The compiler also resolves the six column movements statically. The change in where the exclusion happens makes both pairs of steps eligible for fusion. The optimizer screened five save/mask alternatives, kept two, compiled ten implementations, checked them on 309 discovery and 1,657 tuning queries, then picked the fastest median in nine timing rounds on the tuning data. The test table was excluded from this selection. The earlier experiments had already used the task and test distribution.

**Why moving the mask works here.** Every saved row contains the input file ID. Conversely, every row contributing to that ID is in the saved set. Removing these rows can only change the count for that one ID, and removes all its contributions. Removing that ID after the final aggregation has the same effect, even with duplicate rows. We checked this property after observing the result. Testing candidate equivalence on small inputs alone offers no general guarantee.

## Separate native execution from search

All methods matched all 11,982 ordered SQLite answers. Times are medians of five shuffled passes in milliseconds. Each pass uses every test file once. The simple compiler uses the same one-pass selection as the winner and keeps the original save/mask positions.

| Method | One-time preparation | New indexes | Queries only | First full pass including preparation |
|---|---:|---:|---:|---:|
| Python interpreter | 0 | 9.9 | 4,559.7 | 4,569.6 |
| Indexed SQLite reference | 0 | 28.0 | 1,478.3 | 1,506.3 |
| Direct native translation | 356.5 | 13.9 | 128.9 | 499.2 |
| Simple native compiler | 375.6 | 14.0 | 56.2 | 445.8 |
| Native compiler with search | 963.9 | 13.9 | 39.7 | 1,017.4 |

The first full pass includes the median of the combined index and query time. Component medians can differ slightly from that total. Native setup includes converting the rows to a compact array. SQLite gets a loaded table and pays for both indexes. The native calls return one Python tuple per query. Preparation includes code generation, Clang and validation. The search also pays for all rejected candidates, synthetic checks and tuning. We charge the original program discovery cost of 750 ms once if starting from the earlier examples. It is shared by the interpreter and all native methods, so it cancels in comparisons among them. Development time, input collection and independent test scoring are excluded.

The big gain came from native execution. Searching beyond the simple compiler improved query time by **1.42×**. Its one-time premium was 588 ms. At the measured full-table average it would need about 428,000 uncached calls to recover that premium on a fixed table. This is a projection. There are only 11,982 distinct file queries here, so a static workload could cache answers.

[Search log and counterexamples](frozen.json) · [First comparison](benchmark.json) · [Lifetime cost calculator](policy.py)

## Test the estimate on changing data

We reran the two strongest native methods on 64 overlapping prefixes of the test history. Each new prefix adds 32 commits. The first has 16,017 commits and the last has 18,033. Each refresh rebuilds both indexes and asks once about every file present. The methods alternate running first. The counts below include one compilation and validation bill per method.

| Refreshes | Queries so far | Simple compiler | Compiler with search |
|---:|---:|---:|---:|
| 1 | 9,779 | 433 ms | 1,007 ms |
| 32 | 317,035 | 2,198 ms | 2,372 ms |
| 45 | 449,121 | 2,955 ms | 2,959 ms |
| 46 | 459,376 | 3,012 ms | 3,005 ms |
| 64 | 658,633 | 4,186 ms | 3,922 ms |

The compilers agreed on all 658,633 answers. SQLite independently checked 32 answers per refresh. Repeating the preparation measurements gave the same crossover using the same recorded execution times. These are correlated snapshots, with no incremental index maintenance or cached answers. The precise crossover depends on the workload and local timing.

[Refresh measurements](refresh.json) · [Replay code](refresh.py)

## Does the saved rule transfer?

We independently [synthesized a second program](second-program.json) for the three other commits sharing the most files with a given commit. A signature based on repeated column positions recognized the same four-step structure with the columns exchanged. The rule preserved the new output length. Its first execution used no new plan search. Every result matched SQLite on 18,033 test commits. Reusing the rule took 23.6 ms for the queries versus 29.1 ms for simple native compilation in the initial comparison.

After that run we allowed a fresh search. It picked a slightly different implementation, combining only the second pair of steps. A separate nine-pass comparison gave 24.2 ms of query time for reuse and 24.8 ms for the fresh plan. The stronger finding is the avoided search. With compilation, checking and indexes included, reuse took **425 ms** and fresh search took **968 ms**. Both share the second program's 443 ms discovery cost. The rule was already paid for on the first problem. We also checked 6,624 generated cases with varied columns, result lengths, duplicate rows and missing IDs. This tests reuse within one family of computations. It does not establish general compiler learning.

[Transfer results](transfer.json) · [Retuning log](counterfactual.json) · [Independent checks](audit.json)

## Reproduce locally

Use Python 3.10 or later and Clang with the parent directories intact. The scripts use only local data and the Python standard library. Run in a copy to preserve the original measurements. The runs overwrite their own result files. The Markdown describes the recorded run. Timing can change both the winning plan and the crossover.

```sh
python3 -B optimize.py
python3 -B benchmark.py
python3 -B reverse.py --acquire
python3 -B reverse.py --evaluate
python3 -B refresh.py
python3 -B validate.py
python3 -B chart.py
python3 -B policy.py
```

[Code generation](native.py) · [Sparse operations](walk.h) · [Search](optimize.py) · [Benchmark](benchmark.py) · [Second task](reverse.py) · [Validation](validate.py)
