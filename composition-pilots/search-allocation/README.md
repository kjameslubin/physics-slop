# Where to spend the next search step

17 December 2026 · [Individual searches](runs.csv) · [Summary](totals.json) · [Replication plan](replication.md) · [Final records](replication.json)

**Two searches that can pause and resume found the same 64 programs in 47.1% fewer proposals than a single beam of equal total width.** Most of the gain came from keeping the alternatives separate and comparing them early. Learning the comparison saved another 1.4% over a simple rule. That small difference came entirely from one operation.

## Final replication

Every project has a working configuration file. It points to a real directory with plausible files. The current directory also has plausible files. I held each tree and both arguments fixed, then asked for the same computation on each directory in turn. Only the example outputs change. Both searches have the original 14 calls. The single beam also puts the two new path calls first. The split solver tries both new bindings, charges both, and starts its second search at the resulting path. The original search can still find that path the longer way.

Eight operations × two locations × two argument orders × two new sets of projects give 64 searches per method. These are repetitions of eight definitions. Each search sees six examples and two unlabeled trees. A first answer must pass 48 fresh checks and 24 additional stress checks. A miss or wrong first answer costs 24,000 proposals. All methods share that cap across all their work. One proposal means attempting an instruction on a batch of examples. A saved call counts as a single proposal. The primitive count includes its internal calculations.

| Policy | Total beam slots | Correct by 10k | Correct by 24k | Charged proposals | Primitive operations |
|---|---:|---:|---:|---:|---:|
| Single, newest first | 192 | 60 | 60 | 280,180 | 27.88M |
| Two × 96, learned comparison | 192 | 56 | 60 | 256,252 | 26.78M |
| Single, newest first | 384 | 56 | 64 | 280,092 | 31.90M |
| Two × 192, alternate every 32 proposals | 384 | 48 | 64 | 259,414 | 31.63M |
| Two × 192, compare after 32 observations | 384 | 60 | 64 | 188,118 | 23.12M |
| Two × 192, one layer, handwritten | 384 | 64 | 64 | 150,198 | 18.46M |
| Two × 192, one layer, learned | 384 | **64** | **64** | **148,086** | **18.21M** |

The 384-slot comparison saved 132,006 proposals and 42.9% of primitive operations. All 64 pairs have identical expanded programs. Summed search time fell from 13.38 to 8.37 seconds, including allocation and feature calculations. Four workers shared the machine. Times are approximate. Matching retained beam slots does not guarantee equal memory use. Each search has its own visited set and pending candidates. At 192 total slots, savings fell to 8.5% and the split solver lost four solves at the tighter 10k cutoff. Single-beam width also affects cost.

Example from seed 66043571, marker in slot 0. Return the sorted distinct matching filenames in the configured directory. Both searches found the following program.

```
f14             find the nearest marker and resolve its contents
f8              find the matching regular files recursively
map(base)       take each filename
unique          remove duplicates
sort            put the filenames in order
```

The single 384-slot beam took 16,396 proposals. Two 192-slot beams took 7,247 in total. A different example exposed a limit of learning. The fitted policy chose the wrong directory first on two directory-count runs. The paused alternative solved both. The handwritten rule chose the wrong directory first on six runs. Their aggregate difference of 2,112 proposals came from that one goal. The two methods spent identical totals on the seven other goals.

## Why early evidence helps

A search can change directories. Later in a run both alternatives can see the same files. As a result, observing a filename loses some of its value as evidence of where a solution should start.

[This trace](trace.json) shows an order effect. At 27 proposals each search has tried every instruction available at its starting path. On one example, the ordinary search had seen 35% of the required names. Five proposals later it had seen 100% if the marker was in slot 1 and still 35% if it was in slot 0. The program `f11 f9` had walked up and scanned the whole project. That scan includes names from the desired directory. Neither argument order changed the task.

