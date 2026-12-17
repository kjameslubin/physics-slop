# Can a learned program survive an interruption?

**Yes for an insertion. For interleaving, the arrangement has to recur for this learner to benefit.** A single gap handled all 256 insertions but only one of 256 interleavings. In a follow-up the learner inferred how two pieces were arranged. It used the learned arrangement for 162 of 192 interleavings, including all 160 after the first four per stream. Keeping the pieces and changing their arrangement each time reduced that result to 2 of 192.

This was a forward search experiment on a small integer machine. The learner chose programs from input and output records. It received no operation labels or intermediate answers. All methods ultimately found the same correct programs. The result measures the cost of finding them. It does not show a gain in accuracy, label efficiency, neural training or execution of an already known program.

[Primary results](summary.csv) · [Learning events](layout-learning.csv) · [Paired comparisons](paired.csv) · [Examples](examples.csv) · [Replay checks](audit.json)

## 1. The ABCDEF test

The learner first solved 64 tasks, then mined those solutions. One familiar block from stream 17 was `B1 C0 A0 C0 B1 A1`. The first interruption of this block arrived at task 67.

```text
Earlier block       B1 C0    A0 C0 B1 A1
New solution        B1 C0 B1 A0 C0 B1 A1
```

It found the new program in 2,342 elementary register updates. Primitive search took 210,599. The two fragments on the sides did not need their own library entries. Both solvers got 1,024 of 1,024 fresh records right.

We tested two different abilities. In the first, the learner saw three different operations at the same internal position in otherwise identical programs. It inferred the position and tried fresh bindings. In the second, the learner had only seen the six-step block intact with an extra operation outside it. I supplied a rule allowing it to try a new operation at any of the five internal boundaries. The learner chose the block, position, argument order and inserted operation.

| Primary probe | Through the library | Primitive search | Slot search | Time factor |
|---|---:|---:|---:|---:|
| Fresh binding in an observed gap | 256 / 256 | 54.28 ms | 0.51 ms | 106.2× |
| New internal insertion | 256 / 256 | 51.00 ms | 0.86 ms | 59.5× |
| Alternating two triples | 1 / 256 | 48.87 ms | 49.34 ms | 0.99× |
| Unrelated random program | 0 / 512 | 101.65 ms | 103.08 ms | 0.99× |

These are sums for the indicated tasks only. The slot method includes its exhaustive fallback in the times. On the first interior insertion for each source it found all 64 solutions through the library. Contiguous six-call blocks alone found one of those 64. A solver allowed to concatenate any two frequent fragments and one elementary operation also found all 256 insertion cases. Its larger candidate set took 44.78 ms on them and substantial time to construct.

### Complete streams

Each of eight streams had 64 acquisition tasks followed by 192 mixed tasks. Timings include the 512 acquisition tasks, pattern mining, failed attempts, verification, selector updates and fallback. The percentage of tasks made with an intact block or a gap changed across four unannounced periods. All eight methods recovered the exact program in all **2,048** cases. Each program was evaluated on 1,024 fresh input records.

| Method | Full time | Elementary updates |
|---|---:|---:|
| Primitive traversal | 406.65 ms | 345.0 million |
| Reuse intact six-step blocks | 357.19 ms | 303.6 million |
| Combine recurring fragments | 828.77 ms | 316.7 million |
| Change one operation in a prior solution | 316.75 ms | 259.8 million |
| Mine demonstrated gaps and intact blocks | 303.69 ms | 258.1 million |
| **Also open new gaps inside blocks** | **257.97 ms** | **217.5 million** |
| Order proposals by recent frequency | 262.80 ms | 221.9 million |
| Order proposals with neural scores | 264.94 ms | 222.1 million |

Opening new slots gave **1.58×** over the whole stream, with a range of 1.48× to 1.64× across the eight streams. After acquisition the factor was 1.97×. The order of magnitude of the favorable subset should not be applied to the whole stream.

### Did the neural selector help?

