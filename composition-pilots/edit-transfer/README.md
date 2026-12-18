# Learn a repository edit from two examples

This is a feasibility study. The census ran on local STRATO history. No learner has seen these tasks yet.

## A task for the learner

Start from the parent revision. Show two before-and-after examples of one change. Supply all the other candidate files in their old state. Hide the list of affected files, the commit message, the new revision and later history. Ask for one executable transformation. Apply it in an isolated copy and compare the output with the historical change. The program must also know when to leave a file alone.

For a first pass, use import changes. The unit of prediction is a source file. Compare its old and new import lines, ignoring unrelated edits. The edit supplied by the demonstrations can be used as a literal. The hard part is finding a condition for applying it. Let the learner request one additional example when candidate rules disagree. Charge for that answer. Report zero-query and one-query results separately.

## How to measure progress

1. Split by time and group duplicate or backported edits. Keep the examples examined during design in the development set. Reserve new change families and a separate repository for evaluation. Establish baselines before tuning.
2. Compare global replacement, directory and package rules, literal patch replay, retrieval of old changes, and a fixed program search. Compare a growing library against the same search with the library reset. Allow both methods the same primitive operations and budget. A neural ranker can be added as a separate comparison.
3. Record exact matches for whole migrations, false edits, missed edits, abstentions, examples requested and total elapsed time. Include search, library construction and maintenance. Keep historical agreement separate from correctness. A commit can omit files, or use context that two demonstrations cannot convey.
4. Test richer edits after the initial comparison. For example, change the order of call arguments while preserving nested expressions, update imports and avoid touching shadowed identifiers. Measure whether previously learned programs reduce the cost of these new tasks.

## How to read the census

[Counts](counts.json) · [Read-only code](census.py)

The scan uses commits reachable from the local checkout's HEAD. It excludes merges and root commits from the edit counts, disables rename detection and counts existing modified files only. The first pass requires 1 to 40 added plus deleted lines per file and groups by extension. A commit can count in several extension groups. The candidate count is an upper bound within this filter.

The Haskell pass compares multisets of changed lines starting with an import declaration. The filter handles a restricted set of characters and cancels identical additions and removals. It does not parse multiline imports or identify intent. Five files must have the same nonempty import change. Where multiple substitutions qualify, the before-and-after check uses the largest one, with a deterministic tie break. Each triple in the output gives group size, original number of matching files, and paths that retain the old line. Other edits or deletions can make these numbers fail to sum.

The paired checks require the files that lost the old line to be precisely the files that gained the new one among original matches. They also test every single directory and its complement as a possible selector. This test uses the answers and only measures whether that shortcut exists.

Run locally with Python 3, Git and awk. The script prints aggregate counts only. The checkout stays unchanged.

```sh
python3 -B census.py REPOSITORY
```
