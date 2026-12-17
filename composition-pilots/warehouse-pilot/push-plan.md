# Third test after the two routine comparisons

Try a different target. Can a classifier trained only on one crate guide the search for two crates? Use 600 additional boards, seed 29591, with no saved wall layouts from earlier tests or practice. Primary measure is fraction solved at 1,000 simulated commands. Use the original search with fixed command order. Only change the priority of a state.

Define a simpler world. One crate, one goal, same walls. The robot can move freely to any empty pushing position without a walking path. Use backward search from the goal to label every free starting square in each original practice layout. The classifier gets nearby walls and the relative location of the goal. It predicts whether the crate can reach the goal in that world. Use the three training seeds.

At test time evaluate both possible assignments of two crates to goals. Prefer assignments with fewer predicted unreachable pairs. Break ties with the original distance measure. Keep all states in the queue for possible recovery. Compare against the original fixed search, a hand-coded rule for corners, and the exact backward search in the simpler world. Include the time for all per-board preparation. Charge ordinary search commands as before and report extra work separately. No tuning on these boards. Check the classifier against exact one-crate labels on the evaluation layouts.
