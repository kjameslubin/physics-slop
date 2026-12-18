# First Rust trial

The same [learner](../learners/curious.rs) ran on both development targets with seed 1. The first run started fresh. The second inherited 144 bytes of neural weights. The learner had 64 calls available per target.

| Saved run | Actual calls | Practice replay | Main steps | Whole sequences | Boundary |
|---|---:|---:|---:|---:|---:|
| 3 · SQLite | 64 | 59/64 | 0/11 | 0/9 | 0/1 |
| 4 · upper | 32 | 32/32 | 4/4 | 3/3 | 1/1 |

The learner tries to infer a byte substitution with optional reversal. It can do this for upper. If that fails, it records compact response and file edits keyed by a fingerprint of the whole input. It skips large edits and file creation or removal. A hash collision can yield a wrong answer.

The SQLite student reproduced a known insert of 9. It declined the same insert of 18 on the same file. The learner found no general SQLite implementation. Neither target tests independently invented abstractions. The smaller target matches the supplied search language.

## What the checks establish

- **Repeatability.** Runs 1 and 3 have the same learner revision, seed, initial memory, 64 requests, 64 answers and generated student digest. The referee's CLI changed between runs. Runs 2 and 4 have the same student digest.
- **Neural contribution.** A four-unit network scores potential experiments. In a separate test with the SQLite starters, freezing online updates and retaining the initial scores changed 48 of 64 probe positions. The first change was at probe 10. This establishes an effect on choices. It does not measure a benefit to accuracy or compute.
- **Grading.** A test student skipped a write. Its next read passed with the reference file and failed with its own file. The file mismatch persisted too. I corrected the test assertion to include both differences. Other tests cover changed exam data, modified student code, the call limit, fresh starts, memory transfer and source checks.
- **Usability.** A separate read-only reviewer changed a filter value and reproduced the failure. The reviewer identified ambiguity between exam cases, starter numbers and practice probes. I separated the labels and added a copyable command with `--probe`. I repeated the changed filter and insert checks and compiled an exported student separately. The reviewer did not independently validate the learning results.

Both corpora are visible development data. The reference and student run in separate local processes. This trial has no OS isolation against a malicious author. All SQLite observations concern the system CLI and its safe batch settings.
