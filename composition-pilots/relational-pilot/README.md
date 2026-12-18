# Learning a parcel recall policy from examples

**Can a learner infer a rule on small warehouses and use it on much deeper ones?** The learner received anonymous tables and eight examples of the correct parcel list. It produced a recursive SQLite query. In the follow-up, a neural ranking model that had practiced simpler and related questions helped find the right rule in 63 of 64 runs. A statistical ranking method did as well with less work.

The most useful result came from a second question. When multiple rules agree with every example, can the learner work out which parcel to ask about? On a deliberately ambiguous test it identified all four versions of the policy using two targeted answers per run.

[Generated SQL](recall.sql) · [Sample database as SQL](sample.sql) · [Before and after](change.json) · [Results](summary.csv) · [Follow-up](followup-summary.csv) · [Question traces](active.csv) · [Verification](audit-fast.json)

## One concrete example

Parcel 25 has these enclosing objects in the sample warehouse, from nearest to farthest.

    Before    103 → 133 → 173 → 194 → 238 → 275 → 298 → 321 → 382
    After     103 → 128 → 185 → 204 → 233 → 278 → 307 → 329 → 363

Group 185 is under quarantine. Moving crate 103 to group 128 changes the list even though no parcel received a new scan. Crate 103 contains parcels 17, 25, 56 and 88. The learned query correctly adds **25, 56 and 88**. Parcel 17 has clearance.

The simulator's policy is to recall a parcel if it is inside any quarantined group or comes from a flagged batch anywhere in its current ancestry. Individual clearance overrides both conditions. The training process receives no policy text, no names for these relations and no intermediate labels for the recall tasks. The simulator computes the answers by walking the parent chains. The exported query starts with marked groups and follows current links back down to the parcels.

## What we supplied

* Three event logs describe packing, product ancestry and administrative custody. Each records earlier and later parent assignments. Records use integer IDs and the tables use numbered columns. Four group flags and four parcel flags are available. Most are irrelevant.
* The supplied relational language can use the earliest, latest or all recorded links. It can follow one link, up to two links or an arbitrary number of links. There are 108 combinations of link type, time choice, depth and group flag, plus four direct parcel flags.
* The solver knows that three of these 112 properties suffice. This gives 227,920 triples. It searches triples and infers an arbitrary three-input truth table from the labels. It rejects a triple if two examples with identical property values require different decisions. Unseen combinations default to false. It emits the first consistent program. We supplied the SQL generator, including recursive queries.
* The solver computes the properties once for each batch of worlds. Column order is shuffled. A ranker chooses which property combinations to try first. It does not bypass verification. The 745-parameter neural model sees only the four frequencies of agreement and disagreement between one property and a target label. It never sees IDs, column names, the correct operands or the final policy during recall inference.

This is restricted program synthesis. It does not demonstrate free-form SQL generation or discovery of the recursion operator.

## Search results

Each of 64 runs used eight example warehouses with 48 parcels and two to four levels. Each was evaluated on 16 new warehouses with 96 parcels and eight to twelve levels. A list counts as correct only if every inclusion and exclusion is correct. The runs use different warehouses and the same underlying recall policy. They are not 64 unrelated policies.

The first network practiced 2,304 synthetic two-property questions using conjunction, disjunction and set difference, sometimes with inverted output. The two-property training set offered a shortcut. Every true operand had an empty cell in the two-by-two frequency table with the output. In the recall rule an affected parcel can be cleared, and an unaffected parcel can still have a flagged batch. On task 0 the two relevant recursive properties received very low network scores. The original neural order required a median of 212,619 trials, compared with 96,522.5 for shuffled search. See [initial results](scores.csv).

In a separate comparison, I replaced half the practice questions with majority votes over three properties, allowing inverted inputs. I kept initialization, optimizer steps and the number of practice questions fixed. The number of relevant properties per practice example changed. No practice task used the recall rule. On 64 new runs the result was as follows.

| Ranking method | Median triples tried | Total triples | Exact lists / 1,024 | Ranking and search |
|---|---:|---:|---:|---:|
| Original network | 209,988 | 11,210,045 | 1,008 | 2,224 ms |
| Network with mixed practice | 2 | 574 | 1,008 | 7.88 ms |
| Mutual information | 2 | 159 | 1,008 | 7.09 ms |
| Greedy conditional information gain | 1 | 64 | 1,008 | 33.53 ms |

All four methods chose a two-link rule instead of recursive product ancestry on one training set. That one choice failed on all 16 deeper warehouses in the run. Construction of the shared features took about 81 ms across all runs, separate from the table. Generating practice examples and fitting each network took about 0.51 s and the dense training products used 1.175 GMAC. Ranking time excludes testing and SQL rendering. The small differences between fast methods should not be read as stable timing advantages.

