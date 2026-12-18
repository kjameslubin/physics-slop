# Argument Lab

**Can a learner predict combined options after seeing only individual options?** This is a separate terminal experiment. It starts with zero examples and leaves the filesystem tester unchanged.

## Run a lesson

From this folder, open [lesson.txt](lesson.txt) in a text editor and run `python3 -B lab.py` in Terminal. The lab uses Python 3.10 or newer and its standard library. The key check and exam use the local Unix grep executable.

1. Paste the lines that start with `teach`, in order. Stop between lines to see the effect of each observation. The file also works as a single paste. Blank lines and comments are ignored.
2. The lab shows the leading program's prediction **before** each update, followed by the number of candidates left and any change to the leader. `history` gives the whole sequence. `model` shows the current program.
3. After the last line, type `trace grep -ivc blue notes.txt`. Check whether `grep -c -v -i blue notes.txt` gives the same result. The parser already treats these as the same request. Neither command teaches the model.
4. Type `exam` once. Look at the **pairs** and **triple** columns across the checkpoints. Type `misses` to inspect up to three errors from the final checkpoint.

For the clean comparison, use only the supplied teaching lines until the first exam. The user controls every label. Only `teach` or its alias `learn` adds evidence. `undo` retracts one accepted answer. `new` starts an independent run in memory, retaining your virtual files. Restart to restore the supplied files. Exit with `q`.

## Read the results

- **Before** measures whether the prior leading program got the next answer right. The first leader can try the wrong operand as a filename.
- **Candidates** counts distinct programs in this grammar, including different programs with identical behavior. Fewer candidates means your examples ruled out more hypotheses. One survivor gives no guarantee outside the grammar.
- **Exam** compares the exact output text of every earlier leader with a local fixed-string grep reference. The 64 requests cross eight new file and pattern pairs with all eight flag subsets. The columns cover eight plain requests, 24 single options, 24 pairs and eight triples. The cases include duplicates, spaces, mixed case, an empty file and a missing match. New inputs are shared across columns. Repeating the exam uses the same cases. Later teaching after looking at the errors is exploratory.
- **Record**. After the first accepted example, the lab writes `runs/run-001/progress.tsv` and `model.txt` or a fresh numbered folder on later runs. Each exam creates an `exam-NN.tsv` in that folder. The files contain aggregate scores and the symbolic rule. Typed examples and edited file contents stay in memory. To recreate the lesson, paste the examples again.

## Explore without giving away an answer

| Command | Effect |
|---|---|
| `files` and `cat market.txt` | See the available filenames and numbered lines. |
| `grep apple market.txt` | Predict a result with the current leading program. |
| `trace grep -i apple market.txt` | Inspect the chosen operands, comparisons, selected rows and output. |
| `votes grep -v apple market.txt` | Count the programs predicting each answer. Counts are sensitive to how many ways a behavior can be expressed. |
| `ask` | Compare a small pool of plain and single-option requests. Suggest a question that separates many pairs of surviving programs. You supply any answer. |
| `write scratch.txt "A\na\nB\n"` | Create or replace a virtual file for new trials. Earlier examples keep their snapshots. |
| `?` | Show help. |

Quote phrases with spaces. Options precede both operands. Use `--` before an operand beginning with a dash. Answers are JSON lists of exact output lines or a nonnegative integer. The lab compares stdout, so `2` and `["2"]` have identical meanings. Use `[]` for no output and `[""]` for one blank line. Contradictions leave the current candidates intact.

## What is supplied

The lab tokenizes commands, splits bundled short flags, ignores flag order and supplies two positional strings and the virtual files. It accepts three option symbols. The word `grep` identifies the exercise and has no role in the scoring of hypotheses.

The symbolic learner chooses the source operand, the comparison operand and four operations. Each of the four can be constant or switch to another value in the presence of one of the three symbols. The same symbol can affect several operations. The program can also ignore a symbol.

| Operation | Choices |
|---|---|
| Comparison keys | Raw, strip whitespace, lowercase, or both. Original lines remain available for output. |
| Test | Equality, prefix, suffix, whitespace-delimited word, substring, reverse substring, always true. |
| Selection | Keep or reject matching rows. |
| Output | Rows, first, last, sort, reverse, unique, line count or byte count. |

The two argument roles have two choices each. A slot with k values has k + 3k(k−1) possibilities. This gives 4 × 40 × 133 × 8 × 176 = **29,962,240** programs. [learner.py](learner.py) stores exact bit masks over this product. Programs with identical active operations share execution. Each example intersects the live set with programs predicting its stdout. The leader minimizes the number of conditional choices, then uses a fixed tie order. There is no gradient training.

The strong assumption is that conditionals on different stages can be combined directly. There is no operation that activates only when two particular flags occur together. This experiment tests identification and reuse within that model. It does not establish that the learner can invent the stages, parse command lines itself, or handle arbitrary interactions.

The scope is ASCII fixed strings, one file, and output lines ending in newline. The score excludes status codes and diagnostics. The interpreter treats a missing input file as a failed program. It never submits typed commands to a shell. [judge.py](judge.py) uses a fixed local executable with its own cases and passes text on stdin. The [answer file](lesson.txt) is separate from both the learner and the exam. Run `python3 -B test_lab.py -v` to check the answer key and mechanics without teaching the learner the lesson.
