# Choosing one more example

This protocol precedes the new test run. It follows development of the query generator on old problems. The learner, solver, question bank, guard generator and test definitions are frozen together before generating new examples. The local hash record is a consistency check.

## Primary comparison

Under the frozen screened vocabulary, does a question selected by current rivals from the learned bank solve more new problems than the independent review's fixed question? Compare both with one standard random example and the best fixed learned question. Use a total online ceiling of 48,000 primitive applications per task. Count edits and selection as well as the initial search when required. Also report uncapped work under common stage limits. Measure the number of verified programs. Do not select a policy on this test.

Ten new groups, two new program shapes per group, three argument rotations, and three new data draws give 60 definitions and 180 attempts per method. Validate disjoint shapes against all earlier splits after argument normalization. The groups reuse commands and subexpressions from earlier tasks. Report paired changes, per-draw totals and per-group results. Do not interpret 180 correlated attempts as independent task families.

## Learning before the test

Use all 161 old task definitions as development data, including the earlier 48 test definitions. Use the frozen blend and screened calls. Give the query learner six demonstrations per problem. Starting from the first fit, propose at most 256 local program edits and retain at most 12 consistent programs including the original. No reference code, demonstration source operation sequence, guard results or seventh answers enter this procedure.

The proposed question is a stream of 14 records with fixed operand slots mu, nu and pi. The starting values are words sampled from the arguments and three other atoms, with spaces and occasional repeated rows. Use 16 starts with 96 steps each. A mutation can swap or copy rows, insert or delete characters or tokens, join strings, change case, split strings or replace a row. Keep mutations that maintain or improve the mean fraction of disagreeing pairs in each prior group. Each group has equal weight. No hand-designed probe is included in the bank. Keep all 16 final inputs. A control accepts every mutation regardless of the predictions. It shares the initial states, edit rules and number of steps. As the states diverge the individual random edits can differ.

## Online comparison

All methods use the same program search, its original weights, beam width 8, at most 8 layers, and 1,600 proposals for each synthesis pass. Use common primitive ordering 1009 + 997 times the definition index. Leave all vocabulary priority and scoring choices unchanged. Repeat with primitives and the first three unscreened nonprimitive expressions. These are secondary controls.

1. Keep the original six-example result as a baseline and diagnostic. Ask at most one additional question per method. Every seventh question has exactly 14 records. Byte lengths can differ.
2. Compare an ordinary random stream truncated to 14 rows, the review's exact designed input, one blind edited question drawn uniformly, the best fixed learned question, and active selection from each bank. Each active method collects rivals as in training. Use the input that maximizes the fraction of disagreeing pairs. Prefer the static choice on ties. If no fit or no split exists, use that static question. Fix all choices before obtaining any new answers.
3. Run the same solver from scratch on all seven labeled inputs. Keep its first fit with no retries. A pass requires exact stdout on 34 additional cases. These include the original kinds of 20 checks, both review edge cases and 12 short inputs from a separate generator. Verify all unique reference labels against local Unix commands. No check is used to choose questions or synthesize programs.
4. Record the number of six-example errors contradicted and the number replaced by a verified solution. Record other gains and regressions separately. The question can affect the search itself. Inspect how often active selection actually changed its default input.

Count each application of an original primitive to an example, including calls at their expanded length and all rival checks, with short-circuiting of rejected rivals. A direct fixed question can skip the first search and all rival work. Active methods pay for both. Retroactively count attempts that exceed a ceiling as failures. Also report outcomes at 12,000, 24,000 and 36,000 applications, end-to-end wall times and separate validation cost. A primitive application has variable cost. Times are single-run diagnostics, independent of selection. Charge question learning separately. Prior training and human example design are sunk costs. Guard evaluation and independent Unix reference auditing are outside search. No additional model or library tuning after the freeze.
