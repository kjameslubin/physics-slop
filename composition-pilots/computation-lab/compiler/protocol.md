# Pay for compilation

Use the learned six-instruction program from the earlier file experiment. Preserve its observable ordered outputs. This experiment reuses a known task.

**Controls.** Time the original indexed Python machine, indexed SQLite, native code for the same program, and native alternatives selected for speed. Charge compilation time and all tuning for a cold run. Report the native-to-native comparison so that the switch in implementation language is visible.

**What we supply.** A compiler for a family of sparse weighted walks. Resolve the cursor at compile time. Supply row indexing, optional fusion of adjacent steps through a row, and two implementations of terminal selection. Provide no special file or commit operation and no precomputed answers. The learner can move the save and mask instructions to other positions along the walk or remove both. It must check the result and select executable code.

**Learning.** Screen alternatives on small tables with overlapping numeric IDs, duplicate rows, ties and missing keys. Compare full weighted results before selection. Require exact outputs on all discovery and tuning queries. On the tuning split, select the lowest median query time, with no evaluation labels or timings used to choose the winner. Keep timing for a strong control that can optimize execution but cannot move the saved set. Save the chosen transformation with columns renamed in order of first use. Check transfer to the reversed relationship without repeating the search.

**Evaluation.** Freeze the winner. Time repeated passes with randomized order, fresh indexes and the same query sequence. Score every test query against the separate SQLite implementation. Also check the first 512 queries from the earlier run. Include input conversion for native methods. Inputs start as in-memory integer rows. Charge SQLite for indexing but exclude loading its table, as before. Record separate cost for building each index, verifying and searching. Exclude reporting and independent test scoring from production cost. Compare projected cost over a fixed table as expected use changes. Measure break-even using the whole query population. These are estimates for this workload, not universal thresholds.

**Transfer.** Use a second query about the three other commits with the most shared files. Freeze the optimization before running this task. Report whether the rule applies and whether reusing it pays after code generation. Keep all operations local.

## Follow-up after recording the two comparisons

The observed setup plus query savings suggest that about 36 complete refreshes could pay for the search relative to the simpler native selector. Test on 64 different prefixes of the earlier evaluation history, adding 32 commits each time and ending with the full table. Prepare each native method once. For each version rebuild the two indexes and ask once about every file present. Charge the previously measured one-off costs. Report actual cumulative execution times and a second calculation with the one-time costs remeasured in the replay. Check every output between methods, and check 32 queries per prefix with SQLite. No reuse of previous results or incremental indexing is allowed in this batch workload. This is an economic stress test on correlated snapshots, not 64 new holdouts.

After the transfer run, independently retune the reverse query to measure the work skipped. Do not let this comparison change the rule used for transfer.
