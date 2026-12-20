# Digit transfer pairs

From the lab, start with the short pair and one query per run.

```sh
./referee/twins/run --plan
./referee/twins/run --check
./referee/twins/run short 1
./referee/twins/run --scores
```

The first batch has 16 runs. Each compares one of two frozen learners on one of two teachers with one of four memory conditions. `--check` verifies the files and original parent memories without running submissions. Training requires the existing lab database, learner files, macOS runtime isolation, Node and SQLite. The driver wraps each learn and test separately with `~/.local/bin/agent-budget heavy`. Run the driver directly.

- `./referee/twins/run short 2` gives the learners up to two queries.
- `./referee/twins/run all 1` fills the one-query cells for all three pairs.
- `./referee/twins/run all` fills all 192 cells across budgets 1, 2, 4 and 8. Rerunning the same command resumes missing work. If a slot times out, check `~/.local/bin/agent-budget status` before retrying.

## What can the learner infer?

A removes consecutive duplicate digits. B reports each running sum modulo 10. AB applies A first. BA applies B first. Both accept a single digit string on stdin with an optional trailing newline. Each returns its result with a newline and preserves files. Invalid input or additional arguments give exit 2.

Both teachers expose the same public name `rivo`. Each pair supplies one identical input with no answer. The driver checks that the first probe used this input and that every first reply agrees. All later queries are up to the learner.

| Pair | AB folder | BA folder | Starter | First stdout |
| --- | --- | --- | --- | --- |
| short | tivra | lodem | 123 | 136 |
| wrap | nuvil | vesko | 987654321 | 974059245 |
| long | parlo | kesti | 319748265984137625 | 343042405426707350 |

For example, a later probe of `2230` would give `255` for AB and `247` for BA. All six worlds share the same 32 held-out requests. Every request distinguishes the orders. The four groups of eight cover repeated neighbors, internal zeros, both features together, and both in longer strings. The three pairs vary the initial evidence. They share an exam and are correlated.

## Read the results

Each row compares the same learner and history on both teachers. The two scores count exact matches on the common novel cases across graded runs in that batch. A case seen by any of them is removed from all their scores. The denominator can fall as a batch fills. Inspect a run with `./induce inspect RUN` using the number beside its score.

| History | Spindle IV | Skeinfin IV | Source |
| --- | --- | --- | --- |
| fresh | empty | empty | `--fresh` |
| AB | #211 | #212 | keslo, letters |
| BA | #214 | #215 | zunek, letters |
| file | #202 | #203 | orven, unrelated file operation |

- With one identical reply, compare the AB and BA history rows. Evidence of transfer would be a shift toward the order seen previously, relative to both controls. A learner can also choose a third explanation and score poorly on both.
- **First different reply** gives the earliest matching request for which the two teachers produced different replies. Until then, a shared deterministic program can get at most one of the two scores right per case. A different program for identical traces is flagged for investigation.
- Each larger budget restarts from the same pinned parent. Compare the two scores after the learner finds distinguishing evidence. Probe choices can depend on budget. Check traces before attributing a change to a particular new observation.

The [plan](plan.json) pins the two source revisions and six memory hashes. The driver checks isolation, parent ID, input and teacher hashes, learner, compiler, referee, seed and limits. It uses the first matching ready run and its first grade, excluding observation replay. It grades by numeric ID because all commands share a public name. Check `./induce history` for failed attempts.

## Preparation checks

[SHA256SUMS](SHA256SUMS) pins the plan, teacher source, binaries, starters and exams. To rebuild one teacher separately, use `~/.local/bin/agent-budget heavy /usr/bin/cc -std=c11 -Os -Wall -Wextra -Werror -DORDER=AB referee/twins/digits.c -o "$TMPDIR/rivo-ab"`. Change the order to BA and choose a different output for the other teacher. Rebuilding can change executable hashes.

Self-tests checked both teachers against independent implementations on 186 valid calls and 42 invalid calls. Reference calculations confirmed all 32 exam inputs distinguish the two teachers. No learner received an exam input during preparation. Disposable SQLite fixtures verified parent selection, common novel cases, isolation filtering, hash mismatch handling, grading by ID, resumption and detection of different replies. The local sandbox check failed inside the nested session. No live transfer runs or independent review were performed during preparation.