The initial experiment also tested odd parity of the three relevant flags on the first 16 sets of inputs. Even the greedy method needed 543,049 trials in total, despite a median of 8.5. The three-property fit was still exact on every test warehouse. Good rankings on one policy can be poor on another.

[Initial design](plan.md) · [Follow-up design](followup.md) · [Detailed follow-up](followup-scores.csv)

## Let the learner choose the next example

For this diagnostic I deliberately removed all evidence about what happens beyond the second parent. Every initial warehouse has two levels. The location and origin rules can each stop at two links or continue to the root. The resulting four rules give identical answers at training depth. We tested all four variants on each of 32 sets of worlds. These are **128 scenarios on 32 shared sets of inputs**, not 128 independent environments.

The learner starts with its first greedy fit. For each of its three operands it collects other properties that match every training value in that column. In this experiment that produced exactly four programs. The search space excluded arbitrary changes of logic. It could ask for two parcel labels from 768 unlabeled examples in eight different, deeper warehouses. A simulator returned each requested label. The learner compared the programs and asked about the parcel that split them most evenly. It then removed inconsistent programs.

| Additional information | Scenarios with all 16 lists correct | Exact lists / 2,048 |
|---|---:|---:|
| None | 32 / 128 | 546 |
| Always prefer recursive ancestry | 32 / 128 | 553 |
| Two random labels | 50 / 128 | 835 |
| Two selected labels | **128 / 128** | **2,048** |

In the first set, with full propagation in both relations, the solver selected parcel 0. It had a quarantined ancestor four links away, no flagged batch and no clearance. A positive answer eliminated two hypotheses. It then selected parcel 51, with a flagged batch four links away and no location problem. A second positive answer selected the only remaining program. If the first answer was negative, it asked instead about parcel 24. That parcel had both a quarantined ancestor three links away and a flagged batch six links away. The negative answer to parcel 0 already ruled out the distant quarantine as a reason to recall parcel 24. That made its status diagnostic for the batch rule. After a positive first answer, parcel 24 would be recalled either way. The selector therefore asked about parcel 51 instead. These are actual queries selected by disagreement. This explanation is a reading of the trace.

| Parcel | Quarantined ancestor | Flagged batch | Selected when |
|---:|---|---|---|
| 0 | 4 and 5 links | None | First question |
| 24 | 3 and 6 links | 6 links | Parcel 0 excluded |
| 51 | None | 4 links | Parcel 0 recalled |

The selection logic is symbolic. We supplied the criterion of splitting the candidates evenly. The learner selected diagnostic inputs and did not invent that criterion. It was given unlabeled deeper examples and could ask a reliable teacher. Two binary answers can distinguish four alternatives here because the pool contains the necessary examples. This is a label-efficiency result under a designed ambiguity. It does not account for the cost of constructing new physical experiments.

[Selection code](followup.py) · [All choices](active-choices.json) · [Answer counts](active.csv)

## Verification and reproduction

[SQLite replay](materialized.py) uses an explicit materialization hint to compute the recursive tables before reusing them. This keeps the same query semantics. The checker compares SQL outputs with the array-based execution, recomputes exact list and parcel scores, verifies the two-level ambiguity and requested answers, and replays the crate move in both directions. It shares the generator with the scoring code. The [original replay](audit.json) and [replay with the hint](audit-fast.json) agreed on 10,496 lists from 5,056 distinct query executions per replay. Both versions also reproduced the change from 44 to 47 parcels in the SQLite command line. See [the query with the hint](recall-fast.sql).

To inspect the moved crate in SQLite, load the sample and run the query. The sample includes the move. Remove the single event at stamp 2 in memory and rerun the same query to see the earlier list.

```sh
sqlite3 ':memory:' <<'SQL'
.read sample.sql
.read recall-fast.sql
DELETE FROM history WHERE stamp=2;
.read recall-fast.sql
SQL
```

The learner uses Python, NumPy, SQLite and the training routine in the sibling fork-pilot folder. Run in this directory. Verify the stored records before retraining. Reruns replace the saved outputs. Timings and archive bytes can vary.

```sh
shasum -a 256 -c plan.sha256 solver.sha256 selected.sha256 followup.sha256 followup-selected.sha256 results.sha256
python3 -B materialized.py
```

For a complete run in a copy use these commands.

```sh
python3 -B fit_queries.py
python3 -B score.py
python3 -B followup.py fit
python3 -B followup.py score
python3 -B materialized.py
```
