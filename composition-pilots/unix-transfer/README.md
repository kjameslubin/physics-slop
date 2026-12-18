# Can a learner reuse a directory search to predict a build?

The learner inferred a graph traversal from real `find` results. It reused that traversal in a program that exactly predicted all 240 held-out `make` results. A simple rule for choosing loops without any `find` examples did just as well. The experiment shows reuse across two tools. It leaves the value of learning from a real environment open.

[Initial plan](protocol.md) · [Recorded examples](observations.json) · [Main results](results.json) · [Additional controls](controls.json) · [Stress tests](stress.json)

## A held-out example

Suppose the source for `os` changed. Ask `make` to build `glob` in our generated project.

1. Include `os` and follow all links to dependent targets. That gives 72 targets.
2. Include `glob` and follow the links in reverse to its prerequisites. That gives 13 targets.
3. Take the intersection. The six targets are `contextlib`, `fnmatch`, `genericpath`, `glob`, `os` and `posixpath`.

The dry run scheduled exactly those six recipes. Order has no effect on the score. See the [full sets](controls.json) under `example`. These are Makefile targets based on Python imports. They do not describe the Python installation process.

## What the machine had to learn

We supplied a graph, two input sets X and Y, one step along an edge in either direction, union, intersection, difference and a generic loop. The loop repeats an expression until the set stops changing. The evaluator rejects cycles and runs longer than the number of vertices plus one iterations. The 32 possible loop bodies use up to four syntax nodes, including the input variable. The search can combine these operations in any order. It keeps one expression per distinct output across the demonstrations, in increasing order of expression size.

The source examples used empty copies of the directory layout and Python file names from four standard library test packages. `find` ran on six starting directories for each of four filters. The learner received the immediate parent links, the start node X, a mask Y of objects passing the local filter, and the returned ID set. It never saw command names or file names.

All four inferred programs used the same loop. It starts at X, adds the immediate successors of all current members, and repeats until nothing changes. We gave the loop a one-node call when the saved syntax nodes exceeded its definition cost. This simple size calculation does not estimate a full encoding in bits. In one condition we also allowed a one-node call with the edge directions reversed. We supplied the reversal operation.

The build input X is the target with a changed source. Y is the requested build target. Links go from prerequisite to dependent. The learner had to decide which functions to call on each input and how to combine the results. It recovered an intersection of two traversals. We supplied the common graph representation, the task pair, the demonstration queries and the interpreter. There was no neural training.

## Results

Each search had eight examples, including short and long paths, two unrelated pairs and one identical pair. There were five disjoint sets of eight demonstrations. The same 240 tests were used each time. The test score counts complete recipe sets, with any omission or extra target counted as an error. A capped run gave no prediction.

| Search method | Median proposals | Median search time | Held-out result per run |
|---|---:|---:|---:|
| Ordinary expression cost | 250,000 cap | 577 ms | No program in 5 runs |
| Learned loop, original direction only | 126,729 | 405 ms | 240/240 |
| Every small loop available at unit cost | 33,876 | 136 ms | 240/240 |
| Ten loops after screening for distinct outputs | 9,197 | 40 ms | 240/240 |
| Learned loop with reversal | 1,078 | 13 ms | 240/240 |
| Preserve the start and grow, no source examples | 1,078 | 13 ms | 240/240 |
| Two loops reaching the most extra objects | 250,000 cap | 583 ms | No program in 5 runs |

The cap only bounds search. A proposal is an attempted expression over a batch, including duplicate outputs. One loop call can cost many graph operations. Times include the search and its internal execution, excluding collection, source training, screening and final scoring. Local times are illustrative. Learning the four source programs and extracting the loop separately took 13,219 proposals and about 53 ms. The two-direction learned method therefore used 14,297 proposals for the source plus one median build search. Screening for growth took about 0.43 ms on one graph. The five runs fit the same rule and do not represent five different new skills.

The first 120 held-out queries used 155 targets and 400 edges from top-level direct imports between standard library modules. The other 120 used a separate synthetic graph with 14 layers, 98 targets and 181 edges. Each suite contained 30 empty and 90 nonempty answers. Both used actual GNU Make dry runs on generated files. Every file initially had the same timestamp. Each target depended on its own source and its imports. The dry run treated one source as newer. No existing project recipes ran. The test omits most of Make's semantics, including order-only prerequisites, pattern rules and multiple simultaneous edits.

## What the controls revealed

The additional controls were designed after the first results. On a 13-node random acyclic graph, start each loop at every singleton. Keep loops that preserve the start every time and expand at least one set. This selected precisely the learned loop and its reverse on 100 of 100 random graphs. Selecting the two loops that reached the most new objects gave the same pair on only 4 of 100 graphs. The table uses probe seed 449. The growth rule is a strong prior. With the four-node restriction it practically specifies the two useful loops.

When we increased the maximum loop body size from four to seven nodes, 97 of 1,647 bodies passed the growth rule on the same probe, with 35 distinct output patterns. We measured the selection ambiguity only. The full build comparison uses four nodes. A good next experiment is to freeze the larger language, then compare selection by growth alone with selection by real command examples on more unseen tools.

We also found a wrong rule. For `find -type d`, the first program selected every object that had a child. The training directories were all nonempty. A new empty directory immediately exposed the error. One additional demonstration with an empty directory made the learner select the supplied directory mask instead. It then correctly listed all five directories on another test tree.

## Reproduce

Use Python 3.10 or newer. No third-party packages are necessary. In this directory, run the following commands to repeat the search on the saved observations, the controls and the stress tests. The scripts replace their respective result files.

```sh
python3 -B evaluate.py
python3 -B controls.py
python3 -B stress.py
```

[Collector](collect.py) · [Interpreter and search](learn.py) · [Comparison](evaluate.py) · [Controls](controls.py) · [Stress tests](stress.py)

The optional collector uses the installed Python 3.14 standard library with its test packages, `find` and GNU Make. It replaces the observations. Run it in a copy to keep the original data. Different library versions can change the graph, the available directories and the example IDs. The named example in the controls uses the saved graph.

```sh
python3 -B collect.py
```
