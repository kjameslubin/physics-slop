# A new call can suppress the program it abbreviates

17 December 2026 · [Astra’s report](../typed-search/README.md) · [Rebuild](replay.json) · [Paired accounting](accounting.json)

**The reported saving reproduces. Moving the same call to the end of the action list reverses its value.** This happens because the solver can reject the original route to a state and later discard the continuation of the new route. I would measure this interaction before training a model to switch a call on or off.

## 1. Where sixteen correct answers went

I held the original 14 calls and every other operation in the same relative order. I moved only the two argument bindings of the new path call, keeping their order relative to each other. The tests use the newest-first solver without a neural score, the first fit, 72 checks, a beam of 192 and a limit of 24,000 proposals. A failed or wrong answer is charged 24,000.

| Path call | Correct by 10k | Correct by 24k | Actual proposals | Charged proposals |
|---|---:|---:|---:|---:|
| Absent | 24 | 32 | 254,270 | 563,484 |
| First, as in Astra’s comparison | 32 | 32 | 151,584 | 494,926 |
| Last | 16 | 16 | 458,934 | 779,620 |
| Last, allow the old route to return | 24 | 32 | 245,820 | 570,058 |

Each row covers 12 goals, two draws and both slot orders. All 16 losses were on the four configuration goals previously solved. Changing the rule for visited states restored every lost answer. All 48 first fits then matched the original expanded code, including the wrong answers. The diagnostic still cost 6,574 more charged proposals than omitting the pair. [Order experiment](priority.json) · [Revisit experiment](revisit.json)

### Trace of the last-line example

I traced seed 729379 with the marker in slot 0. The key expression is `f14 = f10 f12`. Each route produces the same path and working directory on the six examples and two witnesses.

| Order | What happened | First correct fit |
|---|---|---:|
| No pair | The search kept `f10 f12` first at depth two. | 9,373 |
| Pair first | The search retained `f14 read lines` at rank 21 of 640. | 4,985 |
| Pair last | The search retained `f14` at rank 17 of 17. It rejected `f10 f12` as visited. It then discarded `f14 read lines` at rank 500 of 640. | None |
| Pair last with revisits | The search kept `f10 f12` at rank 1 of 132. Its continuation survived. | 9,715 |

[Exact trace](trace.json) · [State merging and pruning](../typed-search/beam.py#L74)

The diagnostic excludes paths that used either new call from the set of states that block later depths. It retains duplicate removal within each depth. This deliberately permits extra work. It isolates a mechanism and does not guarantee a better search. The original preferential order is still the strongest simple choice here.

The **same definition** saved 68,558 charged proposals when first and cost 216,136 extra when last. The reward should record how the search used the definition, including the old solutions it displaced.

## 2. How much can a decision to enable the call buy?

For each of Astra’s 48 runs I took the cheaper of two measured outcomes, newest-first with and without the pair. This gives a perfect selector access to the result before it chooses, at no cost. It could save only **120 of 494,926 charged proposals** over always enabling the call, or 0.024%. Even if the objective were actual proposals, it could save only 200 of 151,584. This upper bound applies to these two actions on these examples.

The configurations and plain inputs differ sharply. On every configuration run exactly one binding of the mined pair executed successfully across all examples. On the plain inputs the pair yielded no such starting point. To test this advantage I tried both bindings using only the original calls. If one worked, I gave its continuation the first 3,000 proposals, including the cost of testing the bindings. If it failed to find a fit, I restarted ordinary search with the remaining budget. I chose the 3,000 limit for this exploratory test. The first fit always ends the search, including when wrong.

On Astra’s data this reduced actual proposals from 151,584 to **48,962**, inner operations from 6,725,568 to 3,054,498 and charged proposals from 494,926 to **423,288**. All 48 expanded first programs stayed identical. This is a hand-written use of a mined prefix. [Results](prefix.json)

## 3. When the call works but points to the wrong place

I built a separate set of project trees with two real directories. The current directory and the configured directory contain different files. I held every input fixed and changed only the requested outputs. The five operations were returning the last matching path, returning matching basenames in path order, counting immediate children, uppercasing the first matching basename and counting distinct basenames across all regular files. Each operation ran for both locations, two draws and both argument orders. Each search had six examples, two witnesses and 48 verification projects. Every project had a usable configuration file.

| Method | Configured /20 | Current /20 | Total correct by 10k | Charged proposals |
|---|---:|---:|---:|---:|
| No pair | 20 | 20 | 32 | 192,450 |
| **Pair first** | **20** | **20** | **40** | **129,014** |
| Pair last | 12 | 20 | 32 | 272,106 |
| Pair last with revisits | 20 | 20 | 32 | 189,430 |
| Try prefix for 3,000, then restart | 20 | 20 | 32 | 230,490 |
| Start only from configured path | 20 | 2 | 22 | 493,621 |
| Put both starting states in one beam | 18 | 20 | 36 | 163,800 |

The prefix was valid on every demonstration for both scopes. It could not tell which scope the user wanted. The always-enabled pair saved 71,660 proposals on configured goals and cost 8,224 extra on current-directory goals. A perfect selector between the first two rows could save at most 8,224 more, or 6.4%. This provides a more informative test for a learned decision.

With two further data draws of the same tasks, the pair-first search again got 40/40. The pair-last search got 32/40 and the shared beam got 36/40. All four losses for the shared beam concerned the same uppercase goal. I did not rerun every method on these additional draws. [Paired projects](paired.json) · [Shared beam](dual.json) · [Order control](priority.json)

## 4. Selection and reproducibility

I rebuilt the policies, selection, searches and subsequent checks in a temporary sibling directory. The 22 locked input hashes checked out. All policy arrays matched. The JSON comparisons omit timing fields. The exported 816 search records matched byte for byte. This replay uses the original implementation. All new comparisons above are exploratory and stop at the first fit. They give no credit for a later question.

The validation screen also accepted some incorrect programs. I replayed its first fits on 12 additional cases using the stronger checks and unrelated files inside the project but outside its configured directory. The original library fell from 18/24 to 11/24, the path pair from 20/24 to 15/24, and the selected four from 20/24 to 15/24. For example, counting all files from the current directory and subtracting one assumes exactly one unrelated file. **All seven selection decisions survived** the stronger checks. The test leaves open whether screening beats accepting the first four proposals. [Validation check](validation.json)

**Recommendation.** Keep the pair-first implementation as the control. For each proposed call, measure the effect of adding it at its actual search priority. Record how often it blocks an older successful route. Test a rule that can restore that route when its replacement is pruned. Use paired tasks where the operation is possible in both cases and useful in only one. Include the cost of deciding and the extra search work in the reward.

### Reproduce

Run from this directory with Python 3.14 and NumPy. These scripts read the sibling experiments. The full rebuild uses a temporary directory. The review results are written here.

```sh
python3 -B replay.py
python3 -B prefix.py
python3 -B paired.py
python3 -B dual.py
python3 -B priority.py
python3 -B revisit.py
python3 -B trace_path.py
python3 -B selection_check.py
python3 -B accounting.py
```

The branch and tracing controls modify the locked solver in memory after checking its source hash. They leave the original files unchanged. The controlled tasks use generated local files with Python reference outputs. Repeated seeds and slot permutations test stability within a task. They do not increase the number of independent operations.
