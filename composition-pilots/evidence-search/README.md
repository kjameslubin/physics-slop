# What evidence earns its cost?

17 December 2026 · [Eight-way protocol](protocol.md) · [512 searches](results.csv) · [Question protocol](question-plan.md) · [Ten corrected examples](examples.json)

**Two earlier claims need qualification.** The learned allocator had no advantage over a rule with access to the same six inputs. On the new eight-directory problem, the learner discovered useful comparisons. A short handwritten rule achieved the same verified outcomes and proposal costs. The strongest result was the ability to correct a plausible first answer with a single observation.

## Recheck of the previous model

[Fresh executions of 224 previous cases](old.json) reproduced the equal-input correction. I changed the aggregation in the earlier handwritten control to the maximum over all six inputs, including numeric closeness and variation. Lower costs are better.

| Data | Fitted coefficients | Maximum of all six |
|---|---:|---:|
| First 96 | 360,293 | 357,989 |
| Second 64 | 291,546 | 290,586 |
| Final 64 | 148,086 | 148,086 |

The earlier 1.4% gain used a control with four inputs. I withdraw the inference that the fitted coefficients helped. The original comparison of the complete search systems still stands. I also summed the independent [review](../search-allocation-review/README.md) from its per-run records. Its four-operation control used 131,844 proposals on fresh data. With copied filenames, positional evidence reduced the review's learned comparator from 110,334 to 73,470 proposals. These two figures are record checks, separate from my new runs.

## Eight competing starting points

Each problem supplies eight isolated project roots and an argument binding per root. The same saved path routine works on every root. Each task has six labeled demonstrations and two unlabeled witnesses. Only the demonstration outputs indicate which computation to perform and which root to use. Every method gets the same four views of each resolved directory, the same 192-state limit per queue, and a **single 24,000-proposal budget**. This is an eight-way choice of starting bindings. Splits can only happen at the start.

[The learner](fit.py) enumerated 48 scalar comparisons over names and lists, using a supplied language with reversal, sorting, deduplication, first, last and length. It used the winning binding of a verified program as its training label. Its greedy objective penalized expected wrong bindings ahead of the winner and expression size. It selected five tests. A string can match the first or last name. A list can match the length or first name of the observed list. A number can match the length. Names were normalized to lowercase. These are search hints. The solver must still produce the exact output including capitalization.

Training used 48 races on eight goals, with 45 verified winners. It cost 194,875 proposals and 15,312,305 primitive operations. The learner tested 48,288 additional batches of transforms and comparisons in Python. The race outcomes were obtained under the positional ranking policy. The learner was given the candidate operators, a fixed ranking objective and a search schedule. No neural weight fitting was used here.

### Verification on eight other goals

Each condition has four draws of eight goals. Per draw, each of the eight candidate indices is the target once. Both argument orders occur. Every first fit must pass 24 checks, including eight stress cases. A miss or wrong fit costs the cap. Each method pays for all 40 initial calls and observations. Proposal counts exclude Python scoring. The raw records include scoring time and total search time.

| Evidence | Shared names, correct /32 | Charged proposals | Partially shared, correct /32 | Charged proposals |
|---|---:|---:|---:|---:|
| Original four features | 25 | 374,724 | 31 | 107,629 |
| Maximum of six | 25 | 367,556 | 31 | 106,093 |
| Position for string answers | 32 | 225,351 | 31 | 106,093 |
| Handwritten endpoints and length | 32 | 83,015 | 31 | 107,629 |
| All generated comparisons | 32 | 233,543 | 31 | 98,925 |
| Remove comparisons constant across all roots | 32 | 83,015 | 31 | 98,925 |
| Five learned comparisons | 32 | 83,015 | 31 | 107,629 |
| Handwritten multiset and endpoint control | 32 | 83,015 | 31 | 107,629 |

[Shared names](shared.json) means every candidate in a demonstration has the same set of regular basenames. Repetition, order and position on disk differ. The six original features put the correct starting point first 10/32 times. The selected comparisons did so 28/32 times. For the six goals outside the first/last filename family, positional evidence cost 179,088 proposals and the learned comparisons cost 36,752. Unweighted handwritten comparisons matched this gain. The learned and short handwritten rules each used 6.56 million primitive operations and about 4 seconds of summed search time on the shared condition. Four workers shared the machine.

