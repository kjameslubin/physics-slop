# Learn several unknown executables

Design a small neural-symbolic learner in one Rust 2021 file. Give it an original name. Work only in this directory. Use this brief as your sole project context. Do not read other files, conversations, programs, examples, or results. You can test on synthetic tasks you invent here. Leave only this brief and your submission. Stop before evaluation.

## Goal

Your learner shares a dynamic budget of `query_budget()` calls across all executables (from `0` up to `256` or more). Call `observe_pair(req) -> (Input, Output)` instead of `ask` so the learner stays compatible with recorded-observation replay. Never exceed `query_budget()`, and handle `query_budget() == 0` cleanly with zero calls.

Produce one standalone Rust program `fn run(x: Input) -> Output` for all the executables. Treat executable names as opaque identifiers and infer behavior only from observations. Do not supply ready-made command behaviors, flag conventions, or domain-specific algorithms.

## Required design properties

1. **Elementary, stateful, compositional language:** Start with a small, explicit set of pure operations. Support both stateless transforms and **stateful sequence transduction** (carried integer or byte state across items left-to-right or right-to-left, conditional emission of 0, 1, or more items per step, Euclidean division and remainder, and strict elementwise zipping separate from explicit scalar broadcast). Avoid overloading one operator with incompatible edge behavior on length-1 inputs.
2. **Executable neural modules plus transferable guidance:** Treat small neural circuits (including recurrent or stateful circuits) as executable code inside composed programs, searching directly over their connections and weights alongside symbolic operations. Also train a compact transferable prior (a neural search guide and/or parametric multi-hole abstractions stored in `memory`) that speeds up discovery on distinct later tasks. Provide one compile-time boolean flag to freeze neural updates for ablation.
3. **Prediction-aligned scoring:** Prefer short explanations that predict new observations across all four output ports (`exit_code`, `stdout`, `stderr`, `files`). Account for the cost of learned parameters, literals, branches, and exceptions. Make sure wrong non-empty predictions pay a real cost — never use an asymmetric compression objective that prefers emitting a constant non-empty string when the true output is usually empty.
4. **Causal active probing:** Screen diverse starters (for example, short and long) before mutating one starter repeatedly. Check potentially unused input channels (extra arguments and extra files) together in one bundled probe on a non-trivial starter before testing them separately. Avoid spending repeated calls mutating an identity input (`stdout == stdin`, unchanged files) when non-identity starters exist. On a non-trivial input, use a few single-site perturbations to detect locality radius, direction of influence, state persistence, and length sensitivity, then pick probes that falsify the leading explanation or split top rivals.
5. **Clean, bounded compute:** Stay deterministic under `seed`. The harness compiles both learner and student with `-C opt-level=2`. Keep runtime comfortably within the time limit across budgets from `0` to `256`.

## Required self-checks (invented tasks only)

Verify on synthetic tasks you invent here:

- A stateful sequence transform with length generalization (tested on inputs much longer than training inputs).
- A multi-executable file-and-stream task with both clean paths and error paths (confirming mostly-empty ports do not emit spurious constants).
- Tight budgets (`0` and `8` calls) and a larger shared budget (`64` calls).
- An ablation disabling the learned neural component on an invented task where the emitted program calls it, reporting exact prediction changes.
- Cross-run `memory` transfer from one invented task to a distinct second task.

In your final reply, report what you supplied, what the learner inferred, exact self-check results, and main shortcuts or limitations.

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
