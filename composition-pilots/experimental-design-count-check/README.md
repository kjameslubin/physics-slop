# What an answer of 10 tells us

**Both checks passed.** The saved edits separated four intended meanings of “count.” Among 107 candidate programs, 30 still predicted 10. The answer identified one meaning from the four. Search order selected a program from the 30.

## Run both cases from this directory

```sh
python3 -B run.py
```

Use `--case edited` or `--case original` to display one case. Both checks still run. [Evidence](evidence.json) includes the directory listings, the frozen edit instructions and the first and last matches. [The script](run.py) runs locally and uses disposable trees. The values in [expected.json](expected.json) are fixed before execution.

| Case | Values | Immediate entries | Immediate files | Recursive files | Recursive files ending in `.txt` |
|---|---|---:|---:|---:|---:|
| GOOD, eight edits | Expected | 11 | 8 | **10** | 5 |
| GOOD, eight edits | Observed | 11 | 8 | **10** | 5 |
| BAD, no edits | Expected | 7 | 7 | 7 | 7 |
| BAD, no edits | Observed | 7 | 7 | 7 | 7 |

The only change between the two copies is whether the saved eight edits execute. The script uses demonstration zero from the first [fresh count block](../experimental-design/fresh-counts.json), seed 9532742, current directory, original argument order. It generates the starting fixture once, identifies the directory from the candidate reads and copies the tree for each case. The check counts files independently with `os.scandir` and `os.walk`. Suffix matching is case sensitive. The script separately runs all saved candidates in the original virtual machine.

**GOOD.** One file moves into a folder. Three names change by punctuation, case or whitespace. A copy of the moved file goes in another folder. Two new files and one empty folder bring the top level to eight files and three folders. Two files lie below the top level. Only five filenames still end in `.txt`. For an answer of 10, the first matching program is `f7 count`, which counts files recursively. Another matching program is `f7 count minus1 plus1`.

**BAD.** All seven original entries are ordinary files with the selected suffix. All 107 programs predict 7. The first fit is `f8 count`, which counts only matching files recursively. It would predict 5 on the edited copy. With just the original answer the learner has no evidence for choosing it over `f7 count`.

**Test of the check.** Each run makes a disposable copy of the expected values. It changes only the edited recursive count from 10 to 11 and repeats both replays. The child exited with code 3, with exactly one difference, expected 11 and observed 10. The runner checks the exit code and the full result. A missing dependency, timeout or unrelated execution error gives `NOT RUN`. The two real cases must both match.

## Independent reviews

### Astra, verbatim

I confirmed all 208 saved successes and replayed two blocks where all eight selected programs passed 48 checks each.

In 88 cases, a failing program gave the same answer as a passing one, and taking the last match instead of the first cut the score to 136.

Train the learner to predict which question will lead to a correct first match, then compare it with disagreement scoring on new tasks using the same questions and one answer.

[Independent report](../experimental-design-astra-review/README.md) · [Rerunnable check](../experimental-design-astra-review/check.py) · [Independent results](../experimental-design-astra-review/evidence.json)

I reproduced Astra's saved evidence in a disposable directory. Its check reconciles 1,040 decisions across five methods. It replays two blocks, with 48 checks per selected program. The saved example has one transcription error. For eight immediate files, the actual selected code is `f2 filter(resolve file) count`. The [source report](../experimental-design/README.md) says `dir`. Entry 24 in the first count block contains `file`. The frozen files are unchanged.

### Neon, pending

The existing independent session recorded a check of both lock files. At handoff the last recorded command had no result and no standalone report or summary was available. No replacement or duplicate review was started. Keep the sessions separate. The two-review closeout is pending.

## Assessment

**Strongest claim.** On fresh draws from three familiar, deliberately ambiguous families, the saved question per output type plus the original first-match rule selected passing programs for all 208 interpretations across 48 blocks. The fixed diverse question selected 160. Each interpretation receives its own reference answer. The demonstration sets and candidate lists are shared within blocks.

**Main limitation.** The question and the ranking rule act together. In 88 of 208 cases, both passing and failing programs gave the observed answer. Reversing the tie-break gives 136 passes. The 30 programs that predict 10 in the illustration need not represent 30 distinct behaviors. The illustration proves neither a unique program nor transfer to another family. Each output type points to exactly one family here. The full searches cost 409,128 proposals, compared with 15,912 through the first fits, plus 890 terminal trials. No net saving follows.

**One follow-up.** Predict whether the earliest remaining program will pass after a possible answer. Compare that policy to a disagreement-only scorer with equal training supervision, candidate scripts, program order and one reference answer. Freeze both before testing on new first-name and last-name blocks. Measure whole blocks solved and total proposal cost. Use the controls and advance criteria in Astra's report. No new training or tuning ran in this review.
