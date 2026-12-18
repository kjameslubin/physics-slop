# A reusable experiment can distinguish programs

17 December 2026 · [Saved edits and training scores](typed.json) · [Individual answers](answers.csv) · [First protocol](protocol.md) · [Follow-up protocol](final-plan.md)

**The solver saved three small programs for constructing a question.** It used one for lists, one for counts and one for strings. On four new data draws, a single reference answer distinguished all 208 interpretations of 48 demonstration sets. The result concerns three deliberately ambiguous families of filesystem tasks. Each return type identifies one family here.

## A concrete count experiment

[First count block](fresh-counts.json), seed 9532742, current directory, configuration argument first. Six directory trees gave the same six outputs under four different programs. The outputs were 7, 7, 6, 5, 5, 7. Each tree had only regular files at the top level and every file matched the suffix.

The solver copied the first demo into a temporary directory. It ran an eight-step edit sequence selected earlier by predicted disagreement. It moved one file into a new folder, appended punctuation to a filename, changed letter case, copied a file into another folder, added a trailing space to a filename, created two files and made an empty directory.

| Meaning | Answer on the edited copy | Selected code |
|---|---:|---|
| All immediate entries | 11 | `f2 count` |
| Immediate regular files | 8 | `f2 filter(resolve dir) count` |
| All regular files recursively | 10 | `f7 count` |
| Matching regular files recursively | 5 | `f8 count` |

The edited copy has eight files and three folders at the top level. Two more files are in the folders. Five files end in `.txt`. If the reference returns 10, the solver keeps the first candidate that predicted 10. It gets one answer per intended meaning. The experiment scores all four possibilities separately, reusing the same candidate tree. They are correlated cases.

## How the experiment was learned

1. [Search](search.py) records every consistent program it encounters before merging computational states. A match no longer stops exploration. The beam retains 192 states and spends up to 8,192 additional proposals after its first fit. The first six outputs are labels, and two auxiliary trees have no labels. The programs themselves supply the directory to edit through their observed directory listings.
2. [Design](edits.py) starts from a copy of a demo. Each round it applies twelve supplied kinds of filesystem edit with sampled arguments. It retains a high-disagreement parent for the next round. It considers up to eight rounds, or 96 candidates per block. No query answer is available at this stage.
3. The scorer groups candidate programs that make identical predictions on the generated trees. Each group gets one vote. It counts pairs that predict different answers on a proposed tree. Two groups that agree on this finite bank can still differ elsewhere. Grouping affects scores only. Final selection keeps the earliest agreeing program in search order.
4. [Reuse](confirm_edits.py) takes the winning edit sequence from each training block and replays all 16 sequences on all 16 first demos of the same type. It saves the sequence that separates the most predicted pairs, with a preference for shorter sequences on ties. It receives programs and unlabeled input trees. It has no access to which interpretation is correct during this selection. On a new problem it uses just the return type to select a sequence and constructs one tree.

The learned objects are six edits for lists and eight each for integers and strings. This is discrete search and reuse. We supplied the action language, scoring function, cloning procedure, family design and the decision to keep one sequence per type.

## First frozen test and failure analysis

The original [two-edit failure](two-edit.json) reproduced. Its first fit passed 11/24 checks. The best old one-edit rival passed 20/24. Proposal 5,770 in the winning queue found `f15 f9 map(base) map(lower) first`, which passed 24/24. Adding one file named `!new0` made the old program predict that name. The reference returned `cap54.py`. That selected the valid program. The random-parent control found the same intervention. This test reuses the earlier winning root and its supplied argument binding.

