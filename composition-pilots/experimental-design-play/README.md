# Run and teach directory programs

From this directory, run `python3 -B play.py`. Use Tab to complete commands, typed operations and folder names. Press Tab twice to see alternatives. Press `?` for help and `q` to leave.

## Try a structured folder

Type `samples` to browse five examples. Each one uses a fresh copy of the [sample files](samples). The tree shows a short preview. Use `cat` for full lines or `files` for exact strings, including newline escapes.

| Command | Example |
|---|---|
| `sample day` | A configuration file selects a delivery route. Three stops include one repeat. |
| `sample night` | Only the configuration changes. This route has two stops. |
| `sample rush` | The same files, with all four orders on the active route. |
| `sample logs` | Event records, repeated sends and out-of-order timestamps. Try `cat runs/west.log` and `run f14 read lines unique`. |
| `sample inbox` | A list of messages with a duplicate, a backup, a missing file and an unlisted file. Compare `run f3` with `run join0 read lines filter(resolve file) unique`. |

**Return at any time.** Use `reset` to discard edits to the displayed sample or question. Use `home` to return directly to the launch tree with `0extra3/`. Both keep your lesson, including a frozen program and deferred questions. Use `new` to clear the lesson as well. The original eight-edit experiment still starts at `step 0`.

### Follow links through three files

Enter these commands in the tester.

```text
sample day
cat start.cfg routes/day.txt
trace f14 read lines map(resolve) map(read)
sample night
run f14 read lines map(resolve) map(read)
write orders/417.txt "READY 5 belts"
run f14 read lines map(resolve) map(read)
reset
```

The first trace reads the route from `start.cfg`, resolves each listed path relative to the depot, and reads those files in route order. The order records are single lines without trailing newlines. The route files and logs use newline-separated records.

### Teach from the result alone

Start in automatic mode with a fresh lesson. Enter the two lines below. Check the prediction on each new tree before you press Return.

```text
sample day
learn ["READY 3 gears", "HOLD 7 bolts", "READY 3 gears"]
```

The first follow-up in this replay selects the night shift and predicts `["HOLD 2 belts", "READY 12 washers"]`. A lesson started on a sample uses questions from the same project. The tester changes the selected file, or reverses, rotates, truncates and repeats rows. These are prepared tests with no answer labels. Agreement on them is provisional. The sample files and questions do not change the original experiment or its scores.

## Browse available programs

Type `programs` to see all 16 saved functions, what they return here, and the first three surviving candidates. A result of `0 paths` is an empty list. A function that cannot run on the current folder shows `no result`.

| Command | What you see |
|---|---|
| `library` | Saved functions in numeric order from `f0` to `f15` |
| `library f7` | Input type, output type and definition from the running program |
| `programs all` | All surviving candidates with their numbers |
| `programs f7` | Definition of `f7` and candidates containing it |
| `ops all`, `ops f7` | All operations by input type, or just the ones that can follow `f7` |
| `files` | Indexed file names and contents in the order that `f7` uses |

`run f7` calls a saved function. `run #7` runs candidate 7 from the current search. You can paste trailing comments such as `run f7 map(read)  # read all files`. File names and teaching answers keep their literal hash marks.

## Teach a list of characters

On the starting tree, enter the following line. It also works after the extra empty folder appears.

```text
learn ["d", "a", "t", "a", "\n", "\0", "\0", "\0", "\0", "\0"]
```

This example uses the character at index *i* in file *i*, starting at zero. A missing character becomes NUL (`\0`). Each starting file contains `data\n`, including the newline. The matching program was `f7 map(read) enumerate charAt fill(nul)`. Use `trace` to see its work on the next question.

| Index | File | Contents | Result |
|---:|---|---|---|
| 0 | a.txt | Red | `R` |
| 1 | book/b.md | blue | `l` |
| 2 | c.csv | x | `\0` |
| 3 | d.txt | mint | `t` |

`enumerate` pairs each string with its zero-based index. `charAt` returns an optional character per pair. `fill(nul)`, `fill(empty)`, `fill(space)` and `compact` substitute NUL, substitute an empty string, substitute a space or drop missing values. These operations were supplied after the teacher described the task. The search chose how to combine them. The test on 64 new trees checks that program's behavior. It does not test whether the learner can invent indexing.

The list search cycles through queues by value type. It tests up to 24,000 proposals of up to six operations and keeps at most 64 of the shortest matches. An unlabeled folder with varied contents helps it distinguish intermediate results. Four extra question folders with different file contents are available in list mode. As with all other modes, a single survivor does not establish that the answer is unique.

You can edit the question before answering. Try `write c.csv "fox"`, then `run`. The third character changes from NUL to `x`. Use `undo` to revert. A change to contents creates a different example even if all names stay the same.

