# Step 5. Can a learned block survive an interruption?

Start with a new three-register integer machine. Only forward calls are available. Six actions select one of three lossy updates and one of two control arguments. No inverse, output lookup table, learned transition weights or distillation. This tests program induction over supplied operations. Each task has exactly seven calls. All methods know this length. There are 279,936 possible programs. Require exact agreement on all 64 examples to stop. Verify every match on the first record without a cap. A test pass requires at least 95% exact agreement across 1,024 fresh records. Record the actual programs, wrong answers, times, checks and elementary updates.

## Schedule

Use eight independent streams. In each, solve 64 initial tasks from endpoints, paying for search and library construction. Eight hidden six-call blocks each appear in four different contexts with an outside action. Another eight patterns have a fixed internal slot with three distinct fillers and no need for the six surrounding calls to appear contiguously. Eight initial tasks are random. Mine from the programs actually returned. Freeze definitions after these 64 tasks so that later variants cannot teach one another the answer. Continue updating only the selector.

In the next 192 tasks, use four unannounced periods of 48 in shuffled order. The fractions generated with reused structure are 0%, 25%, 75% and 100%. Mix 32 familiar blocks with fresh outside actions, 32 with a new action inserted at an unfamiliar internal position, 32 with previously unseen bindings of demonstrated gaps, 32 alternating two familiar triples and adding an action, and 64 fully random programs. Enforce distinct raw programs in a stream. Do not reject difficult or coincidentally easy problems. No family or phase tags are passed to search. Compare the exact same cases and record first interior uses separately. Test predictions stay closed until the search choices are saved.

## Policies

1. Exhaustive primitive-only forward traversal with prefix sharing.
2. Contiguous six-step blocks with an outside operation at either end.
3. Stronger contiguous alternative. Use all repeated substrings of length at least two, in combinations of up to two blocks and at most one elementary call.
4. A simple edit baseline. Try all single substitutions of previous programs.
5. Observed templates plus contiguous calls. Learn a gap by three different substitutions in the same position. Bind it to a new primitive.
6. Add the ability to open a slot at any interior boundary in a learned contiguous block. This is an engineered generalization rule. Keep this cost separate from the effect of learning a slot.
7. Learn to order those same candidate families and the fixed solver from past verified solutions. A small online neural model gets endpoint statistics. A second adaptive ordering uses recent family frequencies. Neither gets generator labels or test feedback. A primitive-first decision skips the other proposals. Measure costs relative to the fixed ordering even if learning makes them worse.

Require support from at least three distinct solved programs, treating the global exchange of the two controls as equivalent. Freeze sorted candidate sets and remove duplicates within each policy. Each candidate search uses forward traversal with shared prefixes and falls back to full primitive search, charging both. Include failed checks, library construction and router learning. Report latency across all tasks and on matched types at matched accuracy. Run each stream and policy three times in alternating order, check deterministic results and use the median whole-stream timing. No claim of fewer labels or of faster neural training follows from this setup.
