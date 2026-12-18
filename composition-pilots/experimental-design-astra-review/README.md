# What one answer resolved

**The saved result holds.** Selecting a question by return type solved all 208 interpretations in 48 blocks. The choice of program mattered. In 88 cases, at least one program that failed verification gave the same answer as a passing program. The published rule takes the first match. It chose correctly in all 88.

## 1. Test the decision after the answer

I kept every saved question, candidate program and answer fixed. I changed only the rule for choosing a matching program. The table uses the original 24 checks. The uniform column gives the exact expected score if all matching programs have equal probability, rounded to two decimals.

| Family | First match | Last match | Uniform | Both passing and failing programs match |
|---|---:|---:|---:|---:|
| Lists | 80/80 | 80 | 80.00 | 0 |
| Counts | 64/64 | 56 | 58.77 | 24 |
| Single names | 64/64 | 0 | 28.03 | 64 |
| Total | 208/208 | 136 | 166.80 | 88 |

Even the shortest matching programs tie across passing and failing solutions for all 64 single names. Length here counts saved instructions. The reversal is a sensitivity test. The first-match rule was specified in advance and deserves credit. The question distinguished all intended meanings within each block. It did not identify a unique correct program.

**A small test of a new meaning.** I changed the single-name family from last to first in path order. The four interpretations were first file, first suffix match, lowercase first file and trimmed first file. I reused the first fresh block's six demonstrations, two witnesses, current directory and original argument order. I reran the beam and terminal expansion. All four interpretations had valid programs among the 63 fits.

The original 24 test trees gave only two distinct sequences of answers for these new tasks. I added a directory that sorts first and a mixed-case filename with leading space to every other test tree. I varied the suffix. This gave four distinct sequences. I fixed all questions before grading them. The script numbers below start at zero in the 16 training records.

| Question | Predicted pairs separated | Distinct reference answers | Correct programs selected |
|---|---:|---:|---:|
| Saved string script 8 | 70 | 3 | 3/4 |
| Highest disagreement on this block, script 15 | 93 | 4 | 1/4 |
| Best after seeing scores, script 4 | 71 | 4 | 4/4 |

Script 15 let the first directory entry and first recursive file give the same name. The earlier program `f2 first` beat `f7 map(base) first`. The lowercase and trim variants made the same error. This is one exploratory block with a modified verifier. Script 4 is a diagnostic upper bound. Selecting it after grading would use hidden answers.

**Recommended experiment.** Learn to predict how often the first matching program will pass. On development blocks only, try each of the 16 stored string scripts and record the fraction of the four meanings solved. Fit a small regression using the disagreement score, the size of each answer group, and whether early programs in a group disagree on the two unlabeled witnesses. These labels add supervision to the original method.

- Give the control the same training outcomes and model size, with only disagreement and script length as predictors. Also report the raw maximum-disagreement rule and frozen script 8. Use the same program order, beam, expansion, scripts, predictions, and one answer per meaning. Charge both learned methods for all 16 proposals. Report the cheaper frozen script separately.
- Fit on last-name blocks and separate development draws of first-name tasks. Freeze the code and check generators. Test eight unused seeds, both scopes and argument orders, with first and last tasks paired. This gives 32 blocks per family. Require four distinct verification sequences per block before the run. Count missing fits as failures.
- Advance only if the new rule solves at least four more whole first-name blocks than the strongest control, improves on at least six of eight seeds, and loses no whole last-name blocks. This is a practical threshold for a pilot. A later test needs an unseen family with the same return type.

## 2. Check the controls and cost

The two protocols describe different tests. In the first, one list script transferred to **80/80 lists, 40/64 counts and 16/64 names**. The later experiment used training data from each family. The same four fresh seeds recur across families, scopes and argument orders. Counts and single names use identical input generators. Treat the outcomes as paired by seed. Each interpretation gets its own hypothetical answer to the same question.

| Fresh method | Passed | Whole blocks | Distinct answers summed over blocks | Question VM operations |
|---|---:|---:|---:|---:|
| First fit | 32 | 0 | — | — |
| Original 12 candidates | 128 | 0 | 138 | 603,624 |
| Fixed diverse tree | 160 | 16 | 176 | 68,092 |
| New list script for all | 144 | 16 | 144 | 174,825 |
| Script by type | 208 | 48 | 208 | 190,832 |

- The fixed tree ties on lists. Random parents in the first test still use disagreement for the final choice. Grouping scored 72/63/23 across the three families versus 75/63/29 without grouping. The retrospective random scripts match length but omit training selection. To isolate the value of guided generation, give random parents the same 96 proposals, 16-by-16 training replay, selection rule and one deployed script per type.
- Fresh beam proposals total 409,128, including 15,912 through first fits and 8,192 more per block. Before the 890 terminal trials, 176/208 meanings had a verified fit, including only 32/64 names. The original diagnostic used 856 trials. The additional search is shared by the fresh query methods.
- The three training runs used 4,608 proposed trees, 20,736 edit steps and 768 cross-replays. The proposal and cross-replay counters record 8,488,806 and 1,583,208 VM operations. The latter omits directory discovery in `credit`. The fresh 190,832 includes directory discovery for saved scripts. These are partial costs. Copying, Python edits, search and verification are outside that fresh question counter. No end-to-end saving follows.

## 3. Reproduce the review

From this directory run `python3 -B check.py` with the original sibling directories available. The check writes only [evidence.json](evidence.json) here and temporary fixtures elsewhere. It imports the stress fixture without calling the CSV writer. No installation is required in the reviewed environment.

I checked the two manifests against their 20 listed hashes. Only the entry for `confirm_edits.py` differs between the earlier and final follow-up manifests. This checks file consistency. It cannot establish when choices were frozen. I recomputed the training winners from saved point matrices, selections from predictions, and scores from saved valid indices. All 1,040 CSV decisions agree. Of 672 reported passes across methods, none lost a check in the saved extra replay. The extra trees are shared across blocks for each argument order.

I regenerated the first count and first single-name questions from the stored programs. I checked every matching program on 24 original trees and each winner on 24 extra trees. All eight winners passed both sets. The six count demonstrations and edited answers agree with the report. **One correction** applies to the row for eight immediate files. The selected program is `f2 filter(resolve file) count`. The report prints `dir` in place of `file`.

This was a light replay. I did not regenerate the full searches, training matrices, blind runs or all stress trees. The only new beam search was the first-name pilot. See [check.py](check.py) for the exact procedure and [the source report](../experimental-design/README.md) for the original claims.