Use double quotes for file contents, including `""` for an empty file. The console accepts escapes for newline (`\n`), tab (`\t`) and NUL (`\0`). It accepts lists of up to 128 strings, up to 1,024 characters each and up to 32,768 input characters overall. Single-quoted list items copied from older output also work. To give more evidence, type a list directly. A new `learn` command starts a new search.

## Try teaching a rule

Type `z` at the first prompt. The learner uses that single text answer. It guesses that you want the first character of the last name, shows how `znew6` gives `"z"`, then displays a new directory. Its prediction is `"r"` from `river.txt`.

- Press Return if that answer is right. Enter a different answer to correct the learner. For example, `m` fits the first character of the last **folder** name, `moss`. The learner retains both answers.
- Type `next` to skip a question, `history` to see the answers, or `undo` to go back. The selected name appears in yellow when the console can identify it. Folders are cyan, and predictions are green. Use `color on` or `color off` to override the terminal setting.
- Enter `learn` followed by an answer to start a fresh search. Bare letters work directly. Quote text digits or reserved commands, for example `"0"` or `"q"`. Bare numbers at startup still filter the saved count candidates. Use `learn 10` to teach your own numeric rule.

**What was 7/8?** The starting folder comes from the original demonstration after seven of the eight saved edits. The last edit adds an empty folder. Use `step` to inspect the edit history, `step 0` for the unedited tree or `ask` to replay the full question. Test folders are separate examples. The slash after a directory name does not affect sort order. The symbol ␠ represents a space.

## Teach a rule about depth

Start a fresh session. Type `t` for the example with `0extra3/b5633.txt`, then `a` for the empty folder `delta/`. The first search misses. The console keeps both answers and searches longer paths. To supply your own third test, enter these lines at the next prompts.

```text
world top/apple.txt top/zoo/bird.md
predict
d
```

Several programs can return `d`. In the original console, even the seven operations `entries first closure(entries) last base chars last` could explain all three answers. That program visits entries in order of depth. It picks the last entry at the greatest depth, which can be an empty folder. The original search stopped at six operations.

For a more specific rule, take the first top-level folder in display order. Select its deepest file. Take the first displayed file in a tie. If the folder contains no files, use that folder's own name. Return the last character, including the extension. If there is no top-level folder, this program has no result. To inspect it directly, use the following commands.

```text
world top/apple.txt top/zoo/bird.md
trace entries filter(dir) first orSelf(f7) maxDepth base chars last
```

The trace shows `top/zoo/bird.md` and then `"d"`. The console supplies two general operations here. `orSelf(f7)` runs the existing recursive file listing and uses the input path when the list is empty. `maxDepth` picks the first path at the greatest depth. Its counterpart `minDepth` picks the first path at the least depth.

For the automatic lesson, start with `new` and give the following answers one at a time. Skip the custom `world` command in this replay.

| Answer | Selected name under the rule |
|---|---|
| `t` | `0extra3/b5633.txt` |
| `a` | `delta/` |
| `s` | `books/front/fern.rs` wins the tie with `palm.py`. The file `almanac.csv` precedes the first folder. |
| `n` | `linen/` |
| `d` | `archive/zoo/bird.md` is deeper than `archive/apple.txt`. |
| `g` | `cart/fruit.log` is a file. The deeper `cart/spare/deep/` is a folder. |
| `t`, then `h` | Confirm `garden/poppy.txt` and the empty folder `birch/`. |

## Defer a question and supply your own test

At the prompt enter one line at a time. The example below teaches a rule that returns the first character of the last name in lowercase.

```text
z
r
defer
world alpha.md willow/
w
deferred
revisit
r
```

The first two examples fit rules that preserve case and rules that convert the output to lowercase. The learner tries a variation containing `River.txt`. With `defer`, that exact tree goes into a queue. No program is removed and the streak stays unchanged. The next question is optional. Use `world` to replace it with a test of your own. Two correct predictions still leave a disagreement. When you return to `River.txt`, the answer `r` selects the lowercase interpretation.

| Command | Effect |
|---|---|
| `defer` | Put aside the current unanswered tree and select another. |
| `deferred` | List open questions and the number of distinct results the current programs give for each. |
| `revisit` or `revisit 2` | Restore the oldest or numbered question. Answering removes it from the queue. |
| `world A.txt sub/B.md "empty folder/"` | Build a replacement example. A trailing slash creates a folder. Use quotes for spaces. |
| `empty` | Start with a blank directory, keeping the learned programs and previous answers. |
| `file notes/doc.txt`, `dir archive` | Add to the displayed tree. |
| `write notes/doc.txt "first\nsecond"` | Create or replace a file with up to 1,024 characters in the temporary tree. |
| `mv notes archive/notes`, `rm archive` | Move or remove entries in the disposable example. Use `undo` to reverse the edit. |
| `predict` | Check whether your change makes the programs disagree. |

Edits change the question only. Press Return or enter an answer to supply evidence. All names are relative to the displayed temporary directory. No command reads or edits your personal files. A fresh search or `new` clears the queue. A deferred tree stays available if other evidence resolves its ambiguity.

