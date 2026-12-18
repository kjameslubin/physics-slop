# Terminal review

The previous summary led with counts, a revision and file offsets. Its request count of 64/64 could be read as an accuracy result. The previous trace also printed reversed strings and invalid text. The new summary leads with exact matches on test inputs absent from practice. The first line of the learning display names the real program supplying the answers.

## Checks

- A separate reviewer used a disposable copy of the CLI. They could identify the practice and test results, inspect the fifth practice request, and change the insert from 9 to 10. They found a warning about the previous build confusing. I revised it and repeated that comparison. A comparison does not update the saved score.
- I ran a fresh SQLite session in a separate working directory, including the full trace. The display described byte sequences instead of printing invalid characters. The student reproduced 59 of 64 practice observations and 0 of 12 new requests. These are development cases.
- The terminal check produced ANSI colors in a pseudo-terminal and plain output with NO_COLOR. The tests check non-text input, color overrides, clean Rust export and the difference between untested and scored runs.
- The revised display uses the same rules for every learner. It shows requests in order, responses, measured file changes and scores. It no longer assigns experiment categories or describes how the generated program works.

A changed test runner still prevents rescoring an old run. Existing results remain readable. Fresh learning and tests for this review ran outside the saved run history.
