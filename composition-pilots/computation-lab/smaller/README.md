# Learn the same query with six instructions

The question is which five other files most often changed with a specified file. A symbolic search found a program that gives the same ordered answers as SQLite for **11,982 of 11,982** files. The machine has no instruction for frequency ranking, dropping the original query or taking the first five entries.

[Experiment plan](protocol.md) · [Six-instruction search](cursor.json) · [Execution trace and timings](comparison.json) · [Column placement check](positions.json) · [Original experiment](../README.md)

## What we gave it

Each record is a row of four integers. Each row has an edge to the value in each column. Start with a single weight of one at the queried file ID, an empty scratch register, an empty output and a cursor on column 0. Each instruction is a function on that state.

| Instruction | Effect |
|---|---|
| `next` | Advance the column cursor by one, wrapping to zero. |
| `step` | Move the weights along the current column's edges. A value leads to all its rows. A row leads to one value. Add weights that arrive together. |
| `save` | Copy the active weights into the scratch register. |
| `mask` | Remove active keys also found in the scratch register. |
| `negate` | Reverse the sign of each active weight. |
| `pop` | Remove the smallest pair (weight, ID) and write the ID to the output. Do nothing when empty. |

The eight-instruction version has one step per column in place of `next` and `step`. The original count of 21 included 12 ordered column pairs and four different prefix lengths. Reducing eight to six changes how the program addresses a column. Reducing 21 to eight also changes the state representation. Addition, a scratch register, masking and a minimum operation with the desired tie order are significant supplied capabilities. This is not a proof of minimality.

## The actual 18-instruction program

```
next next step
next next next save step step
next mask step
negate
pop pop pop pop pop
```

In the original layout, column 2 holds file IDs and column 1 holds commit IDs. The learner received integers without these names. We added the line breaks.

### Trace of file 541

| After instruction | Effect during the run |
|---|---|
| 3 | Reach three rows containing file 541. |
| 7 | Save those three row IDs. The cursor is now on column 1. |
| 8 | Reach commits 6, 568 and 571. |
| 9 | Reach all 58 rows belonging to those commits. |
| 11 | Remove the three saved rows. This leaves 55 rows. |
| 12 | Move to file IDs and sum weights. The 55 rows reach 51 distinct files. |
| 13 | Negate the weights. The first three pairs are (-3, 314), (-2, 451) and (-2, 522). |
| 14 to 18 | Remove one pair at a time. The output is **314, 451, 522, 16, 42**. |

This method removes the original file before counting. Only the query's rows were in the scratch register. Negating the weights makes the smallest weight correspond to the most frequent file. The smallest ID wins a tie. Five writes reproduce the length limit. On the 207 test queries with fewer than five results, the remaining writes had no effect.

## Cost and controls

| Machine | Learned length | Candidate extensions across all rounds | Exact matches | Time for 512 queries |
|---|---:|---:|---:|---:|
| Original, 21 choices | 5 | 12,821 | 11,982 | 135.2 ms |
| Four explicit column steps, 8 choices | 12 | 204,136 | 11,982 | 200.8 ms |
| Cursor, 6 choices | 18 | 180,798 | 11,982 | 202.3 ms |

The six-instruction search fitted three examples selected by successive counterexamples, then verified all 309 discovery files. The first successful candidate for the first example needed no sign reversal. File 564 exposed that error. File 541 then exposed the missing exclusion. All four searches, including the controls below, reproduced the exact same program traces and proposal counts when rerun.

The searches use breadth-first enumeration, merging identical states on the current examples. The new search rejects output prefixes that already disagree, empty states that cannot emit required answers and programs too short on remaining steps to finish writing. Its limit is 500,000 proposals per round. The length limits are 7, 14 and 20, respectively. Each proposal has a different cost across machines. Raw counts measure search effort within these settings. The six-instruction run took about 0.75 seconds to search and verify on this machine.

Times are medians of five shuffled runs on the same seeded 512 queries, including building fresh lookup tables. They exclude search and cache selection. We timed all storage choices for the value-to-row lookups used by each new program on a separate tuning table. Both selected columns 1 and 2. We reused the original program and cache choices, then reran all three on the same data. This is a repeat of a known task. No new test distribution was introduced.

- [Presence only](presence.json). Collapsing all paths to one vote per reached node prevented a match on even the first two examples within 14 steps.
- [No scratch register](no_memory.json). Removing `save` and `mask` from the eight-instruction machine prevented a match on the first four examples within 14 steps. These failures are bounded by the machine and search length.
- [Column placement](positions.json). We retrained for all 12 ordered positions of the file and commit columns, leaving the other two in relative order. The searches took 129,330 to 332,256 extensions. After translating column addresses and removing cursor moves, all 12 produced the exact same eight-instruction-machine program. We checked all discovery queries per layout and reused the test result for identical translated programs. These are 12 encodings of one task.

## Reproduce

The parent directory contains the three anonymized tables, original program and reference SQL. Run in a copy of this directory with Python 3.10 or later. The scripts replace their respective result files. Timings vary.

```sh
python3 -B search.py
python3 -B extra.py
python3 -B compare.py
python3 -B permute.py
```

[Machine](basis.py) · [Breadth-first search](search.py) · [Extra searches](extra.py) · [Checker](compare.py) · [Placement test](permute.py)
