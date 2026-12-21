# Learn unknown executables

Build the strongest original neural-symbolic learner you can within the interface limits below. Give it an original name. You choose the architecture, scale and methods. There is no bonus for a small implementation. The runtime limits apply to the submitted software. Take the time you need to develop it.

Your learner can experiment with unfamiliar executables, observe the results and produce a standalone program that predicts their behavior. Aim for high exact accuracy on new inputs under tight query budgets. The main research goal is to need fewer calls to acquire new skills as experience accumulates. Later runs can receive the memory returned by earlier runs of the same learner. The call limit can be zero and can vary between runs. Calls are shared across the executables in a run.

## Independence

Use only this brief and your own work in this directory. Do not consult other project files, agents, conversations, memory, results or the internet. Invent your own synthetic tasks. Disclose what knowledge you supplied and what the learner actually acquired. Avoid encoding a catalog of anticipated answers.

## Standard of evidence

Go beyond the first working version. Find a substantial failure, investigate it, try competing improvements and measure the effect. Increase the difficulty if your tests are easy. Reserve a separate set of invented tasks for final evaluation. Freeze the learner before opening their results.

Compile and run the emitted students. Measure exact predictions on unseen inputs. Compare the calls needed for the same accuracy with empty memory, relevant experience and unrelated experience. Disable the learned neural component in a matched comparison to measure its contribution. Report failures and regressions as well as gains. Honest negative results are useful.

Leave this brief and one named Rust 2021 submission. Report the strongest evidence, limitations and what you tried. Stop before external evaluation.

## Interface

The harness provides these types and collections in scope for both `learn` and `run`. Do not redeclare or import them:

```rust
// Already in scope:
// BTreeMap, BTreeSet, VecDeque, BinaryHeap
pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub argv: Vec<String>,
    pub stdin: Vec<u8>,
    pub files: Files,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub files: Files,
}
pub struct Submission {
    pub source: String,
    pub memory: Vec<u8>,
}
```

During `learn` only (not `run`), the harness also provides:

```rust
fn query_budget() -> usize
fn observe_pair(proposed: Input) -> (Input, Output)
```

Supply this entry point and any helper functions:

```rust
fn learn(
    examples: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    memory: Vec<u8>,
    seed: u64,
) -> Submission
```

Note: use `observe_pair(req)` for all queries so the returned `(actual_input, output)` pair is always used (during live learning `actual_input == req`; during recorded-observation replay `actual_input` is the recorded request). Do not declare local stubs for `query_budget` or `observe_pair` in the final file.

The `examples` vector contains inputs only. Each available executable appears as `argv[0]` in at least one example. Choose any of those names. You control the rest of `argv`, `stdin`, and `files`. Each call runs a fresh process with exactly the supplied files and returns every file after execution. To continue a sequence, pass the returned `files` into the next call. A nonzero exit is a valid observation; exit code `-1` indicates a rejected request (excluded from replay, still consumes 1 query). The first run receives empty `memory`.

Return standalone Rust source defining `fn run(x: Input) -> Output` and its helpers. The harness compiles it separately with the same types and collections. It receives one request at a time with no callback, learner code, `query_budget`, `observe_pair`, or saved `memory`. Predictions must match `exit_code`, `stdout`, `stderr`, and all resulting `files` exactly, including chained sequences that carry forward predicted files.

## Limits

Use the Rust prelude and the supplied types and collections only. No external crates, attributes, I/O, external processes, or `unsafe` code. The harness rejects `#` and these identifiers anywhere in learner or student source:

```text
extern unsafe std core alloc HashMap mod super crate include include_str include_bytes
env option_env macro_rules println eprintln print eprint dbg asm global_asm api
```

Keep `argv` within 256 strings and 64 KiB total, with no NULs. Keep `stdin` within 64 KiB. Use at most 512 regular files totaling 4 MiB, with relative paths up to 1024 bytes and 32 components (no empty components, control characters, `.` or `..`). Invalid requests can return exit `-1` or stop learning.

Each source file can be up to 2 MiB; `memory` can be up to 1 MiB. Default learning time limit is 90 seconds (including calls); each teacher or student invocation has 4 seconds. Both learner and student compile with `rustc --edition=2021 -C opt-level=2 -C debuginfo=0 -C codegen-units=1`. For heavy local builds or tests, prefix commands with `~/.local/bin/agent-budget heavy`.
