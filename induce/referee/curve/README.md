# Cumulative transfer

Does a fixed learner need fewer teacher calls after it has learned other tasks? `curve` runs two training orders, then measures the same new tasks at several points in each order. It uses the existing `induce` learner protocol, sandbox and SQLite database.

## Test the three loop tasks

Use the same two pinned learner revisions as the cumulative experiment. Build `curve` as described below if needed. Start both learners in sequence or put a learner name after `--loops` to select one.

```sh
./curve check --loops
./curve run --loops
./curve scores --loops
./curve scores --loops spindle_iv --details
```

The [fixed plan](loops.json) gives the learner one executable per world. The teacher receives three decimal bytes on standard input. Its name is the only argument in each starter. The learner cannot switch modes by changing an argument. The six starting inputs match the original loop tasks.

| Task | Public name | Output for `4 4 2` |
|---|---|---|
| A | zemri | `4 4 4 4` |
| B | povek | `4 6 8 10` |
| C | nurva | `4 6 9 13` |

Run C with empty memory, after A, after B, after A then B, and after the control tasks vustra then norix. Each earlier task has a limit of 32 calls. The two histories that start with A use the same saved A run. Each history advances even if its training score is low. Use `--details` to check the actual grades and parent IDs. No C run supplies memory to another run.

Each column is a separate attempt at C. The 6-call column matches the earlier Splice budget. Each cell counts exact matches on common new inputs. All three exams have 96 distinct cases each, with 24 counts in each range of 0–5, 6–16, 17–64 and 65–255. No exam input repeats across the three exams or occurs in the old exam or starters. At 96 cases the pass threshold is 87. A dash means no score yet or no common cases.

Compare A+B with fresh and control at the same limits. Check B alone to see whether A added anything. A gain over fresh alone can also come from a change in search triggered by any saved memory. These tasks test closely related programs. The earlier Splice grades used a different exam and interface.

## Run the cumulative experiment

Work from the lab root. Build the extra Rust binary once with `~/.local/bin/agent-budget heavy cargo build --offline --locked -j 2 --bin curve`. Use the lab with the two pinned IV submissions, the original worlds and the existing debug build of `induce`. The plan records the learner hashes. It does not distribute the submissions.

```sh
./curve plan
./curve check
./curve run spindle_iv --through 2 --target tivra
./curve scores spindle_iv --through 2 --target tivra --details
```

The small run measures one target with fresh memory and again after two passes in each history. The driver uses `~/.local/bin/agent-budget heavy` separately for every learn and test command. Run the driver directly from a normal macOS Terminal. It checks isolation before starting. If the compute slots time out, check `~/.local/bin/agent-budget status` and repeat the same command. A matching ready run without a grade resumes at the test step.

To extend the experiment, run `./curve run spindle_iv` or `./curve run skeinfin_iv`. Each full plan can require up to 248 training runs and their grades. `./curve scores` reads both reports without running any submission. Use `--details` for the exact run IDs, caps, grades and costs. `./induce inspect RUN` opens any of those runs.

## Read the report

- **Passed** counts distinct training worlds that reached 90% exact on their novel cases at the time of training. It measures past success. A retention test would be needed to show the learner still has those skills. **Tried** includes misses. Every completed training run, including a miss, supplies memory to the next world.
- Each target column shows the fewest **actual calls** observed in a trial reaching 90% exact. The caps are 0, 1, 2, 4, 8, 16, 32 and 64. If two trials tie, the lower cap wins. A zero records success without teacher replies. The learner still saw the starters. An asterisk flags a failure at a higher cap after a pass.
- **Calls** sums those selected trials. **Saved** subtracts that sum from the fresh total. Positive values mean fewer calls. **Reply B** counts four bytes per exit status plus decoded stdout, stderr, file names and file contents, including unchanged files and rejected requests. It excludes starter inputs, requests, inherited memory and wire encoding. **Learn ms** includes teacher calls and excludes compilation. Details show the cost of the preceding history separately.
- A pending cell shows the number of caps graded. A miss means no tested cap passed. Totals are withheld until every selected target passes with a complete set of trials. The minimum is an empirical measurement over independent restarts at different caps. It does not give the total cost of the sweep or a guaranteed stopping rule.

## Controls

[plan.json](plan.json) fixes the subjects, tasks, orders, caps, threshold, seed and time limit. The two histories start independently with empty memory. `early` encounters both letter compositions first. `late` gets them at positions 13 and 14. Both see the same 16 worlds. Training allows 32 queries per world. If a history runs out before a checkpoint, the report states how many passes it actually reached.

The targets are the two short digit [twins](../twins/README.md) and `kelma`. The twins share inputs and are correlated. Each target and cap starts at the exact training parent for that checkpoint, or with fresh memory at zero. Target runs never become parents. No teacher binary can appear twice in the plan. The three old single-command worlds under [worlds](worlds) use the original executable links and the existing transfer input envelopes with an explicit command name.

For each target, the report drops a case everywhere if any included trial saw it. Check the common case count when comparing partial reports or different scopes. A run must match the revision, runner, compiler, live isolated mode, parent, seed, limits, folder, executable and original inputs. The first matching ready run and its first grade count. Failed jobs are flagged separately. A world pin is the SHA-256 of the concatenated lowercase SHA-256 hex digests of its executable bytes, starter file and exam file, in that order.

The two orders and one seed test a specific transfer hypothesis. Selection of the cheapest successful trial can favor a lucky guess. Inspect all caps and repeat on new target families before drawing broader conclusions.

## Verification

Self-tests used disposable grades to check gains, losses, misses, early stopping, zero calls, common case selection, failed training tasks, parent selection, grade reuse, byte counting and interrupted trials. The real ledger also verified both learner revisions and 19 world pins. A live launch stopped at the nested macOS sandbox check before training. No independent review or completed transfer measurement was available during preparation.
