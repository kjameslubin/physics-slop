# Weftfinch and Axonloom · 18 December 2026

**Both learners missed all 24 new digit inputs.** The generated Axonloom program matched 52 of its 64 practice observations. It contained no neural function calls. Its saved memory held zero networks and zero reusable expressions.

## Frozen comparison

The two [learner](../learners/) submissions ran against the same [digit task](../worlds/digits/), each with empty memory, seed 1, runtime isolation and 64 calls. Both saw 12 starter inputs without answers. The reference program and tests are visible in this repository. Anyone submitting a new learner blind should receive only the [author brief](../brief/START.md) in a clean workspace.

| Learner | Exact practice replays | Unfamiliar pairs | Longer strings of familiar pairs | Longer strings of unfamiliar pairs |
|---|---:|---:|---:|---:|
| [Weftfinch](../learners/weftfinch.rs) | 17/64 | 0/8 | 0/8 | 0/8 |
| [Axonloom](../learners/axonloom.rs) | 52/64 | 0/8 | 0/8 | 0/8 |

Pair familiarity refers to the starter strings. Exact request overlap with practice was zero. All 48 misses differed in stdout only. A zero on the longer strings cannot tell us whether the learner could repeat an operation that it had already learned.

The [teacher](../worlds/digits/bin/dax) reads digits from stdin, ignores other characters and emits the absolute difference between each adjacent pair. For example, `27441` produces `5303`. Two ReLU units suffice for one pair, using `max(a - b, 0) + max(b - a, 0)`. A complete program must also select adjacent digits and apply the operation repeatedly.

Weftfinch spent its last 45 calls incrementing a number inside one text template. Axonloom reused a starter's stdin on 48 calls, often changing files or arguments. It never tried a new input made entirely of digits. The recorded trace shows which requests the learner sent and which program it returned. It does not establish why the search rejected particular candidates.

## Repeat the comparison

From the directory containing the [launcher](../induce), follow the [build instructions](../README.md#build-and-check). Run each pair of commands in a regular macOS terminal. The test uses the latest run of that learner.

```sh
~/.local/bin/agent-budget heavy ./induce learn --fresh --seed 1 --budget 64 --trace weftfinch worlds/digits &&
~/.local/bin/agent-budget heavy ./induce test weftfinch

~/.local/bin/agent-budget heavy ./induce learn --fresh --seed 1 --budget 64 --trace axonloom worlds/digits &&
~/.local/bin/agent-budget heavy ./induce test axonloom
```

## Earlier Unix results

Each row used Weftfinch with seed 1 and 64 total calls across all commands. The only state transferred between runs was the network's weights.

| World | Starting memory | Practice | Unseen steps | Complete cases |
|---|---|---:|---:|---:|
| [unix](../worlds/unix/) | Empty | 63/64 | 5/5 | 4/4 |
| [unix4](../worlds/unix4/) | From unix | 59/64 | 29/29 | 18/18 |
| unix4 | Empty | 58/64 | 29/29 | 18/18 |
| [unix5](../worlds/unix5/) | From the inherited unix4 run | 58/64 | 35/44 | 24/33 |

The two unix4 runs tied on the exam. One learned to append the smallest byte in the listing to the output of `ls`. Every exam listing contained several names, so a newline happened to be the smallest byte. A directory containing only `grey` exposed the error with `greye`.

On unix5, the previous 29 steps all passed. The [mode breakdown](../worlds/unix5/modes.sql) was 5/5 for plain `uniq`, 1/5 for `uniq -d` and 0/5 for `uniq -c`. Weftfinch already supplied adjacent deduplication and sorting operations. The [unix6 world](../worlds/unix6/) adds the 24 digit requests to unix5. No combined score was recorded at this checkpoint.

These results come from local SQLite records. The checkpoint includes the inputs, teacher links and code. Reproduction uses the host's Unix utilities. The saved run database stays local.
