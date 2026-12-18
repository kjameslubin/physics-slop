# Independent review of the stream transfer experiment

17 December 2026 · [Original report](../stream-transfer/README.md) · [Protocol](../stream-transfer/protocol.md)

**The measured search benefit comes from offering a whole program as one choice.** The earlier programs do transfer to new combinations. Their internal loop compression can be removed without changing a single search decision in these runs. The remaining question is whether a learner can select the right operations to expose using only earlier experience.

I reran the checks, candidate searches, training, Unix comparisons and question experiment in a temporary copy. All corresponding JSON results matched after excluding elapsed times. The source hashes stayed fixed. The ten tasks repeat under three operator orderings. Each proposed solution must agree on stdout for all 48 evaluation inputs. Only the input files vary in that last check. It does not measure discovery of new task families.

[Replay script](replay.py) · [Results and input hashes](replay.json)

## 1. What caused the gain?

In the original breadth-first search, primitives solved 13/30 task-order pairs. Exposing the old programs solved 26/30. Three direct filters gave 28/30. The 450,000-attempt primitive search reached only depth six. The known three-filter count program has ten primitive operations or four calls with the library. This explains why a shorter expression matters for this search. The witness length alone does not establish a lower bound on every possible solution.

The [adapter](../stream-transfer/world.py#L42) offers eight calls by name. Inside a call, it runs either a mined loop or a step of a complete event-to-action table. I checked all 13 entries in the four loop bodies against that table. All agree. I disabled each trigger, made any attempt to invoke a mined loop raise an error, and retained the same eight top-level operations. This keeps the effect of an operation fixed while varying how the interpreter executes it.

| Search with the eight calls | Original | No loop dispatch |
|---|---:|---:|
| Breadth first | 26 | 26 |
| Hand-scored beam | 28 | 28 |
| Neural beam | 24 | 24 |
| Hand score with both search changes | 27 | 27 |
| Neural score with both search changes | 22 | 22 |
| Hand score with type cache only | 28 | 28 |
| Hand score with expression completion only | 15 | 15 |

Every one of 210 comparisons returned the same program or the same miss. All search work counters apart from loop-specific counters agreed, including 877,454 attempted extensions summed across the searches. The shared breadth-first searches count once per ordering in that sum. I reran 41 distinct task/program pairs on 48 evaluation inputs each. All 1,968 comparisons preserved the original match counts and execution counts, including the original false fits. Loop calls were zero.

This intervention preserves the old demonstration-derived policy and the supplied call boundary. It says nothing about the speed of running the loop inside a neural controller, or the cost of acquiring the policy. It separates those issues from the outer search.

[Intervention](ablate.py) · [Counters](ablation.json) · [Original loop miner](../observed-ops/vocabulary.py)

## 2. Why the best common search missed the count

Task B asks how many records contain all three strings. In the hand-scored search with type caching and expression completion, all three single-filter states survived. At the next layer, every two-filter intersection fell below the cutoff. The best partial solution could still be too large because the last filter had yet to remove records.

| Vocabulary | Original ranks of the three two-filter states | Revised ranks | Verified solves before and after | Attempted extensions before and after |
|---|---|---|---|---|
| Primitives | 27, 52, 86 | 1, 2, 5 | 27 → 30 | 40,991 → 34,347 |
| Old programs | 34, 71, 108 | 1, 2, 5 | 27 → 30 | 46,669 → 35,848 |
| Direct filters | 27, 52, 86 | 1, 2, 5 | 27 → 30 | 46,549 → 36,293 |

I made one diagnostic change after seeing the misses. For a numeric goal, subtract four from the score if the current count falls below the target on any demonstration. The input features already contain this information. Further filtering can remove records but cannot add them. Some other operations can increase the count, so this rule is a preference and can hurt other tasks.

The width stayed at 16. The depth limit stayed at 12 and the attempt cap at 10,000 per target. The comparison used the same task definitions, demonstrations, operator orders and Unix checks. It is a post hoc diagnosis. Treat the 30/30 results as evidence that this particular benchmark is sensitive to search design. The data cannot establish how well the new rule transfers. Attempt counts also omit the unequal runtime of the operations.

[Rank tracing and score change](trace.py) · [Programs, ranks and counts](trace.json) · [Original beam](../stream-transfer/complete.py#L23)

## 3. The neural training target

The [feature generator](../stream-transfer/guide.py#L21) includes the fraction of demonstrations with the exact desired count and the fraction with the exact desired sequence. The training label is one precisely when the appropriate fraction is one. The following expression reproduced **6,480 of 6,480 labels**.

```python
label = (features[2] if features[0] else features[7]) == 1
```

These features are legitimate observations at search time. The problem is the training objective. It directly rewards present agreement. It never labels how close a partially correct program is to a solution. The search checks full output equality separately before ranking candidates. The reported loss to a hand-written rule tells us little about learning to predict the value of an additional operation.

[Exact check](ablate.py) · [Recorded result](ablation.json)

## What to test next

Use a new set of tasks. Let a miner propose complete calls and their argument bindings from prior traces. Freeze the proposals, the scoring rules and the budget before evaluating them. Compare the base language, the mined choices and equally many hand-selected calls. Include a control with the same calls executed through the table. For each training state, give each branch the same remaining search budget and record whether a valid solution is found and at what cost. Train the scorer on those outcomes. Compare the fraction solved at fixed elapsed budgets on new task families, charging discovery, scoring and execution separately. This tests whether the learner can decide which computations deserve a name.

### Secondary check on question selection

I reproduced the seven-program probe comparison. The four-byte input `axxa` with no newline and pattern `x` leaves the same two candidates as the prior selected `.xx.` and Astra's longer probe. Evaluating all seven candidates costs 61, 61 and 103 VM steps respectively. The longer probe divides the incorrect answers more finely. These costs exclude proposing the input. The millions of steps in the original comparison include an exhaustive search and a follow-up sweep. No independent LLM selection speed follows from this comparison.

[Probe check](probes.py) · [Votes and surviving candidates](probes.json)

## Reproduce

Use Python 3.14 with NumPy and the adjacent stream-transfer, grep-count and observed-ops directories from the same snapshot. Run the following from this directory. Each script writes its own review output here. The first script runs the original programs in a disposable tree. The others change only their own process state.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -B replay.py
python3 -B ablate.py
python3 -B trace.py
python3 -B probes.py
```