## When the learner stops

Two consecutive correct predictions on previously unanswered trees trigger a disagreement check. The learner freezes only if the lead program can run on at least one other test and **none of the checked trees separates the remaining programs**. A differing answer or a missing result from only some programs counts as disagreement. A deferred question that still separates candidates blocks the automatic freeze. The learner can ask about another separating case. If only deferred questions remain informative, it waits for you.

The initial answer earns no credit. A correction resets the streak. Repeating the same tree, skipping, deferring or editing it earns no credit. These rules apply to new searches. Bare numbers at startup still filter the 107 saved count candidates.

| Command | Effect |
|---|---|
| `freeze` | Lock the leading program now, even with unresolved questions. |
| `run`, `trace`, Return | While frozen, execute the selected program without teaching. |
| `next`, `world`, `file`, `dir` | While frozen, test more inputs without changing the program. |
| `resume` | Keep the earlier answers and start a fresh streak. In automatic mode, get a new question if the current one has already been answered. |
| `undo` | Reverse one action, including a deferral or freeze. |

The freeze lasts for this session. Copy the printed `run` command for use in a later session. Agreement on a finite set of trees leaves open the possibility of a counterexample elsewhere.

## Stay on one folder

Type `manual` before teaching if you want to control every edit. Type `auto` to resume automatic questions.

```text
manual
learn "0"
trace
file !note
run
undo
step 0
run
```

On the starting tree the first name is `0extra3`. The first `first` selects this name. The `chars` operation splits text into Unicode code points. The second `first` selects the first character. After adding `!note`, the result becomes `"!"`. At step 0 the result is `"a"`.

## Run programs on the displayed tree

| Command | Action |
|---|---|
| `new` | Restore the 107 saved candidates and the step 7 tree. |
| `programs`, `programs all`, `programs f7` | Browse functions, list all survivors or see candidates containing a function. |
| `run 2` | Execute program #2. IDs start at 1 and stay fixed until the next search or restart. |
| `run`, `trace` | Run the first survivor or show its intermediate results. |
| `run f2 first chars first` | Execute an expression you supply, independent of the candidates. |
| `run entries filter(dir) count` | Count immediate directories. |
| `trace f8 count` | Inspect how the suffix filter counts files at any depth. |
| `ops`, `ops f2 first` | List valid first operations or valid next operations after a prefix. |
| `predict`, `counts` | Show predictions from the remaining candidates or the four reference counts. |
| `tree`, `file notes/test.txt`, `dir empty` | Inspect or change the temporary tree. |
| `step 0`, `ask` | Load the original tree or all eight saved edits. Both clear custom changes and retain candidates. |
| `undo` | Reverse one answer, tree change or search. |

Only the toy language executes. No shell commands or user files are involved. A generated project surrounds the displayed folder. Operations such as `up` can inspect that project. Argument 0 is `start.cfg` and argument 1 is `.txt`.

## What the learner can infer

The original 107 programs fit six count examples. In this replay a number filters existing candidates. The new search starts with one answer of your own. Later answers filter programs. If all candidates fail, the learner tries a new joint search using all your accepted answers plus the correction. On failure the previous examples and guess remain available. A correction on the same tree requires an undo first.

The numeric search uses the pilot beam. The first text search uses up to six operations and 24,000 proposals. It checks operations that select text from a list as soon as it reaches the list. It uses the unlabeled original directory to distinguish intermediate states. Shorter fits come first. The supplied operation `chars` and the new search order are specific to this console.

If the first text search finds no fit, the console tries up to 24,000 additional proposals and ten operations per program. This second search combines path navigation with a name or content read, optionally followed by a split and selection. It uses two more unlabeled trees to help keep distinct paths separate. Only your answers determine which programs fit. This search can still miss programs, including ones that agree on all the intermediate test trees and differ elsewhere. The new depth and fallback operations are specific to this second search and the interactive runner.

The console first considers twelve hand-written folders in [practice.py](practice.py). After the deeper search, it includes five more folders to test depth, ties and empty branches. When they give no usable disagreement, it also tries bounded variations, including changing case, nesting, repeated names, confusing suffixes and empty folders. The latest labeled tree supplies names for some of these variations. The stopping check evaluates both sets plus previously asked and deferred questions. It removes repeated and already answered trees by their visible paths. The displayed total counts test trees, including cases where all programs return no result.

Selection prefers a disagreement, then a usable lead prediction, the number of disagreeing program pairs and a change in the lead answer. Equivalent programs can vote more than once. The checks are predictions from this limited candidate set. They provide no statistical confidence bound. The frozen evaluation, saved 107 programs and earlier one-answer scores are unchanged.

Run `python3 -B test_console.py -v` from this directory to check the saved programs, active questions, corrections, colors, manual controls and temporary filesystem.
