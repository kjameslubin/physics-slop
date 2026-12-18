# Does acquiring one skill make the next one cheaper?

Review of *Test model size reduction*, 16–17 December 2026

**Yes, if the next problem contains a computation the system can reuse.** The best evidence concerns the cost of finding programs. The larger goal is still open. Can a learner use experience to find useful structure in a new kind of problem, with the same tools and less total work?

I would continue the research. I would keep the executable programs and the ability to run experiments. I would put the next training budget into predicting the effects of changes to inputs. This gives a neural model a job even when every program in the current search agrees.

## What survived the controls

| Question | Evidence | Limit |
|---|---|---|
| Can we start with low precision? | [Nine paired character models](../toy-model-compression-4bit/README.md) scored 62.265% with four-bit values throughout and 62.200% with a late switch. | Training kept full-precision copies. The models disagreed on 23.14% of predictions. This gives no evidence that a larger language model has exhausted its potential for further training. |
| Can we add a neural skill cheaply? | [Adding a fourth switch operation](../fork-pilot/README.md) used 3.15 billion multiply-accumulate operations versus 19.46 billion for continued joint training. The new branch preserved every old answer. | The system grew by 33% relative to the joint alternative. Mixed accuracy was 98.39% versus 99.33%. The experiment supplied the operation boundaries and selected the branch. |
| Can an old program cut the cost of discovery? | In [five new streams](../composition-review/replication-scores.csv), both methods solved the same 579 of 580 tasks. A mined library reduced transitions from 234.5 million to 53.3 million. Recorded search time fell from 10.51 to 2.92 seconds. | The tasks shared blocks. In a [separate test](../composition-review/transfer-summary.csv), interleaving the same operations made the library slower. A [later experiment](../template-review/README.md) learned an interleaving pattern, but a stronger baseline erased the overall time advantage of that pattern. |
| Can it reuse an experiment? | [Saved directory edits](../experimental-design/README.md) scored 208/208 with the original selection rule. A fixed question scored 160/208. Even if we require **every** matching candidate to pass, the edits win 120 to 80. | There were 48 sets of examples in three familiar families. Output type identified the family. In 88 cases a wrong program survived the learned question. [Search order](../experimental-design-astra-review/README.md) resolved those ties. |

These are separate experiments. Multiplying their speed ratios would give a misleading estimate of training savings. No run measured the cost of acquiring all these capabilities in one growing system.

## The neural guide found something the combined score missed

I replayed [the Unix search](../future-search/protocol.md) with the saved weights and three learned calls. All 288 searches reproduced the stored program, proposal count, primitive work and outcome. The two action orders use the same 48 tasks. They cover 16 patterns with three argument positions each.

| Guide | Original passes, order 1 / 2 | Still passed after extra checks, order 1 / 2 |
|---|---:|---:|
| Handwritten | 19 / 18 | 9 / 8 |
| Neural | 9 / 10 | 4 / 5 |
| Combined | 20 / 20 | 10 / 10 |

The neural guide found a program that changes text to uppercase, keeps matching lines, then counts distinct first fields. Both other guides missed **all three argument positions in both orders**. These are three versions of one discovery. This is good reason to keep a separate neural proposal available. The result does not show that running two searches would pay for itself.

The [training targets](../future-search/history.py#L48-L59) were success within 144 further proposals and a reward that fell with work. The [beam search](../future-search/solve.py#L109-L153) used the second score. It learned which partial results tended to lead to success under a particular search procedure. That experience could be useful even if it cannot simulate the target program unaided.

### Why the extra checks changed the totals

I used 64 generated inputs with mixed case, repeats, short lines, spaces and tabs. I then replaced tabs with spaces as a diagnostic. For all 44 distinct failures across both batches I checked the reference output with local Unix tools. These were additional tests of the same programs, designed after the original evaluation.

- **Interpreter error.** The [interpreter](../stream-transfer/world.py#L85) sorts bytes including the final line feed. [The reference](../future-search/suites.py#L72-L92) sorts line contents. Unix puts `by` before `by<TAB>more`. The interpreter reverses them. Removing only the final line feed from the sort key during a separate replay resolved all 30 such failures. This accounts for nine of the ten lost combined-guide passes in each order.
- **Wrong rule.** Task 22 requires dropping the final row before filtering. The selected program omitted that operation. A single matching row exposes the error. It accounts for the other lost pass in each order. The [earlier review](../future-search-review/README.md) also identified this case.

The original scores reproduced. The extra checks test behavior outside the original examples. They do not estimate how often these failures occur in use.

## The smallest example of the central limitation

I used the original [Argument Lab learner](../argv-lab/learner.py) in memory with the three lines in [basket.txt](../argv-lab/files/basket.txt). The last answer comes from the hypothetical [Sift lesson](../sift-lab/lesson.txt).

| Command | Required answer |
|---|---|
| `grep apple basket.txt` | `apple` |
| `grep -c apple basket.txt` | `1` |
| `grep -cv apple basket.txt` | `pear` and `banana` on separate lines |

**Every pair has a solution. All three together have none.** After the first two answers, 78,480 programs remain. They predict 0, 1, 2 or 3 for the last command. All predict a number before seeing a single example of `-v`.

On this file, changing the output from a word to a number already commits the single output condition to `-c`. No second flag can override it. The learner can be unsure of the count and certain of the wrong answer format at the same time. A better ranking of these programs cannot recover the missing rule.

## The next test I would fund

Freeze a separate small language with branching, iteration and memory. Give the learner input and output examples from unfamiliar stream programs. Reserve entire combinations of operations for testing. Keep the existing labs unchanged.

1. **Predict an effect.** Change the first quantity in `red 3, blue 5, red 4` to 8. Which later outputs will change? For a running total per key the last red total changes by five and the blue total stays fixed. Predict affected positions before searching. This can be useful even when the model cannot yet produce the exact numbers.
2. **Use that prediction.** Let the model propose an input on which it expects the leading program to fail. Run the hidden computation once. Give the same query allowance to a fixed test, a random edit and the current program-disagreement rule. Include cases where all current hypotheses agree. Some targets should be outside the language. Score detection separately from synthesis.
3. **Measure transfer.** Compare a model trained on earlier tasks with a fresh model, with and without the same saved library. Hold the interpreter, examples and verifier fixed. Measure prediction without search, exact solutions at equal cost and total work to reach equal accuracy. Include training, failed searches, reference calls and library construction. Report results by held-out family.

I would expand the project if experience reduces total cost on new families at equal accuracy. Better predictions alone would justify a narrower result. If improvements require a new human-written operation for each family, the evidence supports a useful programming tool and the larger research question stays open.

## Review scope

[Reproduction script](check.py) · [Recorded checks](checks.txt)

Run `python3 -B check.py` here with NumPy and the original sibling folders. The script reads saved records, replays the three search policies, checks extra failures and evaluates the three-command example. It does not retrain the networks. The earlier timings are from the saved runs. All review files are separate from the experiments.
