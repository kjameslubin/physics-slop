# Can learned loops make a shell controller cheaper?

**Yes, compared with a neural call for every step. A 59-entry lookup table captured nearly all of the speed gain.** The learned loops reduced neural decisions without reducing reads or changing any command result. This pilot measures execution of known behaviors on new inputs. It leaves the cost of learning new behaviors open.

[Protocol](protocol.md) · [Training records and learned loops](results/library.json) · [Held-out results](results/test.json) · [Weights](results/weights.npz)

## What ran

The measured run used macOS, Python 3.14.6 and NumPy 2.4.1. The local sandbox denied Docker socket access. The Docker build and Linux execution remain unverified. The Python entry point, JSON export, unpacker and counts were tested on macOS.

Each session runs 40 commands on a disposable tree. The teacher uses local shell utilities. Each tree includes a different public CPython source module copied from an explicit allowlist, files with spaces, a hidden entry, symlinks, a broken link, nested directories, an empty file and a final line without a newline. We used 12 modules for training, four for development and 12 for testing. The test files had 680 to 2,786 lines, compared with 64 to 351 for training. We also increased directory depth and width. The 40 command templates repeat. There are 12 independent test trees.

| Controller | Exact commands | Neural calls | Time for 480 commands |
|---|---:|---:|---:|
| Neural action at every step | 480 | 249,603 | 706.3 ms |
| One common sequence per learned token | 480 | 92,368 | 327.8 ms |
| Learned loops with branches | 480 | 1,644 | 84.4 ms |
| Cache primitive predictions | 480 | 59 | 93.6 ms |
| Cache predictions with loops | 480 | 42 | 79.4 ms |
| Direct table from demonstrations | 480 | 0 | 87.6 ms |

Times are medians of the summed controller and interpreter execution times for seeds 14, 52 and 90. We rotated evaluation order per tree and seed. Numbers include local file and directory interactions and resource cleanup. They exclude fixture construction, shell reference runs, fitting, token mining, model loading, result serialization and scoring. All methods ran against the same warm files within a tree. The timings are specific to this Python implementation. A small difference between the fastest methods does not establish a reliable advantage.

All six methods gave the same answer, primitive count and observation count on every command in each seed. There were 249,603 VM instructions, 90,385 charged interactions and 87,991 read or iterator requests per test pass. Each charge represents a VM interface operation such as opening a directory, requesting a line or checking one entry. End-of-stream requests count. Python buffering means that these counts differ from physical reads and OS system calls. The interpreter performs extra host work inside some operations, including validating a directory change.

## Example from the test set

The first held-out file was a copy of the 926-line standard library module `calendar.py`. The match pattern was the literal string `def ` with a trailing space.

| Query | Neural decisions, primitive | Neural decisions, loops | Line requests in both |
|---|---:|---:|---:|
| Output all matching lines | 2,854 | 6 | 927 |
| Output the first matching line | 102 | 5 | 33 |
| Output the first match for an absent pattern | 2,782 | 4 | 927 |

One mined token has three transitions. When ready it requests a line. When it receives a line it tests the supplied pattern. On a miss it advances. On a match or end of stream it returns control. This token can stop at different times. The demonstrator already used early exit. Compression preserved that behavior.

## What the learner received

- The [interpreter](machine.py) has 19 operations and 16 observation types. It supplies iterators, a stack, registers for operands and paths, matching, sorting and output. The controller sees only the task ID and latest observation type. It has no filesystem snapshot. The runtime binds operands. The controller cannot invoke a shell.
- The [training code](training.py) uses a hand-written demonstrator for all six commands, with a separate goal ID for first-match grep. It verifies all 480 demonstrations against the [reference utilities](episodes.py). It supplies 44,067 action labels, which reduce to 59 distinct pairs of goal and observation. All pairs have unambiguous next actions. The direct table exploits this fact.
- The [miner](vocabulary.py) finds repeated paths between visits to the same observation within a goal. It merges consistent transitions and ranks candidates by a simple estimate of saved symbols less twice the number of transitions. One candidate per goal can enter the library. Six qualified. Directory changes had no repeated loop. The straight sequence control uses the most frequent high-saving path of the same token once, stopping on mismatch. It uses the same expanded neural weights.
- The 2,475-parameter feedforward policy trains on the distinct pairs with equal weight. Each seed starts with 100 full-batch updates. The two branches train for 140 more updates on the same inputs. Both use the same padded matrices with eight spare action slots. The expanded branch copies weights and splits the probability of the first action. The maximum observed probability discrepancy at the split is below 0.000001. Both branches use about 50.35 million matrix multiply-accumulates after the fork. The loop miner costs extra, about 11 ms in this run. The training budget controls matrix work, not all overhead.
- The comparison in [run.py](run.py) counts a cached decision only on a cache miss. Each cache starts empty for each seed and split, then persists across trees. Timing still includes the lookup on every dispatch. The direct table stores the verified labels without a network.

## Scope of correctness

Commands are `ls -1` on a directory, physical `cd` including the previous directory, `find path -type f`, `cat`, `wc -l` on redirected input, `grep -F` and `grep -F -m 1`. The interpreter retains its own current and previous directory state throughout each session. For the reference, the harness keeps these registers and uses a child shell to check each physical change. It supplies the previous path for a dash. It checks every command's output, status and both directory registers. We ignore stderr and the echo from `cd -`, normalize find order and wc padding, and reduce status to success or failure except for grep. There were 156 nonzero reference statuses, including no-match results.

This experiment uses curated action traces and a small network. It does not infer programs from syscall traces, learn navigation or loop semantics from scratch, train a transformer, measure transfer to new tasks, or use a public Git checkout. The generated data does not include personal files. No system-wide event listener was installed.

## Reproduce

For a local Docker engine, run the following from this folder.

```sh
./docker-run.sh
```

The [Dockerfile](Dockerfile) uses the public Python 3.14 slim image and a pinned NumPy wheel. A build can require public downloads. The [runner](docker-run.sh) selects a local Unix socket and uses a narrow [.dockerignore](.dockerignore) allowlist. The experiment runs as an unprivileged user with no network, no host mounts, a read-only root and scratch space in memory. The runner writes a new results folder and never replaces the macOS evidence. It needs Python 3 on the host to unpack its JSON report. Exact module contents and counts can vary by Python release. Check the module hashes in each run.

For a native run with Python 3.14 and NumPy, use a new folder for comparison. The resident shell tools must support the command forms above.

```sh
python3 -B run.py all --out repeat
python3 -B verify.py repeat
```

To inspect saved results without training or reading any input modules, run `python3 -B verify.py results`. The [verifier](verify.py) checks internal consistency and reports differences. It does not independently prove that the programs are correct.
