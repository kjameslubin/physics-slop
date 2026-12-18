# Withhold grep -c and see what transfers

The learner recovered both single-file counting behaviors from six examples with prior knowledge. It matched all 368 fresh cases per behavior, including the exit status, in all 100 search orders. **The old literal matcher helped fixed-string search and slowed regular-expression search.** Adding the old line counter to the search prior gave no further gain. A separate search over whole functions did find a way to use both.

[Protocol](protocol.md) · [Fitted programs](frozen.json) · [Test scores](scores.json) · [Run a fitted program](learned_count.py)

## The first experiment

We froze the earlier [observed-ops model](../observed-ops/results/library.json). The task ID for counting matching lines was absent. We queried the original neural policies at the 59 states visited in their training data. All three seeds agreed with each other, the old labels and the transitions in the corresponding mined loops. No new neural model was trained. The new learner used symbolic search over programs.

Each trial received six input files or missing paths, the associated pattern, stdout and status. It received no hidden target actions, command name or command option. We fit two independent tasks. The contents and patterns were identical across tasks. The labels came from either `grep -F -c` for literal matching or `grep -c` for basic regular expressions. The command ran with the C locale. The evaluator used `-e` so patterns could start with a dash.

| Prior | Literal exact | Mean search steps | Regex exact | Mean search steps |
|---|---:|---:|---:|---:|
| Scratch | 85.69% | 2,643 | 98.93% | 6,606 |
| Prior grep | 100% | 1,045 | 100% | 7,547 |
| Prior wc | 85.69% | 2,737 | 98.93% | 6,705 |
| Both | 100% | 1,103 | 100% | 7,640 |

A step is one VM instruction during fitting, including replay of rejected programs. Each mean covers 100 paired orders of the demonstrations and tied operations. Each exact rate averages those fits on the same 368 held-out file and pattern pairs. The 100 orders measure search sensitivity. They do not represent 100 independent test sets.

With both priors, fixed-string search used 58.2% fewer steps than scratch and won 88 of 100 pairs. Regex search used 15.7% more steps and won only 39 pairs. Median fitting times were 0.33 versus 0.72 ms for literal search and 2.42 versus 1.68 ms for regex. Reading and checking the old models took about 2.9 ms once. These are small local measurements. They exclude learning the old commands and acquiring the labels.

[Raw searches](search.csv) include matched random orders, candidate checks, interpreter steps, interactions and elapsed time. A second scratch ordering preferred predicates before reductions. The ratio of scratch steps to both-prior steps was 2.43 for literals and 0.86 for regex under that ordering. Neither the unrelated cat prior nor the line counter improved accuracy. The first-match prior tied the grep prior.

## What the program learned

All both-prior fits selected the same reachable decisions within each mode. In pseudocode the combined effect is

```text
open file, return status 2 and no output on failure
for each record:
    if pattern matches the record:
        increment total by one
    otherwise:
        skip the record
print total followed by a newline
return status 1 for zero, otherwise 0
```

We supplied a one-pass file loop, stream registers, the typed action choices and the interpreter. The learner chose which predicate to use, both branch actions, how to produce output, which test to apply to the accumulator and which status to return. The old VM counted newline bytes and could not inspect a number for zero. We added generic increment, zero test, byte and occurrence counts, regex and alternate text predicates to **every** arm. Regex evaluation is a primitive. The learned program did not implement a regex engine.

[Search code](engine.py) tries actions at the first unassigned observation. If the output prefix or final status contradicts an example, it backtracks. Source actions for the same observation move to the front of the queue. The learner can reject them. The two parents have equal priority. Only the old action choices affect search order. Search replays the six files in memory, one record at a time. The final tests read files from disk.

### Which part of grep mattered?

A [follow-up removal test](ablation.json) used the original six demonstrations. Removing prior choices at the line event took fixed-string accuracy back to 85.69%. For regex, removing the same preference preserved 100% accuracy and reduced mean search work from 7,640 to 6,470 steps. Removing the prior action for a failed match dropped regex accuracy to 98.93%. The reusable behavior was to skip a failed match even when the definition of matching changed. This explanation was examined after scoring. It is not a fresh evaluation of a method that decides automatically what to reuse.