In the replication the first 32 attempts per search still counted. Only observations from the first complete layer contributed to the score. The learned first choice was correct on 62/64, up from 56/64 with the extra observations. Keeping that early score improved proposal cost by 21.3% relative to keeping the 32-attempt score.

[The allocator](allocate.py) gives the preferred search the next block. If it fails to find a fit, the other search resumes until both have had the same number of proposals. Boundaries are 32, 128, 512, 2,048, 8,192 and 12,000 per side. Confidence of at least 80% lets the leader go one stage further before resuming its competitor. The schedule, thresholds, two starting points and features are supplied by hand. The learner estimates the preferred side. It has no general policy for arbitrarily many library calls.

## What was learned

[Training](fit_allocator.py) used the five goal definitions from the [independent review](../typed-search-review/README.md), with six other batches and both scopes. Alternating 32 attempts yielded 60 verified races. I recorded differences in the two searches' evidence at equal effort before a winner emerged. The target was the search that found the verified answer first. A six-coefficient logistic model fit 108 such snapshots. Inputs measure numeric agreement, variation across examples, filename overlap, case-insensitive overlap and path-prefix agreement. Neither the task name nor the requested scope goes to the policy. The handwritten control compares the strongest exact count, filename or path evidence.

[Collection](model.json) cost 253,635 proposals and 17.04 million primitive operations. Fitting took about 1.5 ms. Training alone therefore cost much more than the gain over the handwritten control on the observed batch. There is no demonstrated net training payoff. The previous token prediction network and its output head were unchanged.

## Sequence of experiments and corrections

1. [Recovery diagnostic](restore.json). I reproduced all 88 late-call controls, including program, cost, and proposal count. When a different tokenization reaches an already visited state, I allow one more route only if the raw instructions are identical. I cache repeated transitions and charge each attempted extension. This restored 16/16 lost answers on the original set and 8/8 on the paired set. The original late-call score went from 16 to 32 of 48. Charge fell from 779,620 to 572,250, still above placing the call first at 494,926.
2. [First locked test](protocol.md). Under the initial 48 checks, the single beam solved 90/96 and the learned split solved 96/96. Both had eight false fits. The last matching name was always lowercase on some draws. [Extra checks](stress.py) with mixed case reduced those scores to 82 and 88. The single beam retained 192 states, the split retained up to 384. At two times 96 the split also solved 82. One implementation detail let a block crossing 512 contribute extra observations. [Enforcing the cutoff](cap_check.py) preserved every attempt count, program and interpreter cost for both scoring methods.
3. [Exploratory observation timing](initial.py). Recomputing the learned score during search cost 446,597 charged proposals on the 96 runs. Holding the early score fixed cost 400,517. Restricting evidence to one complete layer cost 360,293. All scored 88/96. A second set varied first and last names and exposed six programs confusing the last regular file with the last matching file. Across the two sets, the complete-layer learned and handwritten methods each cost exactly 651,839 proposals.
4. [Fresh replication](final.py). I froze the complete-layer rule and varied whether the last regular file matched the suffix in examples and tests. The opening table uses two new draws of the same eight definitions. The extra 24 stress tests were reused. This is a check on new projects within a known family. It does not establish transfer to arbitrary programs, large libraries or unfamiliar filesystems.

## Reproduction

Use Python 3 and NumPy with the existing sibling experiments intact. Run `python3 -B verify.py` here to verify the locks, refit the model from recorded races, check scores and program expansions, and export 2,560 comparisons. For a new run, copy only these scripts and the two protocol documents into a new sibling directory. The scripts create their own timing records and locks. They generate only temporary filesystem fixtures.

```sh
mkdir ../allocation-replay
cp *.py protocol.md replication.md ../allocation-replay/
cd ../allocation-replay
for name in restore fit_allocator experiment cap_check initial stress confirm layer trace final verify
do
    python3 -B "$name.py" || exit 1
done
```

The original review and earlier experiments are unchanged. The CSV includes repeat measurements of several data sets. Its rows are individual comparisons, not independent tasks.
