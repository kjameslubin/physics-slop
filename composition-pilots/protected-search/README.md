# When should a learned call enter program search?

The protected library solved **50 of 128** attempts, versus **47** for the same search budget with primitives. All three gains came from one calculation. They used two argument rotations and two input sources. On a separate test with real directories, the two methods tied. The evidence supports one useful composition and leaves broad transfer open.

## The nine earlier losses

I replayed the nine tasks that primitives solved and screened calls lost with the fixed human question. Seven wrong programs matched every demonstration. Two searches ran out of proposals. Moving the calls behind primitives recovered five solves. Increasing the limit from 1,600 to 5,000 recovered zero. With width 24 and 5,000 proposals, three returned. These are diagnostics on the nine losses, not estimates across the whole benchmark.

In five cases the correct operation was to take distinct fields and reverse their encounter order. The learned shortcut sorted the fields first. The examples happened to make both answers identical. Placing the shortcut first in the queue let it claim the answer before the correct program. Removing only the old four-step call still left all nine losses. The intervention needed to address how candidates compete and when search stops. [Individual counterfactuals](old-losses.json)

## New mechanism

1. Keep the original primitive beam intact. It has width eight and a limit of 1,600 proposals. Stop if the program fits all demonstrations.
2. When that fails, use a learned action policy to search again with primitives. It considers 12 expressions per state. Its inputs describe the current records, target, counts, field overlap, case and argument matches. The old state score remains in use.
3. Only when both searches fail, run a broader search with 20 expressions per state and lower weight on the action score. Give the primitive control the same opportunity. The primary library arm combines the learned probability of a call with its training frequency in equal proportions. This was fixed after the frequency control did better on development data. No test checks enter a search decision.

Library calls cannot remove any answer already found by the first two passes. **This protection also preserves wrong answers.** The two arms can still differ during the last pass. The experiment compares a library with an equally funded primitive alternative at that point.

The 8,904-parameter network has two output heads. One ranks primitive expressions. The other estimates whether to use a call and which one. It learned from 11,774 decisions using 102 verified past programs and short randomly generated tasks. This is imitation of successful paths. It did not train on outcomes of its own new rollouts. A gate omits calls with probability below 0.02 before limiting the list.

The miner took fragments of two or three complete expressions, normalized argument positions, and checked their behavior on 34 input streams. It combined observed duplicates and removed programs matching a shorter alternative. The old four-expression call was outside this length limit. The shorter `unique left unique` matched `left unique` and was removed. The new library has 12 templates and 24 bound actions. Agreement on these tests does not prove universal equivalence.

Collecting traces and mining took 0.61 seconds. Generating training labels took 3.00 seconds. Fitting the network took 0.29 seconds. These are local CPU times and exclude prior experiments. [Training records and calls](training.json) · [Trainer](teacher.py) · [Beam search](beam.py)

## Frozen transfer test

There are 24 new program patterns in 12 groups, with argument rotations giving 64 definitions. Each definition has two sets of demonstrations. One uses generated rows and the other uses windows from six real Python standard-library sources. Both include the earlier review's fixed diagnostic question. There was no new question optimization. The 128 attempts share structure and verification cases. They are not 128 independent task families.

Each program must fit the seven demonstrations and pass 52 additional examples. The evaluator checked 4,160 distinct task and input pairs against local Unix tools. The same examples shared across conditions were counted once per definition. Training, the chosen vocabulary, the test generator and search choices were frozen before generating test examples.

| Method | Generated / 64 | Source / 64 | Total / 128 | Wrong fit | No fit | Primitive applications | Search seconds |
|---|---:|---:|---:|---:|---:|---:|---:|
| Original primitives | 14 | 24 | 38 | 22 | 68 | 2,333,779 | 3.34 |
| Plus learned primitive search | 19 | 28 | 47 | 22 | 59 | 2,782,241 | 4.40 |
| Plus broader primitive search | 19 | 28 | 47 | 24 | 57 | 3,443,538 | 5.70 |
| Plus broader mixed call search, primary | 21 | 29 | **50** | 26 | 52 | 3,362,541 | 5.53 |
| Broader search with learned call scores alone | 21 | 30 | 51 | 25 | 52 | 3,396,610 | 5.58 |
| Broader search with call frequencies alone | 19 | 28 | 47 | 25 | 56 | 3,376,919 | 5.56 |

The budget is 48,000 applications of a primitive to one example per attempt. A call pays for all internal operations. Timing includes inference and search. It excludes verification, data generation and the Unix checks, which took 31.63 seconds. Timings are single-run observations. The 0.17-second gap is too small to establish a reliable speed advantage. At 36,000 primitive applications, both primary arms solved 47. In a separate post-test control, allowing the original state scorer to continue its primitive search to the full work limit still solved 38.

### What the call did

All three additional solves in the primary comparison used the pattern `-a -b first uniq`. It means to exclude lines containing either argument, extract the first field of each remaining line, and remove duplicates. On definition 45, both inputs yielded

```text
arg1 has reject  →  [arg2 has reject left]  →  unique
```

The bracketed call combines filtering with field extraction. The matched primitive search exhausted its budget or search depth without a fit. The library found the answer on definition 45 in both domains, and on definition 46 for generated data. No previous solve was lost. A protection rule guarantees preservation of the common prefix. The empirical result is the extra solves over the broader primitive alternative.

### Allowing calls earlier

As a secondary comparison, the second search could emit calls immediately after the original primitive pass. The third search was omitted.

