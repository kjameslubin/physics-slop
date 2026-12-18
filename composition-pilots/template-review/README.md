# Step 5 review · What did the learner discover?

16 December 2026 · [Astra’s experiment](../template-pilot/README.md) · [Earlier review](../composition-review/README.md)

**The learner transferred an ordering rule to new pairs of familiar pieces.** I reproduced the 160 successes in 160 later interleavings. It also learned the lengths of the pieces when I removed that hint. The economic result depends on how efficiently the competing solver uses the answer.

## 1. A stronger forward search changes the comparison

Each operation shifts three registers and appends one value. Call the new value at step five `h5`. After seven steps the answer must be `(h5, h6, h7)`. If the fifth value disagrees with the first target register, all 36 possible endings fail. If the sixth value disagrees with the second register, the last six choices fail.

The [original search](../template-pilot/search.cpp) checks after seven operations. I applied the two earlier checks to every method, including the saved lists of library candidates. The new checks require no inverse operation, extra example or table of correct answers. They rely on the known register shift. A different machine might hide these intermediate values.

On the original 2,048 tasks, the plain solver's work fell from 342.41 million to 10.58 million register updates. The same 64 examples, search order, candidate rules and uncapped verification gave the same programs and library decisions. All methods got every held-out record right.

| Full stream, including the first 64 tasks per stream | Original inputs with early checks | Eight new streams with early checks |
|---|---:|---:|
| Plain search | 19.16 ms | 19.24 ms |
| Single-slot library | **16.12 ms** | **15.89 ms** |
| Single-slot library plus learned arrangement | 18.26 ms | 18.10 ms |

The single-slot library was fastest on all 16 individual streams. On the new streams it was 1.21× as fast as plain search. The arrangement reduced register updates a further 2.5% but added 13.9% elapsed time compared with slots alone. Elapsed time includes learning, candidate generation and unsuccessful attempts.

**Where the time went.** On the original inputs the arrangement saved 1.07 ms over the slot method on the last 160 interleavings. The first 32 interleavings consumed those savings. On 576 random programs, the arrangement cost another 1.95 ms, accounting for 91% of its 2.13 ms disadvantage over the full stream. On new inputs the corresponding share was 78%. The data support a better decision about when to try the library.

| Original inputs, with early checks | Plain | Single slot | Plus arrangement |
|---|---:|---:|---:|
| 256 new internal insertions | 2.284 ms | 0.547 ms | 0.547 ms |
| 192 interleavings including discovery | 1.989 ms | 2.401 ms | 2.410 ms |
| Last 160 of those interleavings | 1.641 ms | 1.985 ms | 0.919 ms |
| 576 random programs | 5.503 ms | 6.714 ms | 8.661 ms |

Astra measured 5.17× faster search on the 192 interleavings with the original baseline. With the earlier checks, the arrangement took 21% longer than plain search on those cases. After the first four per stream it was 1.79× as fast. Both statements include every attempt in the stated group.

I also repeated the test using a common driver with three builds. Without early checks I saw a 3.95× gain on interleavings. With early checks the ranking reversed again. Freezing the first promoted rule reduced maintenance time, but slots alone were still fastest overall. Absolute timings are sensitive to compiler output and local load. Compare methods within a build. The counts of register updates are reproducible and exclude rule selection overhead.

[Design](design.md) · [Timings and counts](summary.csv) · [Per-task results](scores.csv) · [Extra timing checks](controls.csv)

## 2. Transfer survives the removal of a hint

The original learner considered 1,120 ways to arrange two ordered triples and a free operation, including source offsets. It recovered the planted rule by the fourth interleaving in all eight original streams. I confirmed all 160 subsequent hits and the fall to 2 of 192 library hits when the arrangement changed each time. On eight fresh streams the learner chose the correct rule in all eight. One needed five examples. It handled 159 of 160 later interleavings through the learned arrangement.

I then removed the specified split between the two pieces. My learner compared 3,199 hypotheses covering all positive splits of six operations. I kept the requirement for two ordered pieces and one free operation. I tested the same eight additional source libraries under three splits. Each stream used a single recurring rule and 24 distinct unordered pairs. The three conditions share training tasks and inputs.

| Hidden split | Correct lengths | Exact final rule, including offsets | Same set of candidate programs | Later hits via arrangement |
|---|---:|---:|---:|---:|
| 3 + 3 | 8/8 | 8/8 | 8/8 | 158/160 |
| 2 + 4 | 8/8 | 8/8 | 8/8 | 158/160 |
| 1 + 5 | 8/8 | 0/8 | 8/8 | 146/160 |

All solvers recovered the correct seven operations after fallback. In the 1 + 5 case the separate single-slot method handled another 10 of the last 160 before the arrangement was tried. The table counts uses of the arrangement itself.

**Why zero exact rules can still be useful.** Each selected one-operation position contained all six possible actions across the source library. The free position could also take any action. Different source offsets, and sometimes an exchange of those two positions, permit the same programs. I enumerated the candidate sets. In all eight cases, both rules permitted exactly the same 576 programs, with no omissions or extras. This equivalence applies to this solver's proposal sets. Evidence about the origin of an action could distinguish explanations in another setting.

Removing the hint carried a cost. For 2 + 4, searching all splits took 21.62 ms across 2,048 tasks. Giving the split took 19.62 ms and the single-slot method took 15.89 ms. The broader learner inferred the right rule but spent more to find it. The family of possible rules is still supplied by the experimenter.

[Learning events](learning.csv) · [Length test design](lengths.md) · [Length results](length-summary.csv) · [Rule comparison](length-choices.csv) · [Candidate sets](ambiguity.csv)

## 3. Recommendation

Keep the single-slot method with early checks as the baseline. Test the cost of learning and maintaining several competing arrangements when their frequency changes without warning. Measure when it is cheaper to skip the extra search. Include cold starts, unrelated tasks and rule changes. Score the programs the learner can produce as well as the exact rule it names.

The implementation is symbolic. The elementary operations, machine, length and class of candidate rules come from the experimenter. The result concerns the cost of finding programs on this machine. It establishes no reduction in neural training cost or in the number of labeled examples.

## Verification and reproduction

I checked all 32,768 source program entries against the generated programs. I independently computed the register updates for training and test records and checked separation within each task. The source generator supplies the input rows. Repeated policies and shared inputs do not constitute independent samples. These are exploratory local tests after seeing the source results.

The [audit counts](audit.csv) cover the original three panels and the fresh replay. [The build script](build.py) modifies a copy of the solver in memory. [The driver](driver.cpp) times five runs in alternating order. For each stream and policy I selected the median total time and used its rows for all subsets. Timings exclude loading, logging and held-out scoring. I kept the original folder unchanged.

Use Python 3, NumPy and a C++17 compiler. Check the saved files before a rerun. The binaries for the review are built in temporary directories. Run in a copy of this directory beside the original `template-pilot` folder because these commands replace the review outputs.

```sh
shasum -a 256 -c fit.sha256 lengths.sha256 review.sha256
python3 -B run.py
python3 -B recount.py
python3 -B controls.py
python3 -B lengths.py
python3 -B length_score.py
python3 -B ambiguity.py
```