It learned to skip the library on 232 of 384 tasks during periods with no planted reuse. Those periods took 76.25 ms, compared with 76.77 ms for the static order and 75.54 ms for plain search. It also bypassed useful candidates. It found 735 solutions through the library, versus 769 with fixed ordering. Its total elapsed time was 2.7% higher than the fixed slot method. The static library was cheap enough that avoiding unsuccessful probes rarely paid for extra decisions.

[Plan](plan.md) · [Generation](cases.py) · [C++ solver](search.cpp) · [Per-task data](scores.csv) · [Candidate counts](catalog.csv)

## 2. Learn how two pieces fit together

A single hole cannot in general express alternating calls from two blocks. The follow-up added a restricted language for the arrangement itself. I specified two ordered triples and a free operation. The learner had to identify which positions received each triple, where the free operation went and where each triple began in its six-operation source.

There are 70 ways to assign the seven positions when the two sources can be renamed. Each triple can start in four places. This gives **1,120 arrangements**. The learner tried these explanations on each verified program the existing slot library could not solve. An arrangement needed support from four distinct pairs of slices. The strongest eligible arrangement became a callable pattern. New task solutions could update the choice. The policy received no arrangement tags or source IDs.

Eight fresh streams each contained 24 such problems among other tasks. Each used a different unordered pair of source blocks within its stream. One pair of shorter ordered slices repeated across the 192 cases. The first stream used strict alternation. The others used more varied patterns. For example, on task 132 of stream 17 the learner combined two triples with the following rule.

```text
First piece        A1    B1    C1
Second piece          B0    B0    C1
Free operation                       A0
Discovered order   A1 B0 B1 B0 C1 C1 A0
```

For initial registers `(-75654, 100614, -782555)` and controls `(56911, -157846)`, it correctly predicted `(-56911, -309495, 233670)`. This was the fifth interleaving in the stream. It took 3,836 elementary updates against 80,530 for primitive search.

The system identified the correct arrangement and both source offsets in all eight streams by the fourth interleaving. Seven needed four interleavings. In one stream two interleavings sufficed because other tasks also supported the rule. All **160 of 160** later interleavings used the learned layout.

| Fresh comparison | Interleavings solved via library | Time on 192 interleavings | Time on all 2,048 tasks |
|---|---:|---:|---:|
| Forward primitive search | 0 | 111.37 ms | 1,067.59 ms |
| Remove one operation and reinsert any operation anywhere | 16 | 117.33 ms | 778.44 ms |
| Open a single slot | 0 | 112.39 ms | 687.31 ms |
| **Also learn the arrangement** | **162** | **21.56 ms** | **599.15 ms** |

The arrangement learner was **5.17× faster** than primitive search on all interleavings, including early discovery. Across the full stream it was **1.78× faster** than primitive search and **1.15× faster** than the one-slot method. It made all 2,048 predictions at the program level correctly, as did the other methods.

[Follow-up design](layout.md) · [Generator](layouts.py) · [Algorithm](layout.cpp) · [Results](layout-summary.csv) · [Task log](layout-scores.csv)

## 3. Hold the pieces fixed and change only their order

I replayed the fresh streams with the same tasks, input records, two triples and free operation. For each of the 192 interleaving cases, I changed the placement of the seven operations, preserving the order inside each triple. No placement repeated in a stream. All other tasks were unchanged.

| Condition | Learned arrangement hits | Primitive time | Arrangement search time |
|---|---:|---:|---:|
| Arrangement repeats | 162 / 192 | 111.37 ms | 21.56 ms |
| Different arrangement each time | 2 / 192 | 108.07 ms | 109.82 ms |

Both methods remained exact. The speed advantage on those cases disappeared. Across the full control stream, arrangement search and one-slot search were nearly tied at 685.75 ms and 682.29 ms. The remaining advantage over primitive search comes from the tasks that still have reusable structure.

The useful distinction here is between reusing the operations and reusing their order. The system can learn an order that transfers to fresh pairs. This test supplied a small family of possible orders and a fixed piece length. It did not learn that family itself. The next test should remove those hints and vary the lengths of the parts.

[Control design](scramble.md) · [Intervention](scramble.py) · [Control results](scramble-summary.csv)

