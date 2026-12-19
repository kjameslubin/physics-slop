# Learn several unknown executables

Design a small neural-symbolic learner in one Rust 2021 file. Give it an original name. Work only in this directory. Use this brief as your sole project context. Do not look for other files, conversations, programs, examples or results. You can test on examples you invent here. Leave only this brief and your submission. Stop before evaluation.

Your learner chooses the experiments. It must produce one standalone Rust program for all the executables. Use elementary operations. Treat executable names as opaque identifiers and infer behavior from observations. Do not supply ready-made command behaviors or target-specific rules.

The runner supplies `query_budget() -> usize` during learning. It returns the total number of `ask` calls allowed across all executables in this run. The default is 64. The value stays constant after each call. You can stop early. Exceeding the limit fails the run.

Keep useful partial explanations when a single rule fails. Try to compose them into a short program. Choose experiments that distinguish competing explanations. Train a small neural network during learning and let its predictions affect real decisions. Make its online updates easy to freeze for a later comparison. In your reply explain what you supplied, what experience can change and what can transfer.

## Interface

The harness supplies `BTreeMap`, `BTreeSet`, `VecDeque` and `BinaryHeap` by name in both submissions. It also provides the types below. Do not import or redeclare them.

```rust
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

Use `let (input, output) = observe_pair(proposal);` for each experiment. This helper is in scope during learning and uses one call. Keep the `ask` parameter in the function signature. During live learning the helper returns your proposed input with its reply. During replay it returns the next recorded input with its reply. Select the model and update your evidence using the returned input, including its actual command name.

## Limits

Use the Rust prelude and supplied types only. No dependencies, attributes, I/O, external processes or unsafe code. The harness rejects `#` and these identifiers in either submission.

```text
extern unsafe std core alloc HashMap mod super crate include include_str include_bytes
env option_env macro_rules println eprintln print eprint dbg asm global_asm api
```

Keep argv within 256 strings and 64 KiB total, with no NULs. Stdin can contain up to 64 KiB. Use at most 512 regular files totaling 4 MiB. Use relative paths up to 1024 bytes and 32 components. No empty components, control characters, dot or parent components.

A rejected request costs one call. The runner returns `exit_code = -1`, the reason in `stderr`, empty `stdout` and the original input files. You can try a different input. Malformed frames, unsafe file types and timeouts can still end learning.

Each source file can contain up to 2 MiB. Memory can contain up to 1 MiB. Learning has 90 seconds by default, including calls and final program synthesis. Each individual program invocation has 4 seconds. For heavy local builds or tests use `~/.local/bin/agent-budget heavy` before the command.