## How the learner asked for another example

Before opening the test set, we enumerated the surviving programs and asked them to predict outputs on a bounded set of tiny inputs. The [probe generator](probe.py) minimized the largest group of agreeing predictions. It used only patterns from the training examples. The learner saw one more real output per task.

| Mode | Pattern | File without final newline | Candidate votes | Native result |
|---|---|---|---|---|
| Fixed | `x` | `.xx.` | 3 predicted zero, 2 predicted one, 2 predicted two | 1, status 0 |
| Regex | `^a` | `^a` | 1 predicted zero, 1 predicted one | 0, status 1 |

The literal probe left two programs. One skips a nonmatching line and the other adds the number of literal matches on that line, necessarily zero. The regex probe left one program. The probes were excluded from the final set. Every arm reached 100% on both tasks after refitting. The literal scratch search then averaged 6,829 steps versus 963 with both priors. Regex scratch needed 6,949 versus 7,702 with both.

**Probe discovery cost far more than a fit.** The shared literal probe selection used 3,599,000 VM steps, including a second pass checking for residual disagreements. Regex selection used 813,600. Enumerating surviving programs cost another 21,820 and 20,581 steps respectively. The larger search ratios after the extra label only describe refitting. They are not total training speedups.

[Probe outcomes](probes.json) · [Seven-example fits](extra-frozen.json) · [Seven-example raw searches](extra-search.csv)

## Can the old programs themselves be composed?

We also ran a separate, post-hoc [pipeline search](compose.py). It tried the old cat, first-match, grep and wc policies as callable programs. It considered up to two commands, status selection and early termination on an error. The frozen grep emits the raw bytes of each selected line. It omits the trailing newline if the input lacks one. The old wc counts newline bytes. None of 132 programs using raw byte pipes fit the six literal examples.

We then supplied optional byte adapters, including one that adds a missing final newline to nonempty output. This repair was motivated by the known mismatch. Of 516 candidates, two fit the six examples. Both used the same data path.

```text
frozen grep → normalize final newline → frozen wc
```

Both stopped on a file error. One returned the first status and one returned the maximum status. Both matched 368/368 literal tests. No candidate fit the regex examples. The original frozen matcher only supports literals. This search used the same test fixtures as the earlier comparison. We supplied the adapter in this control. The search selected it.

[Pipeline results](pipes.json) · [Reference and held-out evaluation](evaluate.py)

## Test scope and replay

Each target has 192 cases on 24 additional CPython modules, 144 generated text cases, 24 edge cases and eight missing paths. Test pairs are distinct and excluded from training. The modules are disjoint from the old experiment. Checks include empty files, missing final newlines, repeated hits on one line, empty patterns, leading dashes, UTF-8 text and absent matches. Exactness covers stdout bytes and status, excluding diagnostics. We used a subset shared by POSIX basic regexes and Python byte regexes. The pilot excludes binary files, invalid patterns, multiple files and other options. The two modes share the same test inputs. [Case manifest and hashes](cases.json)

Run from this directory using Python 3.14, NumPy and the adjacent `observed-ops` files. The fitted command reads the six-example program and never invokes grep. The first command below counts lines containing a literal string. The second requests a simple anchored pattern.

```sh
python3 -B learned_count.py -F -e 'def ' engine.py
python3 -B learned_count.py -e '^class ' engine.py
python3 -B verify.py
```

To regenerate the experiments in order, run the following. These replace the saved reports in this folder.

```sh
python3 -B train.py
python3 -B probe.py
python3 -B evaluate.py
python3 -B ablate.py
python3 -B compose.py
python3 -B verify.py
```

The measured runs were on macOS. The local Docker socket was inaccessible. [The Docker runner](docker-run.sh) stages a short allowlist of code and the old weights, builds on the local engine and runs with no host mounts, no network at runtime and an unprivileged account. The build can download the public base image and NumPy. Use `./docker-run.sh` to save a separate Linux report. The staged entry point reproduced the policies, counts and scores in a clean directory on macOS. Docker image construction and Linux execution are unverified.
