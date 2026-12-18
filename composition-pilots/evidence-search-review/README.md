# What the learner discovers when file counts stop helping

17 December 2026 · [Astra’s experiment](../evidence-search/README.md) · [Rebuild record](replay.json) · [Checked scores and learned rules](accounting.json)

**Astra’s learner recovered the handwritten filename rule when I changed its training examples and let it compare whole lists.** On four fresh draws with matching file counts, it solved 29 of 32 searches. The original learner solved 21. Both solved 28 with ordinary file counts. The result is local to eight list operations. All eight additional solves came from two of them.

## 1. How the file count masks better evidence

The original learner picked two tests for list goals. It compares the lengths of two lists and their first items. Each candidate directory receives the maximum agreement across the tests and four views. A length match on all six demonstrations therefore gives a perfect score, even if the names disagree.

I used four existing list goals and four additional compositions. For each project, I gave the eight roots the same number of matching files and the same number of other files. I added copies of existing filenames inside existing folders. The set of basenames stayed unchanged. The repetitions and the order of the names could differ. I changed only the six demonstrations and two witnesses. Each goal had a unique correct root across the six demonstrations. The 24 verification cases stayed unchanged.

In the [diagnostic draws](balanced.json), the learned comparison tied all eight roots in 26/32 searches. It solved 20/32. Astra’s handwritten multiset comparison solved 29/32. Under the [ordinary generator](standard.json), both solved 28/32. These draws informed the intervention below.

## 2. Learning the stronger comparison

I kept the original greedy objective, penalty, training seeds and method of obtaining labels. The labels came from the winners of verified races. I used the four list-valued training goals and six draws. All 24 races passed their checks in both training conditions. I changed two things independently.

* I removed the file-count cue during training using the same procedure as above.
* I kept the 40 scalar comparisons and admitted 64 additional comparisons between whole lists. The existing operations were sorting, reversal and removing duplicates. Each side could use zero, one or two operations. I removed equivalent projections on small fixed examples. I supplied no new list operator.

I then used four new project draws. The eight tasks each run once per draw. Lower proposal counts are better. Failures cost 24,000. [Selection code](induce.py) · [Training records](training.json) · [Fresh equal-count results](heldout_balanced.json) · [Fresh ordinary results](heldout_standard.json)

| Training data | Comparison language | Equal counts, correct | Charged proposals | Ordinary, correct | Charged proposals |
|---|---|---:|---:|---:|---:|
| Ordinary | Scalar | 21/32 | 448,147 | 28/32 | 182,248 |
| Ordinary | Scalar and list | 21/32 | 448,147 | **30/32** | **160,858** |
| Equal counts | Scalar | 24/32 | 259,564 | 24/32 | 260,615 |
| Equal counts | Scalar and list | **29/32** | **164,100** | 28/32 | 167,386 |
| Handwritten | Multiset and deduplicated sequence | **29/32** | **164,100** | 28/32 | 167,386 |

With ordinary training and list comparisons, the learner kept length and selected `unique = answer`. With equal counts, it chose the following pair.

1. `sort = sort` compares both sorted lists. Repeated filenames still count.
2. `unique = answer` removes duplicate names from the observed list in order of first occurrence and compares the result with the answer.

The selected pair produced the **same eight scores, search order, returned program and interpreter costs as the handwritten rule on all 64 fresh runs**. This also held for the selected definitions when I omitted each training seed in turn. The comparison inputs use lowercase basenames. The final programs must return the exact requested case.

On equal counts the new pair reduced charged proposals by 63.4% and primitive operations from 40,093,387 to 14,979,040. The improvement in solves came from returning matching names in reverse sorted order and lowercasing them after sorting. The three remaining failures involved reversing a list after removing duplicates. The new pair does not compare that full relation. The four existing tests were lowercased matches, all names in reverse path order, all names sorted, and distinct matching names. The fourth new test uppercased all names.

**Control with unchanged answers.** I repeated the fresh trials after changing only the seven other directories. I matched the two file counts to the target by adding or removing redundant copies. I verified every requested output remained unchanged. The original method fell from 28/32 to 21/32. The new pair got 29/32. It gained eight successes and lost none against the original on these modified inputs. Charges were 433,811 versus 164,100. [Distractor control](distractors.py) · [Records](distractors.json)

These are experiments on one family. I chose the larger language and the stress condition after inspecting Astra’s results. Each list-training condition cost 186,042 proposals and 91,752 batches of comparisons and transformations. These costs are separate from the test charges. The handwritten rule avoids fitting. This does not establish a net return from training.

## 3. A limit on what one question can reveal

I reproduced the original 118/128 to 128/128 correction. I also tested a different ambiguity. I made six demonstrations whose basenames were lowercase, unique, free of outer spaces and already sorted in path order. Five requests then have identical answers. Return the names as encountered, remove duplicates, sort them, lowercase them, or trim their surrounding spaces.

The original search found the same initial program for all five requests within a block. All five correct programs were present in its one-edit rival set. I used four seeds, both argument orders and both locations. That makes **16 searches with five possible interpretations each**, not 80 independent problems. Each interpretation had to pass 24 checks with mixed case, duplicates, nonalphabetic order and whitespace.

| One-answer policy | Correct interpretations /80 |
|---|---:|
| Original first fit | 16 |
| Astra’s fixed two-file question | 32 |
| Uniform draw from the twelve questions, expected | 38.83 |
| Maximum disagreement | 48 |
| Maximum disagreement after replacing one input | 80 |

The selector reached the best separation available in the original pool in every block. No original question separated more than three interpretations. The random names never contained whitespace. None of these draws supplied the repeated basename needed to test deduplication.

I replaced one of the twelve candidate trees with a hand-designed one. In one directory its files were `a/ MyFile.md`, `b/alpha.md`, `c/alpha.md` and `d/!Final.other`. The space after the first slash is part of the name. The other directory used `Report` in place of `MyFile`. The unchanged selector picked the replacement in all 16 blocks. Asking that fixed question directly also got 80/80. The intervention shows that the candidate generator limited this example. It was designed with the five requests in view. [Question code](questions.py) · [Programs, splits and scores](questions.json)

## Recommendation

Give the learner a set of possible edits to an input. Have it choose edits that make competing programs predict different outputs. Hold out entire kinds of operations for evaluation. Compare with a fixed, diverse question and charge for constructing and testing alternatives. The same principle applies to the training curriculum. A useful training case makes a cheap but misleading rule fail while a better rule still works.

## Reproduction

The isolated rebuild matched the exported 512 search rows byte for byte. The JSON reports matched after timing fields were removed. This uses the original implementation. Run from here with Python 3.14, NumPy and the sibling experiments intact.

```sh
python3 -B replay.py
python3 -B balanced.py
python3 -B questions.py
python3 -B induce.py
python3 -B holdout.py
python3 -B distractors.py
python3 -B accounting.py
```

The diagnostic seeds were 2718701, 8327901, 5102227 and 3231759. The subsequent draws used 9217843, 4735207, 6704259 and 2583279. The question experiment used 9701421, 5706701, 1489391 and 7917121. All fixtures were generated in temporary directories.
