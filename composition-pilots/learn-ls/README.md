# Learn a directory listing from an executable

The learned program reproduced the bytes of the installed `/bin/ls` on 2,688 checks. The experiment covers one directory, captured output, the C locale, and combinations of `-a`, `-r`, `-S` and `-p`. It does not cover terminal layout, other locales, multiple operands, permission errors or every option.

[Plan](protocol.md) · [Program](model.json) · [Search trace](search.json) · [Results](results.json) · [Neural baseline](neural-results.json)

## Try it

Run these commands from this directory. The first two run the learned program. The third runs the teacher for comparison.

```sh
./learned_ls.py .
./learned_ls.py -arSp .
LC_ALL=C /bin/ls -1arSp .
```

The learned command requires Python 3 and a local C compiler. The startup cost includes compiling a small reader in a temporary directory. The command imports neither the teacher nor the search code. The [standalone check](cli-check.json) ran a separate copy containing just [the CLI](learned_ls.py), [the model](model.json), [the interpreter](language.py), [the adapter](stream.py) and [the stream reader](reader.c). It compared 32 process outputs with option letters supplied in reverse order.

## What the learner received

The OS adapter opens one directory and returns the next raw entry on request, including dot and dot-dot. Each record has byte name, size, type code, byte length and inode number. It uses `opendir`, `readdir` and `fstatat` without following symlinks. No file contents are read. Directory enumeration, metadata and closure of the stream are provided.

The learner searches a restricted language of record transformations. It can read a prefix or the entire stream, keep or omit rows using byte comparisons, sort by a field, reverse order, conditionally add a byte, and write a field with a delimiter. We provided these operations and the program shapes. It inferred their use, field numbers, literals and ordering. The learner receives numeric task IDs. A small CLI maps option letters to those IDs. The model was trained by enumerating programs and testing them on counterexamples. It contains no neural parameters.

Eight contrived directories provided 40 outputs, one plain and four single-option listings per directory. The search used the first example and added failures until it matched every example. The two later questions brought the total to 42 distinct training cases. We used the local macOS executable, with output captured through a pipe and `LC_ALL=C`. During development we also inspected the utility manually to scope the experiment.

## The recovered program

The first proposal read up to eight entries, discarded names containing a period anywhere, reversed the remaining records and printed their names. The next directory exposed the mistake with names such as `read.me`. The second proposal still stopped after sixteen entries. A wider example eliminated that limit.

The final base program reads until end of stream, omits names whose first byte is 46, orders by the name bytes and prints each name followed by byte 10. In human terms it discovered the leading-dot rule and alphabetical listing in the C locale. On the test set, printing unfiltered names matched 0/168. Filtering hidden names and retaining the native directory order matched 8/168.

| Option | Learned edit after correction |
|---|---|
| `-a` | Remove the filter. |
| `-r` | Reverse the sequence. |
| `-S` | Apply a stable descending sort by size after the name sort. |
| `-p` | Append byte 47, a slash, when the type field equals 16384. |

### Two experiments that changed the answer

1. [Order](question.json). From single options the learner could not tell which edit came first. It compared the outputs of possible orderings to pick a request that separated them. Three files had different sizes. On `-rS` the teacher printed Bell, pine, mango. That selected the size sort followed by reversal. Three of the original six syntactic orderings remained. They differ in placement of the suffix operation, which leaves the size key unchanged and commutes with reversal.
2. [Size versus type](guard-check.json). All visible training directories happened to report 64 bytes. The initial `-p` program appended a slash to anything this size. After spotting the ambiguity, we supplied a separate routine to enumerate alternative equality tests and propose files of different sizes. The learner chose an ordinary 64-byte file named `probe`. The response was `probe` without a slash. Repeating the synthesis selected file type instead of size. No held-out listings were used in the correction.

## Frozen programs on new data

| Training stage | Plain | One flag | Multiple flags | All |
|---|---:|---:|---:|---:|
| Independent edits, default order | 168/168 | 638/672 | 612/1,848 | 1,418/2,688 |
| Order question only | 168/168 | 638/672 | 1,074/1,848 | 1,880/2,688 |
| Type question only | 168/168 | 672/672 | 1,184/1,848 | 2,024/2,688 |
| Both questions | 168/168 | 672/672 | 1,848/1,848 | 2,688/2,688 |

The 16 configurations ran on the same 128 new fixtures and 40 installed standard library directories. The fixtures include 121 seeded directories and seven targeted cases including equal sizes, Unicode, embedded newlines, large directories, symlinks and hidden entries. Comparisons use exact bytes. One two-flag configuration was queried during training on a different directory. The other ten combinations were absent from training. This measures generalization to new directories for a restricted family of operations.

## Separate neural check

After the symbolic experiment we trained two small networks on the eight plain demonstrations only. We supplied a newline writer and comparison sort. One network predicts inclusion using one-hot byte features. The other compares two names using position-wise byte comparisons and metadata. The two networks have 10,742 parameters combined. All five seeds fit all 69 inclusion decisions and 456 ordered training pairs. Across seeds, 15–17 of 168 whole test listings were exact, with a median of 16. Supplying a correct sort gave a median of 54. Supplying a correct filter gave 30. A single misplaced name fails an entire directory. This is a limited diagnostic with small training data and different inductive biases. It says little about larger neural learners.

## Reproduction

Run in a copy to preserve these results. The experiments use temporary directories. OS behavior, installed packages and metadata can differ across machines. The reader requires the local C toolchain. Only the neural baseline requires NumPy.

```sh
python3 -B train.py
python3 -B repair.py
python3 -B evaluate.py
python3 -B check_cli.py
python3 -B neural.py
```

[Fixtures and teacher](worlds.py) · [Search](synth.py) · [Training](train.py) · [Intervention](repair.py) · [Evaluator](evaluate.py) · [Baseline](neural.py)
