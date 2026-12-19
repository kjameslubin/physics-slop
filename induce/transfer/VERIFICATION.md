# induce world verification

The batch was frozen on 19 December 2026 at 17:03:55 UTC, before the first executable ran. The SHA-256 digest of `FREEZE.sha256` is `3772b571ed35419cecf0dc006e87b7ecb298ddbfe3bb9c60008c39f9ac23ad46`.

| World | Command | Starters | Held-out inputs | Longer than any starter |
|---|---|---:|---:|---:|
| kivro | `bin/kivro` | 12 | 32 | 15 |
| sulne | `bin/sulne` | 12 | 32 | 15 |
| zepra | `bin/zepra` | 12 | 32 | 15 |

Each request supplies one string of decimal digits on standard input. A line feed ends the string. The output is a string of decimal digits followed by a line feed. Each world contains one compiled Rust executable for macOS on Apple silicon and two JSON arrays of requests. The command name matches the directory name.

## Checks after the freeze

- All 132 strings were distinct. Starter lengths ranged from 1 to 12 digits. Exam lengths ranged from 2 to 128 digits. The exam files were checked for structure, length and overlap only.
- The author checked each executable against a separate awk implementation. Each passed two runs on its 12 starters and 81 fresh cases. All 12 starters also passed without the final line feed. The three executables produced distinct results on the common test set.
- The frozen directories were copied to the destination when a move failed. All nine installed files matched the frozen archive and the checksums before and after the tests. All three executables passed macOS signature verification.

No learner ran. No exam request was executed. These checks establish the results of the author's tests only. Evaluation and independent review are pending.

## Check the installed files

From the directory containing the three world directories, supply the path to the accompanying `SHA256SUMS` file to `shasum -a 256 -c`. The file lists only the nine frozen files. The archive `worlds.tar.gz` contains the same three worlds.