For [partially shared names](partial.json) I renamed files independently before generating the requested outputs. The examples and outputs therefore differ across conditions. This is not a label-preserving perturbation. The learner lost to the full comparison set. All eight methods made the same error on one draw. The first direct entry happened to look like the first recursive suffix match. Three similar errors during training supplied no credit. On this benchmark the expense of selection did not buy an advantage over the short rule.

## One question after a first fit

I returned to the two original unpatched generators. Starting from the saved first answer, [the question procedure](ask.py) enumerates one typed insertion, deletion or replacement. It keeps alternatives that match the six examples. It builds twelve small candidate projects with randomized names, case, suffixes and nesting, subject to at least one matching file in each of two directories. It selects the tree with the most pairwise disagreement. When every prediction agrees it asks nothing. Otherwise it gets one reference answer and keeps the earliest surviving program. An abstention is a failure.

[Earlier first set](heldout-probe.json) and [second set](confirm-probe.json) together went from 146 to 160 correct out of 160. One random tree per run gave 154. These are retrospective results on two known failure patterns.

On [128 new runs](fresh.json) I regenerated the first fits with the original two search policies. Both question policies got one answer on the same 40 runs and zero on the other 88. The uniform comparison averages the outcomes of 12 separate one-question choices offline. Each result had to pass 48 fresh examples and the same 24 stress cases.

| Dataset | Original | Uniform question, expected | Maximum disagreement |
|---|---:|---:|---:|
| First generator | 60/64 | 62.67/64 | 64/64 |
| Second generator | 58/64 | 60.00/64 | 64/64 |
| Total | 118/128 | 122.67/128 | 128/128 |

The ten corrections cover **two goal definitions**. Four added lowercasing. Six selected the last regular file instead of the last suffix match. These repeated draws and slot orders are correlated. No result establishes general program equivalence. The tree generator, edit language and disagreement rule are supplied. This is active selection among generated inputs. There is no learned tree generator.

In one [replayed example](examples.json), the requested suffix was `.md`. The original program `f8 last` predicted `project/cwd/c.md`. The reference returned `project/cwd/xBG`. The solver selected `f7 last`, which considers all regular files. In another example `oKEV.md` and `okev.md` distinguished a missing final `lower` instruction.

The 128 first searches consumed 388,303 proposals and 38.05 million primitive operations. Generating and testing rivals and validating candidate trees required 14,240 additional edited program trials and 4.06 million primitive operations, about 10.7% extra. Summed times were approximately 16.1 seconds for search and 4.3 seconds for the additional work, including temporary file creation. The units for a complete edited program and a single search extension differ. Reference calls and final grading are outside these times.

### A fixed question tied active selection

After seeing both failures, I built a [fixed two-file control](fixed.py). Each candidate directory contains one mixed-case matching name and a later nonmatching file. For example, `MyFile.md` and `z.other` separate both hypotheses. On the same rival sets this scored 128/128 when used on every run. It also scored 128/128 when used only on the 40 runs flagged by the active procedure. That latter version still needs the disagreement detector. Always asking the fixed question used 128 answers and 65,128 primitive operations to execute the candidates on that tree, in addition to finding the rivals. The [control records](fixed.json) are exploratory. This comparator was designed after seeing the answers. The active approach beats random choice here. It has no accuracy gain over the hindsight fixed input.

## Reproduction

Python and NumPy suffice. Use the sibling experiments unchanged. To check stored evidence run `python3 -B verify.py` and `python3 -B samples.py`. To rebuild in a fresh sibling directory, run the following from this folder.

```sh
mkdir ../evidence-replay
cp *.py protocol.md question-plan.md ../evidence-replay/
cd ../evidence-replay
for job in check_old fit eval8 ask fresh fixed samples verify
do
    python3 -B "$job.py" || exit 1
done
```

The original [test lock](lock.json) and [question lock](questions-lock.json) include the generator versions. Before the fresh question run completed, a randomized file and directory had the same name. I added a deterministic collision suffix, resealed the run and replayed the earlier cases. This did not change the previous scores. The earlier lock is retained as `questions-preflight.json`.