| Second search | Generated | Source | Total | Steps | Seconds |
|---|---:|---:|---:|---:|---:|
| Learned primitives | 19 | 28 | 47 | 2,782,241 | 4.40 |
| Call frequencies | 18 | 28 | 46 | 2,673,174 | 4.09 |
| Mixed scores | 20 | 29 | 49 | 2,673,419 | 4.08 |
| Learned call scores | 22 | 30 | **52** | 2,747,563 | 4.27 |

The last method gained five solves and lost none against the learned primitive second pass. Four of the five new programs used a call. Changing the search ordering alone affected the fifth. This comparison was specified before testing, but it was secondary. The result requires fresh validation before promoting this policy. [All counts and paired changes](scores.json) · [Search traces](runs.json)

## Rival programs from the beam

The separate rival test uses only the first six demonstrations. For a first fit we compare the earlier single-edit generator with a new primitive action beam. The latter continues past complete answers and retains up to four paths reaching the same intermediate state at a layer. Both methods keep at most 12 programs including the first fit. They see the seventh answer only after collection.

The initial search found 31 verified programs and 40 wrong fits. The remaining 57 attempts had no initial answer. Among the 40 wrong fits, coverage asks if any retained alternative passed all checks. This is retrospective. Selection asks if the first survivor of the seventh answer actually passed.

| Rival source | Valid alternative present / 40 | Correct first survivor / 40 | Candidate programs | Primitive applications |
|---|---:|---:|---:|---:|
| Single edits | 14 | 2 | 477 | 367,171 |
| Beam | 6 | 3 | 243 | 500,807 |

The beam found two cases that edits missed. The union covered 16. Beam rivals alone were more expensive and had lower coverage. The old development cohort had suggested the opposite, 29 versus 27 out of 74 under the extra checks. Differences in the number of distinct generated programs are part of the result. The methods share a maximum work allowance, not identical spending. [Earlier diagnostic run](diagnostic.json)

## Real stateful OS test

I ran a separate transfer check on local macOS in temporary directories. No Docker daemon or private filesystem data was needed. A command chooses zero to two directory moves, reads a file or lists the current directory, then applies a stream program. Its directory state persists between invocations. The worker uses real directory changes, file reads, listings and symlinks. A separate local shell and Unix utilities provide the reference. Only generated paths within the fixtures are available.

The learner sees arguments, stdout, status and the physical directory after each invocation. The previous directory is hidden. It enumerates **39 supplied navigation and read programs** against these observations, then uses the unchanged search engine on the successful reads. This is a hand-built OS adapter. The neural policy controls stream computation. It has not learned directory navigation from raw system calls.

Each of 24 command definitions gets one demonstration session of 12 invocations and four new sessions of 12 invocations. A pass requires all 48 held-out results to agree on stdout, status, current directory and previous directory. There were 1,152 held-out invocations, including 280 expected failures. All directory states and statuses matched. The observations identified a unique adapter program in 21 tasks. The shortest consistent choice also worked in the three ambiguous cases.

| Method | Original OS test / 24 | Also passes extra filenames / 24 |
|---|---:|---:|
| Original primitive search | 19 | 18 |
| Original with larger proposal limit, post hoc | 19 | 18 |
| Learned primitive search | 22 | 20 |
| Protected broader primitive control | 22 | 20 |
| Protected broader library | 22 | 20 |
| Earlier learned calls, secondary | 22 | 21 |

**The primary library never ran on these OS tasks.** The primitive passes found a demonstration fit for all 24. Two were wrong, including one that filtered entire rows before extracting a field instead of filtering the extracted fields. In the earlier-call condition, three passing programs used learned calls.

### The test that exposed a missing instruction

In task 18 the command lists the current directory, excludes two patterns and returns distinct last fields. The original filenames had different final words. Two programs could agree by accident.

```text
Primitive result    reject(arg0) → reject(arg1) → right
Earlier calls       reject(arg0) → reject(arg1) → [right unique]
```

I added files named `one copy`, `two copy` and `three copy` to each directory and checked every saved program. Only the second program consistently returned a single `copy` for the matching group. This check also exposed the same error in task 13 across all methods. The check was devised after seeing the programs. It helps explain the mechanism but cannot establish an independent advantage.

The common adapter search took 0.24 seconds and made 3,750 attempted moves, 1,534 file reads and 772 directory listings across training trials. The protected stream search took another 0.31 seconds. This excludes fixture generation, reference commands and verification. The adapter and stream work are different units. [OS plan](os_plan.md) · [Worker](os_check.py) · [All OS decisions](os_results.json) · [Replay and extra checks](os_replay.json)

## Verification and reproduction

The internal replay regenerated the policy weights exactly and reproduced all 636 recorded search stages. It checked paths, choices and work, excluding elapsed time. The OS replay rebuilt all five trees and checked all original sessions before the added-name test. [Frozen stream protocol](protocol.md) · [Input hashes](freeze.json) · [Replay](replay.json) · [OS hashes](os_freeze.json)

Use the original adjacent experiment directories with Python 3.14 and NumPy. From this directory the following reruns the audits and refreshes their own outputs.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -B audit_run.py
python3 -B extra_control.py
python3 -B os_audit.py
```

For a new run, copy the Python sources, protocol and OS plan into an empty sibling directory. Run the following commands there. File hashes and timings will differ.

```sh
python3 -B trace_losses.py
python3 -B teacher.py
python3 -B diagnose.py
python3 -B freeze.py
python3 -B compare.py
python3 -B audit_run.py
python3 -B extra_control.py
python3 -B os_check.py
python3 -B os_audit.py
```
