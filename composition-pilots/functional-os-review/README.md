# What did the new call buy?

17 December 2026 · [Original experiment](../functional-os/README.md) · [Rebuild record](replay.json) · [Review results](totals.json)

**The new call reduced the search required for four related tasks.** Each task used the same primitive program in both versions. Search found it about 30% earlier with the call. The effect depends on which partial programs the search keeps. A different order alone changed the original transfer score from two to seven out of eight.

I reproduced both weight sets, all eight lessons, all 60 primary searches, the additional controls, the eight transfer tasks, the pair experiment and the recorded pruning trace. I ran the original code in a temporary copy. All twelve JSON reports matched after removing times. This checks reproducibility with the same implementation. The changes below are separate, exploratory tests. The source files were unchanged.

## 1. Search order determines which programs survive

The primary result holds. The learner composed three saved operations and a count. Both the neural guide and a fixed order solved one composite problem in both argument orders on three sets of examples. No raw search solved it. All 24 selected library programs across conditions and guides also passed an extra suffix check.

The next experiment saved the pair that finds the marker and resolves its contents. I compared the original 14 calls with the same library plus the two argument bindings of that pair. I changed only the order of actions that take a path. All other operation orders, beam width 192, depth 16, goal rules, examples, probes and checks stayed fixed in the first three rows. No guide weights were used.

| Order and data | Attempt limit | Original calls | With pair |
|---|---:|---:|---:|
| Original order, original growth data | 24,000 | 2/8 | 2/8 |
| Calls first, oldest first, same data | 24,000 | 2/8 | 2/8 |
| Calls first, newest first, same data | 24,000 | 7/8 | 7/8 |
| Newest first, fresh examples and checks | 24,000 | 7/8 | 7/8 |
| Newest first, fresh examples and checks | 10,000 | 3/8 | 7/8 |
| Also require the extra 24 checks | 24,000 | 6/8 | 6/8 |
| Also require the extra 24 checks | 10,000 | 2/8 | 6/8 |

Both slot orders gave the same scores. Each row counts eight goals. The last two rows test the selected programs from the fresh runs without giving the solver new information. The extra checks expose a sorting error described below.

The [search](../functional-os/solve.py#L20) retains many ties in generation order. In the [original trace](../functional-os/reach.json) the correct list of basenames ranked 677 of 679 and was discarded. The most recent lessons happen to be the ones needed to find the configured path. This makes recency a useful diagnostic here. Its value on a different curriculum remains open.

I also shuffled all path operations together 24 times for the distinct-name count, using one slot order. I removed the two new calls from each permutation for the paired control. At 24,000 attempts the pair gained six solves and lost zero. Both versions failed on the other 18 permutations. Each gain used the new pair. These are 24 orders for one task. [Permutations and programs](sensitivity.json)

## 2. Measure the value on tasks that did not supply the pair

Three tasks supplied the pair. They were the primary task, the count of all files and the source directory name. I excluded all three from the cost comparison. Of the other six, four passed all 48 checks with the original question bank and newest-first order.

| Goal | First fit without pair | First fit with pair |
|---|---:|---:|
| Count direct matches | 13,146 | 9,237 |
| Count distinct matching basenames | 13,146 | 9,237 |
| Count matches ignoring letter case | 13,146 | 9,237 |
| Count matching lines in the configured file | 13,163 | 9,084 |
| Count subdirectories | Wrong | Wrong |
| Return sorted distinct basenames | Wrong | Wrong |

The four gains hold for every first-fit attempt limit from 9,237 to 13,145 inclusive. I chose 10,000 after examining the original runs and then ran both searches at that limit on fresh data. The tasks share a prefix and much of a search tree. The four gains show transfer within that family.

I reran the solver with its stop condition set to one fit. Both versions produced identical primitive code after expansion on all eight tasks and both argument orders. On the four correct tasks, summed over both orders, search attempts fell from 105,202 to 73,590. Inner operations fell from 5,822,705 to 4,212,085. The first-fit comparison uses no extra question.

**A possible reward for the pair** is the difference in attempts to a correct first answer, with failures charged the full limit. Across all six tasks in both orders this charge fell from 201,202 to 169,590 at a limit of 24,000. That saves 31,612 attempts, or **15.7%**, including the two failures per order. The score assigns no credit for giving a wrong answer early. These are costs under this scoring rule.

The original search continues to collect competing programs. At 10,000 attempts each arm actually spent 120,000 attempts across the six tasks and two orders. The pair used 3.8% more inner operations and solved four more tasks. At 24,000 both spent 288,000 attempts. The pair used fewer inner operations but more uncached observations. These results do not establish elapsed-time savings or repay a measured cost of discovery. [Fresh searches](fresh.json) · [First-fit searches](early.json)

## 3. One better question fixes the sorting error

The selected program sorted full paths, took basenames and removed duplicates. On the original checks this happened to put the basenames in order. On 24 additional projects it failed every time. For example, it returned `.secret.rs, zulu.rs, same.rs, alpha.rs` where the required order was `.secret.rs, alpha.rs, same.rs, zulu.rs`.

I added `aaa/zulu<suffix>` and `zzz/alpha<suffix>` to one of the 16 candidate questions. With a 24,000-attempt search, that became the only question on which the candidates disagreed. The existing rule selected it. Both libraries then picked a program that sorted the basenames, and it passed 24/24 in both orders. This intervention reused the candidate programs. It needed no further search. At 10,000 the correct alternative was absent and both abstained. Counting subdirectories remained unsolved.

Two details matter for the next experiment.

* The [verification generator](../functional-os/trial.py#L39) renames files that end in the old suffix. It leaves the old suffix inside backup names. Adding one file such as `miss.rs.old` with the new suffix removed 12 of 104 previously passing candidate occurrences across the primary library runs. All 24 selected programs still passed. These counts include repeated programs.
* The [miner](../functional-os/grow.py#L5) uses `success`, which depends on verification outcomes. I reconstructed the pairs using only the selected candidate after the question. Both pairs and their sources were identical. Use this version for future discovery and reserve separate data for the reward.

**Next test.** Freeze the search order and stopping rule before seeing the next tasks. Run paired searches with and without each proposed call. Include tasks where the new call cannot help, so competition for search space has a cost. Charge failures at the cap and subtract the cost of adding the call in the same units. Track inner work and elapsed time separately. [Challenge results](challenge.json)

## Reproduction

Run from this directory with Python 3.14 and NumPy. The scripts read the sibling experiment and write review results here. The original rebuild runs in a temporary directory.

```sh
python3 -B replay_copy.py
python3 -B order.py
python3 -B controls.py
python3 -B early.py
python3 -B challenge.py
python3 -B sensitivity.py
python3 -B totals.py
```

The original growth seeds were 32113 and 117239. The fresh examples used 530779 and the fresh verification used 764753. The extra projects used 904331 with deliberately varied names, an empty directory, mixed case, a backup and a hidden file. The text checks use lines with repeated, embedded and uppercase suffixes. The question change was designed after inspecting the failed program. All tests use generated local files. The new transfer checks use the supplied Python reference functions. The primary suffix check also uses the shell reference.
