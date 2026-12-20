# induce

Teach a Rust learner to reproduce one or more commands. The learner can send arbitrary input bytes and files through `ask`. The referee runs the command, records the results in SQLite and compiles the learner's submitted Rust function. The student has no `ask` callback.

Start with [Build and check](#build-and-check). For a worked example, see [what Quillmoth tried and what its program retained](referee/QUILLMOTH.md).

The [December 18 checkpoint](referee/CHECKPOINT-2026-12-18.md) records the expanded Unix trials and the frozen digit task. To give a new author just the interface, copy [the shared brief](brief/START.md) into a separate empty directory.

## One student for several commands

Leave the command off `learn`. The [Unix example](worlds/unix) exposes two executables in `bin/` and two ordinary files in `files/`. The [recall baseline](learners/recall.rs) records up to 64 exact requests and their replies. It has no built-in command rules. It declines unfamiliar requests with exit code 3.

```sh
~/.local/bin/agent-budget heavy ./induce learn --fresh --trace recall worlds/unix
./induce predict recall ls
./induce compare recall cat a.txt
./induce compare recall 'cat b.txt'
./induce compare recall cat --stdin 'new input'
~/.local/bin/agent-budget heavy ./induce test recall
```

The same saved program answers both commands. The example replays 4/4 observations and scores 0/5 on new inputs. The grader shows the combined result and the result for each command. These scores check the interface and expose memorization.

### Submit a world with several commands

Each executable file or link to an executable in `bin/` supplies one public name. Include at least one [starter](worlds/unix/starters.json) for each name. Use an array of strings for each command. The first string must exactly match a registered name. The runner passes the remaining strings as arguments. It never searches PATH for a learner request. Only files in `files/` enter the editable snapshot.

If a link has a different name from its target, the runner replaces the target's full path and standalone name in teacher stderr with the public name. This applies to live practice, grading and `compare`. It leaves stdout, files, exit codes, student output and saved observations unchanged. Other output can still identify the program.

```json
[
  {"argv":["ls"]},
  {"argv":["cat","a.txt"]},
  {"argv":["cat"], "stdin":"hello"}
]
```

The exam accepts the same format. For a sequence, use a row such as `{"steps":[{"argv":["ls"]},{"argv":["cat","b.txt"]}]}`. The CLI also accepts JSON argument lists, for example `./induce compare recall '["cat","file with spaces"]'`.

### Submit a learner for that world

Keep the same `learn` and `run` signatures shown below. In this mode both receive `Input { argv: Vec<String>, stdin: Vec<u8>, files: Files }`. Get the available names from the starters. You can choose any combination of name, arguments, stdin and files, independently of the starters. For example, inside `learn` you can use data from one response to build the next request.

```rust
let mut request = examples[0].clone();
let observed = ask(request.clone());
request.files = observed.files;
request.argv = examples[1].argv.clone();
let next = ask(request);
```

All commands share one query budget and one memory. Only the final submitted `run` can make exam predictions. Its input includes the requested command and data, with no teacher callback. Keep the runtime sandbox on. The teacher receives learner-selected arguments, including any file names.

## Try the loop world

Run from the directory containing this file. The launcher keeps learners and state here even when you supply a world from another directory.

```sh
~/.local/bin/agent-budget heavy ./induce learn --fresh branchloom worlds/loops loops c
~/.local/bin/agent-budget heavy ./induce test branchloom
./induce compare branchloom '8 4 2'
./induce predict branchloom '3 4 2'
./induce inspect branchloom --details
./induce history
```

`branchloom` selects the learner. `worlds/loops` supplies starter and exam inputs. The command `loops c` runs the [standalone teacher](worlds/loops/bin/loops). To see the teacher alone, use `printf '3 4 2' | worlds/loops/bin/loops c`. It prints `4 6 9`. Modes `a` and `b` print `4 4 4` and `4 6 8` for the same input. This fixture accepts decimal text. The separate loop discovery experiment used three raw bytes and a different search algorithm.

**Review the command, learner and world first.** The macOS runtime sandbox is on by default. If the sandbox check fails, the command stops before executing submitted code. Keep secrets out of arguments, input files and output. The referee records them locally.

## What to inspect

Use a run number to pin a result. A learner name selects its latest run.

- `learn` shows the first three requests. Add `--trace` to show them all. A nonzero exit is an observation. The program has no score until you run `test`.
- `test 12` runs the saved student against the command recorded for run 12. A change in the teacher, initial files, corpus, student, compiler or referee blocks scoring. Keep the original world for this step.
- `predict 12 '3 4 2'` uses only the saved student and a saved starting snapshot. It works without the original world.
- `compare 12 '3 4 2'` runs the student and the teacher on the same input. Neither command changes training memory or test scores. Use `--starter 2` or `--probe 5` to choose the starting files. The default is starter 1. Pre-upgrade runs saved only probes, so prediction on those runs defaults to probe 1.
- `inspect 12` shows the scores and a practice example. `inspect 12 5` compares the final program with the saved answer to request 5. Add `--details` for file changes, budget, parent and byte counts.
- `history` lists the last 20 runs. `./induce export 12 > student.rs` writes the student and a standalone driver. To use the same optimization settings as the runner, compile it with `~/.local/bin/agent-budget heavy rustc --edition=2021 -C opt-level=2 -C debuginfo=0 -C codegen-units=1 student.rs`.

`test` and `inspect` show exact matches for each port on the same new steps as the headline score. The identity baseline copies stdin to stdout, exits with code 0, leaves stderr empty and preserves every file. Each step starts with the teacher's input files. Older grades have no saved identity count. Source sizes count the saved learner and submitted student in UTF-8 bytes, excluding the runner's wrapper.

Learner runtime measures wall time during the learning session, including requests and replies. Compilation time covers both builds during training. Grading does not change these times. Older runs retain only the total elapsed time.

Color is automatic in terminals. Use `./induce --color=always inspect 12` to force it or `--color=never` to turn it off. In automatic mode `NO_COLOR` and redirection disable color. Binary previews show byte counts. The database retains the original bytes.

## Change an education

```sh
~/.local/bin/agent-budget heavy ./induce learn --fresh branchloom worlds/loops loops a
~/.local/bin/agent-budget heavy ./induce learn branchloom worlds/loops loops b
~/.local/bin/agent-budget heavy ./induce learn branchloom worlds/loops loops c
```

Memory follows the latest successful live submission with the same learner name and source digest, even across worlds. To skip B, use A's run number with `--from`. For example, if A was run 11, use the following command.

```sh
~/.local/bin/agent-budget heavy ./induce learn --from 11 --seed 17 --budget 1000 branchloom worlds/loops loops c
```

`--seed` defaults to 1. `--budget` caps attempts, including rejected requests, with a default of 64. A learner can stop early. Exceeding the cap fails the run. Setting a higher cap has no effect on a learner that stops after a fixed number of calls.

Use `--budget 0` to measure performance from the starters alone. The learner receives the starter inputs and an empty memory by default. Any call to `ask` or `observe_pair` fails before it reaches the teacher. Use `--from N` explicitly to test a saved memory without new queries. Later runs skip zero-budget runs when they select memory automatically. You cannot combine `--budget` with `--observations`.

`--seconds` sets the learner's time limit in positive whole seconds. The default is 90. It includes teacher calls and final program synthesis. Compilation is separate. Each teacher or student invocation still has 4 seconds. Use `learn --fresh --budget 256 --seconds 300` before the learner and world names for a longer run. Use `inspect RUN --details` to check both limits.

During learning, the runner supplies `query_budget() -> usize`. It returns the total number of `ask` calls allowed across all executables in this run. The value stays constant after each call. Track calls locally if you need the remaining count. The submitted `run` function has no access to this helper.

When the runner rejects a practice request or a resulting filename, `ask` returns `exit_code = -1`, a reason in `stderr`, empty `stdout` and the original input files. The learner can try again with a different request. The runner saves rejections for inspection and excludes them from teacher exit counts, practice replay and exposure checks. Starters still count as seen. A normal nonzero exit from a teacher remains an observation. Malformed protocol frames, isolation failures, unsafe file types and timeouts still stop the run. Grading and `compare` still require a valid teacher response.

## Measure cumulative transfer

The [curve runner](referee/curve/README.md) compares the calls, reply bytes and learner time required to reach 90% exact with fresh memory and after 2, 4, 8 and 16 training worlds passed. Its two training orders keep the target runs out of later memory. In the IV lab, start with `./curve run spindle_iv --through 2 --target tivra`. View progress with `./curve scores spindle_iv --details`. The runner calls the compute budget wrapper for each job.

## Learn from saved observations

Use a fresh, completed live run as the source. For example, if `alpha` made run 12 and `beta` made run 15 on the same world, the following command gives both learners both sets of observations.

```sh
~/.local/bin/agent-budget heavy ./induce cross 12 15
```

The runner checks that both runs used the same world, starters, build, seed, limits, isolation and number of observations. It checks the learner revisions against the files on disk. Each learner must first reproduce its own submitted program and memory byte for byte. If either check fails, the experiment stops before the swap. The runner then swaps the recordings and saves both programs before it starts any exam.

Each row in the table holds the learner fixed. Each column holds the recorded inputs and replies fixed. The score counts exact matches on the same exam steps for all four programs. Any step seen in either recording or in the starters is excluded. Use the new run numbers to inspect individual programs. An individual score can include more steps than the table.

To run one combination, use the following command.

```sh
~/.local/bin/agent-budget heavy ./induce learn --observations 12 beta
```

This starts with empty memory. It uses the source run's saved starters, seed, query budget and time limit. You can override the time limit with `--seconds`. The runner delivers every input and reply in order, including rejections. It fails the run if the learner requests more observations or stops early. Learning needs no world files or live calls. The usual `test` command requires the original world and checks its digests.

A live run skips recorded runs when it selects memory automatically. Use `--from` to inherit a specific run's memory. Only `--observations` supplies its observations.

### Receive the actual input

In a new learner, use the following call inside `learn`.

```rust
let (input, output) = observe_pair(proposal);
```

In live training the input is the proposal. In replay both values come from the recording. Select the model for the returned command **after** this call. An ordinary `ask` call only works in replay if it matches the entire next saved input. The learner can still spend compute on proposals and update internal state while it does so. This experiment measures what each learner produces from the same evidence.

For a frozen learner that already uses a line of the form `let y = ask(x.clone());`, an optional `learners/NAME.pair` file can pin its SHA-256 digest and the one-based line number, separated by a space. During replay the runner compiles a temporary copy with just that line changed to `let (x, y) = observe_pair(x);`. It records and displays the line number. This adapter requires the proposed and recorded executable names to match because the learner may have selected a model before the call.

## Supply a world

For a fixed command, use `learn [options] LEARNER WORLD COMMAND [ARG ...]`. The referee passes everything after COMMAND to that command verbatim. A command name resolves first in `WORLD/bin/`, then on the local PATH. An explicit executable path can point outside the world. No shell parses the arguments.

```text
world/
  bin/             optional executables
  files/           optional initial files
  starters.json    public input examples
  exam.json        inputs reserved for grading
```

A starter is a request. An exam case can also be a sequence. Both files are JSON arrays. The referee computes the answers itself.

`starters.json`

```json
[{"stdin":"hello"},{"stdin":"two lines\nwith text\n"}]
```

`exam.json`

```json
[
  {"stdin":"new request"},
  {"steps":["first","second"],"files":{"sub/example.txt":"initial contents"}},
  {"stdin":"","boundary":true}
]
```

Strings supply exact UTF-8 bytes. Include any required newlines. Each case starts from a fresh copy of `files/`. A row can add or replace text files through `files`. Place binary files directly in the directory. Within a sequence only file contents and names carry over between processes. Snapshots support relative paths and regular files, up to 512 files and 4 MiB. Links, special files and path traversal are rejected. Permissions, timestamps and empty directories are outside the model.

The [loop world](worlds/loops) uses one executable and one pair of input lists for all three modes. A second example uses the system command without a wrapper.

```sh
~/.local/bin/agent-budget heavy ./induce learn --fresh curious worlds/upper tr a-z A-Z
~/.local/bin/agent-budget heavy ./induce test curious
./induce compare curious 'Mix 42'
```

## Reading a score

- **New test inputs** counts exact matches on exam steps absent from the selected training history. The key includes the teacher digest, command and arguments, stdin and starting file contents. The referee checks probes and all supplied starters from this run and its ancestors. Siblings and unrelated commands do not count. Only probes are available for older runs.
- **Practice repeats** checks how many of the current run's recorded responses the final program reproduces.
- **Test breakdown** shows all cases, including any overlaps. Each step starts with the reference files. A complete sequence uses the student's own files across steps. An exact match requires exit status, stdout, stderr and every resulting file to agree.

These are development cases. If a learner author has seen the exam, exact input filtering cannot make it independent again. Have a separate party supply fresh cases for an independent evaluation. The sample world and its scores are functional checks.

## Isolation and evidence

Run `./induce check` to test the macOS sandbox by itself. It uses two temporary files and the system `cat` command. It does not load a world, execute a learner or open the run database. Success requires a correct read inside the working directory and a permission error on the outside file. A signal, a startup failure or the wrong file contents stop the check.

If macOS refuses sandbox activation with `sandbox_apply: Operation not permitted`, retry the check in a regular Terminal session. Some hosts prohibit nested sandboxes. A self-check failure with a signal means the probe stopped after launch. Keep the full diagnostic when reporting it.

The learner, teacher and student run in the macOS sandbox by default. Before running them, the referee checks that the sandbox allows a file inside a scratch directory and denies a file outside it. A failed check stops execution. The referee never retries without isolation. This applies to learning, testing, predictions, comparisons and probe replay, including older runs. History, score inspection and source export need no sandbox.

The original `--isolated` flag still works. Isolated learning only inherits memory from isolated runs. For reviewed local fixtures only, `--no-isolation` immediately after the verb requests the old local mode for that invocation. It cannot disable isolation on replay of an isolated training run. Local mode uses your account's permissions. It keeps the fresh working directory, cleared environment, time limits and Rust source checks.

The isolated runtime allows the selected executable, its direct script interpreter, system libraries and a private working directory. Commands that need subprocesses or external data may fail. **Compilation is trusted in both modes.** Review submitted source and executables. The runtime check does not establish safety against hostile native submissions. Executable hashes cover the selected file. Interpreters, shared libraries and other host dependencies can still change.

The local database `state/induce.sqlite3` stores source, submitted memory, effective starters, probes, scores, parent links, command arguments and digests. Preserve it and the corresponding world. `predict` uses the saved starter or probe. `test` and `compare` recheck the world.

## Original exercises

`sqlite`, `sqlite/round2` and `upper` still use the original [compatibility rules](src/legacy.rs). SQLite builds `main.db` from each row's SQL setup, uses safe batch mode and disallows dot commands. The final case in an old corpus is a boundary case. The original `test RUN TARGET`, `try` and `list` forms still work. Generic worlds use the exact command supplied. Choose the original SQLite alias for the original protections.

```sh
~/.local/bin/agent-budget heavy ./induce learn curious sqlite/round2 --fresh
~/.local/bin/agent-budget heavy ./induce test curious sqlite/round2
```

## Submit a learner

Put a reviewed file in `learners/<name>.rs`. The referee supplies [the types](src/api.rs) and [the driver](src/guest.rs). The file contains one entry point and any helper functions. See [curious](learners/curious.rs) for a working example.

```rust
fn learn(examples: Vec<Input>, ask: &mut dyn FnMut(Input) -> Output,
         memory: Vec<u8>, seed: u64) -> Submission
```

For a fixed command, each input contains `stdin: Vec<u8>` and `files: BTreeMap<String, Vec<u8>>`. The alias `Files` is in scope. Call `ask` with any allowed input. It returns an exit code, raw stdout, stderr with the public command name and all resulting files. To continue a file history, pass those files to the next call. To fork, reuse a previous copy. Each call starts a new process. Session variables and open transactions do not survive.

Return `Submission { source, memory }`. The source defines `fn run(i: Input) -> Output` and its helpers. The student gets no learning callback or stored memory. Exit 3 means the bundled student declines an input. Errors, refusals and file mismatches all count. A worker failure interrupts scoring. The CLI exits with status 2 for an operational failure. A completed evaluation can score zero.

Use pure Rust in both functions. The runner supplies the Rust prelude and makes `BTreeMap`, `BTreeSet`, `VecDeque` and `BinaryHeap` available by name. The source check rejects `HashMap`, attributes, explicit module paths such as `std`, external code, environment macros and direct terminal printing. See [the exact checks](src/process.rs). The limit is 2 MiB of source and 1 MiB of memory. The learner process has 90 seconds by default, including reference calls. Each student or target call has 4 seconds. Compiler time is separate.

## Build and check

The local build uses Rust, Cargo, system SQLite and the existing offline crate cache. The launcher runs the built binary. Rebuild after changes to the referee. The tool compiles learner files at run time.

```sh
~/.local/bin/agent-budget heavy cargo build --offline --locked -j 2
~/.local/bin/agent-budget heavy cargo test --offline --locked -j 2 -- --test-threads=1
```

The subprocess protocol uses ASCII lines, single spaces and hex byte strings. A dash denotes an empty byte string. A file list is zero or more pairs of hex UTF-8 name and hex contents. The learner receives `start SEED MEMORY COUNT` followed by COUNT lines of `input STDIN [FILES]`. Each learner `input` request gets `output EXIT STDOUT STDERR [FILES]`. The last line is `submit SOURCE MEMORY`. An input for multiple commands uses `exec COUNT ARG0 ... STDIN [FILES]` with a decimal argument count and hex UTF-8 arguments including the command name. An exported student reads one request and writes one `output`. The built-in submission path compiles Rust only.

[Trial results and checks](referee/RUST-01.md) · [Terminal usability checks](referee/CLI-REVIEW.md)

[World and command interface checks](referee/WORLDS.md)
