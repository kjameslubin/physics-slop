# Reverse engineer one useful computation

[Try the four programs](replay.html) · [Experiment plan](protocol.md) · [Saved search](frozen.json) · [Test results](results.json)

Suppose you have just opened a file. Which five other files most often changed with it? This could drive a related-files panel in an editor.

This experiment uses 82,460 rows from 20,337 non-merge commits in a local STRATO checkout. It uses file names and commit boundaries to make numbered records. It does not read the source code of the files. Only integer tables are included. The developer queries are simulated.

## What actually happens

1. A teacher runs [a SQLite query](reference.py). It can answer any file ID. The learner cannot inspect the query.
2. The [learner](machine.py) gets 939 rows of four opaque integer columns and the answer to one question. The columns encode directory, commit, file and extension. Each type has distinct IDs. The search knows the width of the table and the input ID.
3. The machine can execute 21 instructions. Twelve traverse an ordered pair of columns. Each uses the current list as keys and collects one output per matching row, keeping duplicates. Other instructions remove the input, remove duplicates, sort by number or frequency, or retain a short prefix. Frequency ties use the smaller ID first. We supplied the operations. The learner chose the sequence.
4. Search enumerates programs in order of length. It combines equivalent intermediate results on the examples seen so far. It tests a candidate on more files until it finds a disagreement. The disagreement becomes a new example, and search restarts. The verifier ultimately asked SQLite about all 309 discovery files.
5. A separate tuning pass tries caching neither traversal, each traversal alone, and both. It times construction plus 128 queries on another 2,048 commits. It freezes the program and selected caches before evaluating the remaining history.

## Watch it change its mind

In the [replay](replay.html), start with program 2 and file 541. Select program 4 while keeping the same file.

| Source | Answer |
|---|---|
| Second proposal | 314, **541**, 451, 522, 16 |
| SQLite | 314, 451, 522, 16, **42** |
| Final program | 314, 451, 522, 16, **42** |

The second program included the input file. The third tried expanding the search to the entire folder. It fit the three examples then in use, but it performed worse overall. This shows how a wrong idea can survive several examples.

| Candidate | Fits this many examples used in search | Exact results on all 309 discovery queries |
|---|---:|---:|
| Sort by ID | 1 | 143 |
| Rank by frequency | 2 | 165 |
| Also follow the folder | 3 | 106 |
| Exclude the input before ranking | 4 | 309 |

The resulting five instructions find the file's commits, list all files from those commits, remove the input file, rank by frequency, and take five. This program runs without further supervision. The replay executes each proposed program locally in JavaScript against the discovery table.

## Cost and verification

The search tried 12,821 candidate extensions. Discovery, including verification, took 356 ms. Cache selection took another 261 ms. These are one-time local observations. Subsequent work must pay those costs if it needs to learn a different program.

The test used 18,033 other commits, 74,505 rows and 11,982 unique files. The machine rebuilt the indexes using new IDs. It reproduced every ordered result, including 21 empty results and 186 nonempty results shorter than five. A separate Python implementation also agreed with SQLite. All three splits come from the same repository. The test measures reproduction of the query, not the usefulness of the suggestions to a developer.

| Approach | Median setup | Median 512 queries | Median combined |
|---|---:|---:|---:|
| Learned program, scanning | <0.1 ms | 1,194.4 ms | 1,194.4 ms |
| Learned program, both caches | 8.0 ms | 122.5 ms | 130.5 ms |
| Hand-written Python | 8.0 ms | 101.3 ms | 109.3 ms |
| SQLite, two hand-written indexes | 27.3 ms | 61.2 ms | 88.2 ms |

Five runs used the same seeded 512 queries in randomized method order. Each trial includes fresh index construction. The combined column is the median of totals and can differ from the sum of the two separate medians. Data loading, training and timing of cache alternatives are excluded. The speedup over a scan comes from a supplied caching mechanism. The learned program was slower than both hand-written controls. No neural model was used.

## Reproduce offline

The three numbered datasets [fit](fit.json), [tune](tune.json) and [test](test.json) are sufficient. In a copy of this directory run the following commands with Python 3.10 or newer. They regenerate the results and replay, so timings will differ.

```sh
python3 -B fit.py
python3 -B check.py
python3 -B replay.py
```

The optional [data collector](data.py) uses Git's reverse topological order, ignores merges, disables rename detection and filters to five source extensions. A path can mean an addition, modification or deletion. No attempt is made to follow files across renames. Only the table and codebook assignment are split. The numeric ID space is independently randomized in each split.

The most important follow-up is about reuse. Save this program as a callable operation. Give a learner a second hidden computation and compare it with the same learner starting from scratch. Use tasks chosen before reviewing performance, including cases where this particular operation is irrelevant. Charge for library maintenance and every failed search as well as successful calls.