## Methods, scope and reproduction

**Machine.** Each task is a seven-operation program. One observation contains three signed integer registers, two constant arguments and the final three registers. Initial values are drawn uniformly from −1,000,000 through 1,000,000. Every action moves `(a,b,d)` to `(b,d,h)`. A suffix 0 or 1 chooses the first or second argument as c.

| Operation | New value h |
|---|---|
| A | Divide a by 2, truncate toward zero, then add b and c |
| B | max(a, 0) − d + c |
| C | Limit a to [−500000, 500000], then add d if b is positive or subtract d otherwise, then subtract c |

These updates discard information. The solver uses no reverse search and no transition lookup tables. The operations are hand-written. This differs from the [earlier neural experiment](../stream-pilot/README.md). We isolated program acquisition on a lossy machine. We did not demonstrate that every form of reverse reasoning or caching is impossible.

**Search.** All solvers knew the length, six elementary calls and two arguments. Primitive search traverses a tree with 279,936 leaves, sharing prefixes. It checks the first record and verifies every match against the other 63 rows, stopping at the first disagreement or first complete match. There is no candidate cap. Libraries also share prefixes. All unsuccessful searches pay for primitive traversal. The held-out pass threshold is 95% exact three-register matches. Here every method recovered all seven operations of every task, so each passed with 100% test accuracy. Seven-step programs are small enough for exact search in a fraction of a millisecond on average.

**Learning.** The first 64 problems include eight six-step sources in four exterior contexts each, eight incomplete programs with three different internal fillers each, and eight random programs. The learner stores the verified solutions, groups spans up to a global control exchange and requires three distinct demonstrations. It freezes the underlying block definitions after the initial set. The primary stream's four later periods contain 0%, 25%, 75% and 100% planted whole or one-slot reuse in shuffled order. In the follow-up some other problems also share layouts. Period boundaries, rates and task types never enter the C++ solver. Only records and the initial acquisition length are provided.

**Routing.** The static queue checks whole blocks, observed gaps, new gaps and primitive traversal in sequence. The frequency baseline uses exponentially weighted family outcomes with update rate 0.18. The neural version adds a 16-unit hidden layer over endpoint statistics and recent frequencies. It updates after each verified result. Queue priority is the estimated hit probability divided by estimated search cost. Choosing primitive traversal first skips all library attempts. The scorer can infer candidate membership after any verified result. This is fuller feedback than a standard bandit receives. The layout follow-up uses the static order.

**Accounting.** Each elementary step updates one register triple for one example. Times include learning, proposal generation, unsuccessful checks and fallback. They exclude generating the benchmark, loading data, writing logs and test scoring. For each method and stream the reported times use the run with median total time out of three, with alternating execution order. All selected programs and work counts matched between repeats. The two experiments used different executables. Compare elapsed times within each experiment. Absolute times varied substantially between executables. The order control reuses the follow-up executable. Timing results are local observations. No timing ratio is a theoretical complexity bound.

**Checks.** [Audit code](audit.py) recomputes the updates with a separate implementation, checks training files and train/test separation, verifies solutions, recounts layout support and validates the order intervention. It checks 32,768 selected program entries, with duplicate programs across methods. It reuses the generator and is a local consistency check. The order control reuses input records. The plan and result hashes are local records. [Audit results](audit.json)

### Rerun

The experiment used Python 3.14.6, NumPy 2.4.1 and a C++17 compiler. Check saved hashes before rerunning. The scripts replace local outputs and timings. Use a copy for a full rerun.

```sh
shasum -a 256 -c plan.sha256 design.sha256 selected.sha256 layout-plan.sha256 layout-selected.sha256 scramble-plan.sha256 scramble-selected.sha256 results.sha256
python3 -B audit.py
```

For a full rerun in a copy of this directory, use the following commands.

```sh
sh build.sh
python3 -B cases.py
./search
python3 -B evaluate.py
python3 -B layouts.py
./layout
python3 -B layout_score.py
sh scramble.sh
python3 -B examples.py
python3 -B audit.py
```