The [review's ambiguity](../evidence-search-review/questions.py) was the starting point for training. One directory can imply path order, deduplication, sorting, lowercase conversion or trimming. With four edits, online search solved 59/80 interpretations. With eight it solved 72/80. We selected a reusable script from the latter training blocks.

| Method on fresh draws | [Lists /80](lists.json) | [Counts /64](counts.json) | [Single names /64](scalar.json) |
|---|---:|---:|---:|
| Original twelve question candidates | 48 | 50 | 30 |
| Reviewer's fixed diverse question | 80 | 32 | 32 |
| Random parents, same edit budget | 68 | 41 | 24 |
| Search without behavioral grouping | 75 | 63 | 29 |
| Search with behavioral grouping | 72 | 63 | 23 |
| Reuse the training list script once | **80** | 40 | 16 |

The list script transferred to new data of the same family. It transferred poorly across types. Behavioral grouping also had no consistent advantage. The fixed control was designed for lists. The later type-specific controls use the same supplied primitives as the original system.

The count generator separated all four intended outputs in all 16 blocks, yet solved only 63/64. In one block, both the direct file count and an unrelated recursive substring filter predicted nine. The filter appeared first. The scalar search contained correct programs for only 32/64 interpretations. Giving each fit one additional type-preserving instruction raised coverage to 64/64, with 856 extra trials. [Online search then got 43/64](scalar-follow.json).

## Fresh replication after that diagnosis

I subsequently trained a separate question per return type from those prior blocks. For strings I retained the additional beam expansion. I froze the resulting scripts and tested four unused seeds per family. A seed supplies two locations and both argument orders. That makes 16 blocks per family. Every interpretation must pass 24 checks. A separate post-lock replay required 24 more on a different layout, with different suffixes, nested paths, decoys, case changes, whitespace and repeats. No accepted answer lost a check in that replay.

| Method | [Lists /80](fresh-lists.json) | [Counts /64](fresh-counts.json) | [Names /64](fresh-scalar.json) | Total /208 |
|---|---:|---:|---:|---:|
| First fit | 16 | 16 | 0 | 32 |
| Original twelve candidate generator | 48 | 44 | 36 | 128 |
| Fixed diverse question | 80 | 32 | 48 | 160 |
| Reuse new list script for all | 80 | 40 | 24 | 144 |
| Reuse by output type | **80** | **64** | **64** | **208** |

[Blind retrospective check](blind.json). Sixteen unselected scripts with the corresponding lengths averaged 46.625, 41.5 and 13.5 correct interpretations. One blind list script also reached 80. The best blind count and single-name scripts scored 56 and 24. This is an additional diagnostic. The evaluation is on new inputs for familiar definitions. It does not establish that output type is generally sufficient or that the system learns to design arbitrary experiments.

## Cost and limits

The 48 fresh searches spent 409,128 beam proposals versus 15,912 up to the first fits. Single-name outputs required 890 more terminal trials. Thus the apparent one-question result depends on substantial search for alternatives. Training the three scripts used 4,608 proposed trees and 768 cross-replays, plus the earlier program search. Executing the saved questions and the programs to score them on the 48 new blocks used 190,832 VM primitive operations. That includes locating the directory from program behavior. Python edits and tree copying are outside the VM counter. There is no demonstrated net compute saving.

No personal files were used. All writes occurred in generated temporary sandboxes. I fixed an early case-only rename issue on case-insensitive filesystems before freezing the first evaluation. The pre-fix diagnostic is kept separately. A tuple/list interface mismatch interrupted the final replication. I converted the beam tuples to lists for terminal expansion, preserved the pre-fix lock, and reran every family without changing questions or seeds.

## Reproduction

With the existing sibling experiments, run `python3 -B verify.py` to check hashes, recalculate scores and replay the 1,040 answers across five methods. For a clean rebuild from this directory use a new sibling. The original files remain unchanged. All tasks use local Python and NumPy.

```sh
mkdir ../design-replay
cp *.py protocol.md final-plan.md ../design-replay/
cd ../design-replay
for job in diagnose discover deep transfer bank follow reuse confirm_edits verify blind
do
    python3 -B "$job.py" || exit 1
done
```
