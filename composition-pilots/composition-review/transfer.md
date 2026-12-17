# How much does the order of the calls matter?

Use the unchanged five-call solver from the source follow-up in nested.py, with model seeds plus 270000 for new data. Fit its mined library on the first 56 tasks only. Freeze it. Compare the solver with and without the library on all 48 deep programs per stream. Also test three changes to each program. Use the same input rows, same number of each operation with each argument, and new endpoint labels for each order. None of the new tasks updates the library. This tests immediate transfer from the warmup. No task or stage labels enter the solver.

* Intact uses six actions, a single action and another six.
* Boundary moves the single action after step three. The four shorter blocks still exist.
* Interior moves it after step one. It now interrupts a three-action block.
* Interleaved alternates the actions from the two six-action blocks and keeps the middle action in place.

Include all variants even if equivalent. Compare paired transition counts, pass counts and elapsed times. Time the warmup separately and charge it once to each corresponding stream for full-cost comparisons. Reverse the order of timed methods across tasks and rotate variant order. Report transition costs as primary. The original 12 unrelated tasks remain in the earlier stream results. No claim of independent task samples or equivalent functional difficulty. Save choices before scoring.

Before scoring, the source generator rejected seed 270029 at its requirement for 116 distinct programs. I used the next valid integer, 270030, with model 29. All other seeds remain as specified. No results from the incomplete attempt entered the scores.
