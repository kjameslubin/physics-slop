# Independent review of Astra’s learned questions

17 December 2026 · [Original report](../learned-questions/README.md) · [Frozen protocol](../learned-questions/protocol.md) · [Reproduction](replay.json) · [Independent checks](audit.json)

**Keep solutions that survive new evidence. Test a wider variety of programs before investing more in the question selector.** The learned selector can expose bad answers. It did not consistently beat a control that received the same number of random edits. In nearly half of the original wrong fits, even the complete single-edit search space lacked a program that passed the original checks.

## What reproduced

I reran the prior searches, all 16 evolutionary histories and all 3,780 test searches in a temporary copy. All recorded choices, programs, work counts and outcomes matched. I reran the result, rival, example, reuse and stress analyses. I separately checked the 8,058 distinct task/input reference outputs using the amended Unix reference, recounted search work and verified scores against saved predictions. I checked the local freeze hashes and checked that the original files stayed unchanged. The replay uses the original solver. I did not compare elapsed times or independently date the freeze.

The primary screened comparison reproduced. The fixed example solved 62 attempts, active choice from the evolved bank 53 and active choice from the blindly edited bank 51. The two active methods differed on 18 outcomes. The evolved bank gained ten and lost eight. The primary baseline with primitives and the fixed example solved 71. The original work limit was 48,000 primitive applications per attempt. The denominator of 180 counts three draws of the same 60 definitions in ten groups.

## 1. What the rival generator could have found

I expanded every legal edit offered by Astra’s generator for each of the 74 incorrect first fits with screened calls. The permitted operation is one deletion, insertion, replacement or adjacent swap of complete expressions. I retained all programs that matched the same six demonstrations. Only after that did I check whether any candidate passed the hidden cases.

| Candidate set | Original 34 checks | With 12 extra boundary checks |
|---|---:|---:|
| Original set of up to 12 programs | 28/74 | 27/74 |
| Exhaustive single edits | 38/74 | 38/74 |

Every one of the 74 sets filled all 12 slots, including the first solution. The largest number of edits tested in any set was 166. Increasing the 256-edit limit alone changes nothing. Removing both limits increased the number of edits examined from 7,040 to 23,975. Of the 46 previously missing solutions, ten became available. Nine of these ten cases were repeated draws of just three definitions. Having a passing rival available does not establish that a selector will identify it.

I then tried replacing two expressions at once on the remaining 36 cases. I preserved the input and output types and the number of complete expressions. This produced a candidate passing all 46 checks for **16 more cases**. Eight came from reversing distinct fields and five from normalizing a field before filtering.

For task `892631.00`, the only passing pair of replacements was

```text
initial    left  arg0 equal keep  unique  sort
passing    left  arg0 has   keep  unique  reverse
```

The initial program tested equality and sorted the rows. It had to test substring membership and reverse encounter order. Fixing either part in isolation left a wrong answer. The first six examples still admitted 139 single edits.

This was an **offline coverage diagnostic**. The double replacements took 282,490 candidates and 3,123,993 primitive applications checking demonstrations alone. In 22 of 36 cases this exceeded the entire online budget before any query. The hidden checks identify coverage in retrospect. No online method is credited with these wins. A practical next test would learn which two positions to reconsider while keeping the old budget.

[Single edits](edits.json) · [Candidate enumeration](crosscheck.py) · [Double replacements](two_changes.json) · [Diagnostic code](two_changes.py)

## 2. Fresh draws and a common default

I fixed the follow-up code and reran the same 60 definitions on seeds 970417, 970418 and 970419. I kept the original action order, beam, policy, vocabulary and work limit. Generated demonstrations and generated checks changed. Shared edge and source inputs remain. Each answer had to pass the original 34 checks and the additional 12 stress checks. I used the Python reference for this extension. The original Unix replay is separate. These are new inputs to familiar tasks. They provide no independent estimate for new families.

“Restart” runs the solver on all seven examples. “Keep” takes the first original rival consistent with the seventh answer, including the first fit, and searches again only when none survives. The direct fixed example skips the initial search under restart. Keeping survivors charges for the initial search, alternatives and checking them. These costs matter.

| Question policy | Screened, restart | Screened, keep | Primitives, restart | Primitives, keep |
|---|---:|---:|---:|---:|
| Fixed example | 60 | 63 | 71 | **80** |
| Active, evolved bank | 51 | 62 | 51 | 69 |
| Active, blind bank | 54 | 66 | 60 | 76 |
| Fixed plus 15 evolved alternatives | 57 | 65 | 69 | 79 |
| Fixed plus 15 blind alternatives | 52 | 64 | 64 | **80** |

The last two comparisons include the same fixed example as the first of 16 choices, followed by the same 15 starting indices from each bank. The fixed example wins ties. These rows change both the default and one candidate in each bank. They isolate the value of the alternatives under a common rule, without measuring a pure change to the default.

With primitives and survivor retention, the evolved alternatives displaced the fixed input in 69 attempts, gaining five solves and losing six. With screened calls the corresponding changes were eight gains and six losses. I found no consistent advantage from optimizing disagreement offline. The active blind control still uses actual program disagreements online.

The primitive fixed method went from 71 to 80 solves at a cost increase from 2.74 million to 4.08 million primitive applications. Its additional nine solves occurred in two groups. The primitive active learned method went from 51 to 69 while work fell from 5.21 million to 4.12 million. It had already generated the alternatives. Reusing them often avoided a second search. None of the extra stress cases invalidated a fresh passing fit. Failed attempts above budget remain failures.

[Fresh comparison](fresh-summary.json) · [Per-task decisions and counts](fresh.json) · [Experiment](fresh.py) · [Local design hashes](design.sha256)

## Recommendation

Use primitive operations and the fixed question with survivor retention as the accuracy baseline. Keep the fixed question with one direct search as the lower-cost baseline. On new program families, compare a budgeted two-position proposal policy with single edits at the same online cost. Measure separately whether any candidate is correct, whether the question isolates that candidate and whether the solver returns it. Report the attempts starting without any fit separately. They have no rivals to guide question choice.

## Reproduce

Use the adjacent original directories, Python 3.14 and NumPy. Run from this directory. The scripts write their results here. The original implementation runs in a temporary copy.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
shasum -a 256 -c design.sha256
python3 -B replay_copy.py
python3 -B crosscheck.py
python3 -B two_changes.py
python3 -B fresh.py
```
