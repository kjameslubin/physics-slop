# Six worlds for the frozen IV learners

Keep this directory and the worlds with the referee. A learner author who sees them can use them for development. Use different, unseen worlds to evaluate that author's next revision.

## Run from the lab

```sh
./referee/six/run --plan
./referee/six/run dulvo
./referee/six/run all
./referee/six/run --scores
```

The driver calls `~/.local/bin/agent-budget heavy` for each learn and test job in sequence. Use the normal macOS Terminal with Node, SQLite, the current debug launcher and the exact three local learner files listed in [LEARNERS.sha256](LEARNERS.sha256). The list pins the files by hash. It does not distribute the submissions.

Each cell starts fresh with seed 1, 32 calls and 300 seconds. Append `0` or `8` to any command for a separate budget. At zero calls, a learner still sees the starter inputs. Compare budgets on the same novel cases when exposure differs. An improvement over zero shows that observations helped. It cannot distinguish learning a rule from selecting one built into the learner.

The driver uses the first matching ready run and its first grade. It checks the world, learner, runner, compiler, budget, seed, fresh memory and isolation. Rerun the same command to finish missing cells. If a compute slot times out, check `~/.local/bin/agent-budget status` first. Failed attempts stay in `./induce history`. Report those separately. The score display counts only novel steps and includes identity on the same steps.

## Referee key

Each world has 12 starter inputs and 32 one-step exam inputs. Each group of eight has a separate score. All file worlds share the same inputs apart from the command name. The four stream worlds share a second set of inputs. There are two matched families here. The six scores are correlated.

| World | Teacher |
| --- | --- |
| dulvo | System `paste` with default separators |
| orven | System `cat` |
| pelti | A collapses adjacent runs of equal letters |
| fasri | B emits each running sum modulo 26 with a = 0 |
| keslo | A then B |
| zunek | B then A |

The file cases use new filenames, with argument order balanced against filename order. They cover one input with a distractor file, two single rows, equal row counts and unequal row counts. The commands agree on the first group. Compare the other three groups separately. A high score on the first group alone can come from copying one file.

The stream cases use short records of 5–12 letters and long records of 16–128 letters. Within each length range the second group contains both repeated neighbors and a noninitial `a`. These distinguish the orders more often. For example, on `bba`, A gives `ba`, B gives `bcc`, A then B gives `bb`, and B then A gives `bc`.

Success on A and B plus failure on the combinations isolates a gap worth investigating. Fresh runs cannot show reuse of prior experience. To test reuse, freeze the same learner, train on A and then B with `--from`, and compare both combinations with fresh memory and unrelated prior experience at the same small query budget. Check the reverse curriculum too.

## Verification

The three learner hashes were recorded before world creation. [SHA256SUMS](SHA256SUMS) pins the inputs and executable bytes, including the two system binaries. Run `shasum -a 256 -c referee/six/SHA256SUMS` from the lab. The four stream executables were built on macOS from [stream.c](stream.c) using the matching value of `TASK` in `A`, `B`, `AB`, `BA`. For example, reproduce one build in a temporary directory with `~/.local/bin/agent-budget heavy /usr/bin/cc -std=c11 -Os -Wall -Wextra -Werror -DTASK=AB referee/six/stream.c -o "$TMPDIR/keslo"`. A different build or system executable can change the digest.

Self-checks covered all 72 starters, 72 independent additional inputs and 12 invalid stream inputs. The 192 exam rows passed structure, grouping and starter overlap checks. The exams were not executed during preparation. A disposable database checked score grouping, exclusion of seen steps, budget selection, isolation filtering and the resume plan. The live launch stopped at the nested macOS sandbox check before any learner ran. No independent review was performed.
