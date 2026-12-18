# World and command interface checks

Self-review, 18 December 2026. The checks used disposable state. No independent review was performed.

## What to try

The [examples and submission format](../README.md) use the original Rust API. Start with the [loop executable](../worlds/loops/bin/loops) and [six public inputs](../worlds/loops/starters.json). Try the same input with modes a, b and c.

```sh
printf '3 4 2' | worlds/loops/bin/loops a
printf '3 4 2' | worlds/loops/bin/loops b
printf '3 4 2' | worlds/loops/bin/loops c
```

The three outputs were `4 4 4`, `4 6 8` and `4 6 9`. There is no loop search code in the runner. The sample executable takes text. The earlier isolated research prototype took raw bytes.

## CLI observations

| Learner | Command | Calls | Practice replay | New steps |
|---|---|---:|---:|---:|
| curious | loops c | 38 | 38/38 | 0/12 |
| curious | tr a-z A-Z | 32 | 32/32 | 5/5 |

These are local functional checks with fresh memory. The same reviewer prepared the sample loop data and the executable. The numbers say nothing about independent transfer. Branchloom was left for the user to run.

- On `3 4 2`, the saved student predicted `4 6 9`. On `8 4 2`, comparison showed an exit code of 3 from the student. The teacher printed `4 6 9 13 18 24 31 39`.
- Changing the teacher to the system `tr` command required no edit to the learner or runner. The program and teacher both returned `MIX 42` for `Mix 42`.
- A copy of the existing database opened with the new schema. Long command names shifted the scores in the original listing. History now places the command last and shows the memory parent.
- Older runs have no saved starter table. Rebuilding a starter could call SQLite during prediction. The prediction command now uses a saved probe for those runs.

## Automated checks

Run the [build and tests](../README.md#build-and-check). The integration suites use private fixtures. They cover legacy CLI behavior, exact file snapshots, multiple steps, command arguments, distinct memory branches, changes to frozen inputs, teacher-free prediction, source restrictions and budgets above and below 64. The isolation test requires either a working sandbox with a rejected outside read or an explicit stop before a run is created.

This session's macOS host refused nested sandbox activation. The stop was observed. A successful sandboxed run remains unverified. The local mode requires reviewed code. Compilation remains trusted in both modes.

## Default isolation

The CLI now requires the macOS sandbox for execution by default. The isolated tests use the CLI without an isolation flag. This host denied nested activation, so the check stopped before recording a training run. Local fixture tests explicitly select the original local mode in disposable directories. A separate test checks that replay of an isolated run refuses this option. No successful sandboxed execution was observed on this host.

## Loader startup and the sandbox check

The original preflight could report an empty reason. The local crash report identified the child as `cat` and the parent as `induce`. The process aborted in `dyld` during shared cache discovery, before the public file read. The runtime profile now imports the macOS loader bootstrap rules from `dyld-support.sb`. The default deny rule and the check for a denied outside read remain in place.

The new `./induce check` command performs the same probe without opening the database. Regression checks exercise a silent abort, an activation refusal, and an unsuccessful process that still returned data. The integration check rejects bootstrap crashes. The managed test host still rejects nested sandbox activation.

The user subsequently confirmed a successful isolated run in Terminal on the rebuilt binary. Run 11 completed 64 requests against `loops c` and saved the submission. This confirms that the runtime check and training completed. The reported output did not include a test score.

## One learner with several executables

Self-check with disposable fixtures. The [Unix example](../worlds/unix) uses two links to system executables, two ordinary files and public input examples. The new [tests](../tests/multi.rs) ran the CLI with no command after the world name.

- The original interface fixed the command at training time. With the new interface one learner selected a file name from the reply to its first request and passed that name to a second executable. The second request preserved a file with two non-text bytes. A one-call budget stopped the second request.
- The exact replay baseline matched four practice requests. It matched none of the three new cat cases or two new ls cases. After the test world was removed, prediction still reproduced the two known commands. Changing a command or using a path outside the registered names could not silently change the teacher.
- The first trace called a file-only request “0 bytes”. The updated trace labels the count as stdin. The saved probe view identifies the executable and shows a command to repeat eligible requests.
- The functional checks used reviewed local fixtures. The default mode stopped on this host when macOS denied nested sandbox activation. No independent review or successful isolated multi-command run was observed here.
