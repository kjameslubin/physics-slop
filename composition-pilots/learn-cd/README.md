# Does learning `ls` help a learner acquire `cd`?

**A little, when examples are scarce.** With four examples, a strong scratch learner predicted 89.40% of single-name decisions correctly. Reusing tests from the learned `ls` raised this to 93.10%. With 16 examples both scored 100%. Calling the whole listing introduced new errors.

The experiment used a symbolic program learner. The effect of prior learning was to change which program it tried first. The correct test was available to every learner.

## One session as the only lesson

In a follow-up, each learner saw the same 35 commands and the effects of each command in a real `zsh` session. It could use six of those moves to reject simple mistakes early. There were no separate training examples for file types. The learner had to find a complete program consistent with the session.

| Search order | Mean exact steps | Median tests tried for entry | Median fit time |
|---|---:|---:|---:|
| Basic scratch | 83.75% | 42.5 | 0.73 ms |
| Try the whole learned `ls` first | 80.23% | 8 | 0.81 ms |
| Try tests from `ls` first | 100% | 7 | 0.68 ms |
| Strong scratch | 100% | 5 | 0.76 ms |
| Strong scratch plus tests from `ls` | 100% | 3.5 | 0.78 ms |

Each score averages 100 search orders on the same 5,040 test commands. An exact step requires the success flag, logical path, previous path and physical path to match the shell. Each learner continues from its own predicted state. A single error can affect later steps. There were 288 sessions on 48 fresh temporary trees, with shared command patterns. The 100 runs vary the order of tied choices. They do not supply 100 independent sets of trees.

The basic learner could explain this session with rules as specific as “the target name is different from plain.” In 13 of the 100 basic scratch runs, the learner memorized the inode number of a single file. When we recreated the training tree, those 13 programs failed on `plain/..` because the inode changed. The other 587 programs across all six methods still matched the training session. All reported test scores reproduced on fresh snapshots.

In 51 of 100 runs, the whole-command learner chose the equivalent of `ls -p`. That output hides entries whose names start with a dot. The other 49 runs chose `ls -ap`. Neither version preserves record boundaries when a name contains a newline.

The strong scratch control and this session-only experiment were added after the first comparison. Strong scratch prefers fields with few distinct values, then positive tests, then equality. This general rule makes the file type field easy to find in these trees. With this control the small reduction in tests did not produce a measurable end-to-end speed advantage.

[Session-only fit](joint.py) · [Programs](joint-programs.json) · [Results](joint-scores.json)

## What transferred

The frozen [ls program](../learn-ls/model.json) had already learned to append a slash when field 2 equals 16384. This is the directory type code. We extracted all its filter and affix conditions, including the leading-dot test. The learner could invert a test and choose whether to follow a link first. In every full fit with those tests it chose the following rule.

```text
can_enter(entry) = exists(target(entry)) and field(target(entry), 2) == 16384
```

The learner kept the logical path through a link. It learned to copy the old current directory to the previous directory on success, and to keep both on failure. It selected the home directory for a missing operand and the previous directory for a dash.

For example, in the [demo](demo.py), `portal` is a link to `/storage0/node0`. Paths below are relative to the test root.

| Command | Success | Current directory | Previous directory |
|---|---|---|---|
| `cd portal` | yes | `/base0/portal` | `/base0` |
| `cd ..` | yes | `/base0` | `/base0/portal` |
| `cd missing/..` | no | `/base0` | `/base0/portal` |
| `cd -` | yes | `/base0/portal` | `/base0` |

## How much do early examples help?

In the original experiment each learner first saw up to 27 single-name examples. We measured whether it could predict success on 960 separate name probes, including 240 stress probes. The learners saw no path lessons during this part. The table averages 100 paired shuffles of the same examples and search ties.

