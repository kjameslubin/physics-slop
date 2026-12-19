# Learn several unknown executables

Design a small neural-symbolic learner in one Rust 2021 file. Give it an original name. Work only in this directory. Use this brief as your sole project context. Do not look for other files, conversations, programs, examples or results. You can test on examples you invent here. Leave only this brief and your submission. Stop before evaluation.

Your learner has one shared budget of 64 calls. It chooses the experiments. It must produce one standalone Rust program for all the executables. Use elementary operations. Treat executable names as opaque identifiers and infer behavior from observations. Do not supply ready-made command behaviors or target-specific rules.

Treat a neural network as executable code. Search directly over its connections and weights as well as over symbolic programs. Choose the representations, search procedure and allocation of compute yourself. The learner must infer from experience when a learned function is useful, which data it operates on and how to compose it with other functions. Give it a way to retain and reuse discoveries across runs.

Start with a small, explicit set of elementary operations. Avoid baking complete algorithms into individual primitives, preprocessing, candidate templates or experiment generators. Prefer short explanations that predict new observations. Account for the cost of learned parameters, literals, branches and exceptions. Design probes that can disprove the learner's preferred explanation.

On a task you invent, check whether the emitted program actually calls a learned neural function and how predictions change when you disable it. Report what you supplied, what the learner discovered and any shortcuts or limitations. Keep the submission compatible with the unmodified interface below.

## Interface

The harness provides these types in scope. Do not redeclare them.

```rust
use std::collections::BTreeMap;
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

Supply this function and any helpers it needs.

```rust
fn learn(examples: Vec<Input>, ask: &mut dyn FnMut(Input) -> Output,
         memory: Vec<u8>, seed: u64) -> Submission
```

The examples contain inputs only. Each available program appears as `argv[0]` in at least one example. Choose any of those names. You control the rest of the argument vector, stdin and the entire file map. Each call starts a fresh process with exactly the supplied files. The result includes every file after execution. To continue a sequence, pass that map into another call. A nonzero exit is an observation. The first learning run has empty memory. Later runs can receive the memory you return. Use the seed for repeatability.

Return standalone source defining `fn run(x: Input) -> Output` and any helpers. The harness compiles it separately with the same types. It gets one request at a time, with no callback, learner code or saved memory. Each prediction must match the exit code, both output streams and all resulting files exactly. Tests include new inputs and can include sequences that carry forward the predicted files.

## Limits

Use the Rust prelude and supplied types only. No dependencies, attributes, I/O, external processes or unsafe code. The harness rejects `#` and these identifiers in either submission.

```text
extern unsafe std core alloc mod super crate include include_str include_bytes
env option_env macro_rules println eprintln print eprint dbg asm global_asm api
```

Keep argv within 256 strings and 64 KiB total, with no NULs. Stdin can contain up to 64 KiB. Use at most 512 regular files totaling 4 MiB. Use relative paths up to 1024 bytes and 32 components. No empty components, control characters, dot or parent components. Invalid requests can end learning.

Each source file can contain up to 2 MiB. Memory can contain up to 1 MiB. Learning has 90 seconds including calls. Each individual program invocation has 4 seconds. For heavy local builds or tests use `~/.local/bin/agent-budget heavy` before the command.
