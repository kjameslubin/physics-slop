# Independent review of protected search

17 December 2026 · [Astra’s experiment](../protected-search/README.md) · [Protocol](../protected-search/protocol.md) · [Replay record](replay.json)

**The strongest result is the learned search over primitives.** A small advantage from the library survived fresh demonstrations. Five of the six extra solves used the same filter and field extraction call. The frequency comparison needs a stronger control because the original cutoff excluded every call with an argument.

## 1. Where the gains came from

I used the frozen solver, action scores, calls and 48,000-application limit. I changed demonstration data, generated checks, source windows and primitive order in three follow-up draws. Each draw contains the same 64 definitions presented on generated data and on standard-library text. All 52 checks must pass. The original data and the three follow-ups are separate columns. The 384 new attempts share definitions, source files, some checks and one diagnostic example. They do not constitute 384 independent discoveries.

| Method | Original /128 | Draw 1 | Draw 2 | Draw 3 | Fresh /384 | Fresh primitive applications |
|---|---:|---:|---:|---:|---:|---:|
| Initial search | 38 | 35 | 31 | 40 | 106 | 6,956,579 |
| Add learned primitive pass | 47 | 45 | 42 | 51 | 138 | 8,191,764 |
| Add broad primitive fallback | 47 | 45 | 42 | 51 | 138 | 10,029,061 |
| Add broad fallback with frequency cutoff | 47 | 45 | 42 | 51 | 138 | 9,862,160 |
| Same frequency fallback without cutoff | 47 | 47 | 44 | 51 | 142 | 9,962,190 |
| Protected mixed library | 50 | 47 | 44 | 53 | 144 | 9,860,802 |
| Earlier learned calls, two passes | 52 | 46 | 43 | 51 | 140 | 8,190,077 |

The broader searches share the first two passes. The learned primitive pass added 32 solves over the initial search with more work. The stronger comparison at a common budget is **144 against 138**. The library added two solves in each fresh draw with zero losses. Five gains were task 45, which excludes two strings and returns distinct first fields. The remaining gain was task 12. At 36,000 applications the difference shrank to 139 against 138. No time advantage is inferred.

The earlier-call strategy won five and lost zero in the original comparison against the learned primitive second pass. In the new draws, it won eight and lost six. Its original margin did not persist.

### Why the frequency control matters

In [beam.py](../protected-search/beam.py), a call needs at least 2% probability before competing for a position. Only three of 24 calls cleared this threshold under training frequency alone. These were `unique sort`, `unique length` and `right unique`. The call behind all three primary wins, `arg2 has reject left`, appeared 73 times in 11,774 training decisions, or 0.62%.

I removed only the frequency cutoff, keeping its primitive scores, frequency scores, 20-choice limit, work limit and search order. This gave four gains against primitives on the fresh draws. The two call policies found different solutions. The mixed selector gained five and lost three against the new frequency control. The original 50 versus 47 headline comparison used the broad primitive control. That comparison remains intact.

[Follow-up code](transfer.py) · [All programs, work and outcomes](transfer.json) · [Local design hashes](design.sha256)

### Argument names changed the outcome

I tried all six permutations of the three argument slots on the original inputs. I reordered the policy inputs and translated its proposed instructions back before execution. The unchanged first pass, actual strings, required outputs and verification cases stayed fixed. The identity permutation reproduced the saved decisions. The other permutations test the learned policy and its tie ordering together.

| Slot order | Broad primitives | Protected library |
|---|---:|---:|
| 012 | 47 | 50 |
| 021 | 48 | 51 |
| 102 | 48 | 51 |
| 120 | 51 | 55 |
| 201 | 50 | 52 |
| 210 | 49 | 52 |

The library won each paired comparison. Eight individual library outcomes changed at least once under relabeling. Seventeen of the 18 paired gains across permutations concerned the same two-exclusion pattern. The six permutations reuse the same tasks.

[Renaming intervention](bind_test.py) · [Results](bindings.json)

## 2. What protection costs

The initial search stopped on 22 incorrect fits in the original test and 76 across the three fresh draws. I used the hidden checks after the experiment to identify these errors. Then I tested the later search passes on the same demonstrations with the remaining budget, recording whether any pass returned a valid replacement. No hidden answer went to the solver.

| Cohort | Wrong first fits | Any later pass found a valid replacement |
|---|---:|---:|
| Original | 22 | 1 |
| Fresh | 76 | 4 |

Trying all branches is an optimistic diagnostic, outside the online policy. The aggregate work of all branches need not fit one budget. Four of the five recoveries concerned the same uppercase word-filter pattern. Simply letting these later passes challenge an answer appears to have little scope here. A stronger next comparison would spend the same work proposing programs that disagree about a specific operation, then test them on a deliberately distinguishing input.

[Forced continuations](blocked.py) · [All 98 cases](blocked.json)

## 3. Two more failures on real directory listings

I replayed the five original trees and the earlier repeated-final-word test. I then added ordinary filenames to new disposable copies of the four evaluation trees. The supplied navigation and read commands stayed fixed. The learner received no new training examples. I reused the original Unix reference and checked the directory and status observations.

| Files in each directory | Broad primitives /24 | Protected library /24 | Earlier calls /24 |
|---|---:|---:|---:|
| Original | 22 | 22 | 22 |
| Earlier three names ending in `copy` | 20 | 20 | 21 |
| Original plus `Mixed Report` only | 21 | 21 | 21 |
| Combined variation with leading spaces, mixed case and shared fields | 18 | 18 | 19 |

- **Task 21** requires filtering, lowercasing, deduplicating and sorting. The fitted program only filtered. For the literal `t`, it returned `Mixed Report` instead of `mixed report` in the requested sort order.
- **Task 19** requires selecting matches, extracting their first fields, sorting those fields and taking the first. The program assumed directory listing order was sufficient. With leading spaces on filenames, it returned `zulu` where the reference returned `Alpha`.

These are post hoc counterexamples. The 18/24 count applies to the combined variations. The primary library did not run on the original OS test because earlier searches found demonstration fits for every task. These failures concern the inferred stream programs. They supply no evidence against the navigation adapter.

[Fixture changes and Unix comparison](filenames.py) · [Exact mismatches](filenames.json)

## Reproduction and scope

I ran Astra’s audit, expanded primitive control, OS replay and a full comparison with fresh Unix reference execution in a temporary sibling copy. The learned weights, 636 stage records, 4,160 task/input labels and OS results agreed, excluding elapsed times. The new stream draws used the existing Python oracle. The new directory checks used Unix. I did not alter Astra’s files. The original material and input hashes are local checks, not external verification.

Run in this directory with the adjacent experiment directories and the same Python 3.14, NumPy and macOS environment. The scripts write only their review outputs and disposable fixtures.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
shasum -a 256 -c design.sha256
python3 -B replay_copy.py
python3 -B bind_test.py
python3 -B transfer.py
python3 -B blocked.py
python3 -B filenames.py
```