| Search order | 2 examples | 4 | 8 | 16 | 27 |
|---|---:|---:|---:|---:|---:|
| Basic scratch | 64.17% | 73.41% | 90.79% | 96.54% | 97.25% |
| Whole `ls` | 71.78% | 80.72% | 87.07% | 89.59% | 90.00% |
| Tests from `ls` | 78.82% | 91.48% | 98.95% | 100% | 100% |
| Prefer fields with few values | 75.65% | 87.20% | 94.35% | 96.80% | 97.25% |
| Tests from the earlier, incorrect `ls` | 70.46% | 77.64% | 88.88% | 96.04% | 97.25% |
| Strong scratch | 76.15% | 89.40% | 98.55% | 100% | 100% |
| Strong scratch plus tests from `ls` | 83.15% | 93.10% | 98.95% | 100% | 100% |

After four labels, the strong scratch learner chose the exact directory rule with link resolution in 61 of 100 runs. With prior tests it chose that rule in 68. Even on the 720 ordinary probes alone, accuracy rose from 88.13% to 92.40%.

## Full fit with 27 name examples and 35 path commands

Every method matched all 4,368 steps outside the two stress groups. The stress cases were chosen deliberately. These frequencies do not estimate typical shell use.

| Method | Ordinary, links, state and mixed | Named pipe | Newline names | Overall |
|---|---:|---:|---:|---:|
| Basic scratch | 4,368 | 156 / 288 | 384 / 384 | 97.38% |
| Whole `ls` | 4,368 | 288 / 288 | 0 / 384 | 92.38% |
| Tests from `ls` | 4,368 | 288 / 288 | 384 / 384 | 100% |
| Strong scratch, with or without prior tests | 4,368 | 288 / 288 | 384 / 384 | 100% |

In 55 of 100 runs, basic scratch accepted a resolved entry if it existed and did not look like a regular file. This also admits a named pipe. We added that challenge after observing the shortcut in a pretest. The listing learner split a directory name at its embedded newline. That changed the shell state for later steps. Giving all learners one pipe and one newline example during training brought every method to 100%. The listing learner switched to a field test.

Median candidate counts for the entry test were 95 for basic scratch, 10 with whole listings and 7 with prior tests. Each still tried 144 choices across the other parts of the program. On these snapshots the whole listing took about 37 ms per 5,040 commands without caching and 10 ms with caching. Direct tests took about 9 ms. These are local simulation times. Fit times exclude the original training of `ls`, candidate library construction, filesystem snapshots and shell observations.

[Plan](protocol.md) · [Original fits](frozen.json) · [Two extra examples](supplement.json) · [Scores](scores.json) · [Stronger control](control.py) · [Control fits](control-frozen.json) · [Control scores](control-scores.json)

## Boundaries and reproduction

The [learner](learner.py) gets an unfiltered directory snapshot, an index by name, link endpoints, path components, a loop over them and a limited set of possible register updates. Five fields encode name, size, type, byte length and inode. The search tries two existence checks, then selects the first consistent program. The main training tree yielded 516 generic predicates. The whole-command variant also tries line membership with or without a slash in the learned listing, with optional hidden entries and optional directory markers. We supplied this interface. Sorting does not affect membership. The older [incorrect ls](../learn-ls/independent.json) used size 64 as its test.

The [teacher](world.py) uses `/bin/zsh -f` on disposable trees. It enters the starting directory from the previous directory and checks both before each session. The first two scoring attempts initialized the previous directory incorrectly. Setting the environment or assigning `OLDPWD` did not establish the required internal state for `cd -`. We fixed the setup, verified the training predictions, and rescored the saved programs without fitting them again. The invalid scores are isolated in `diagnostics/`.

The learner predicts state on a snapshot. It cannot call the shell, `chdir`, `isdir` or a system path resolver. The snapshot supplies single-link targets, including missing targets. It does not model permissions, link loops, changes during execution, search paths, expansion, diagnostics, stack indexing or arbitrary options. This experiment tests reuse in a restricted grammar. It does not measure the cost of inventing that grammar or learning the filesystem interface.

Run from this directory with Python 3.10 or later, a C compiler, local zsh and the adjacent `learn-ls` files. The demo leaves the calling shell unchanged.

```sh
python3 -B demo.py
```

The following commands regenerate the named results. The first only scores the original saved fits. The other commands repeat the corresponding searches and replace their result files. Filesystem metadata, timing and the order of tied choices can vary.

```sh
python3 -B rescore.py
python3 -B trials.py
python3 -B control.py
python3 -B joint.py
```
