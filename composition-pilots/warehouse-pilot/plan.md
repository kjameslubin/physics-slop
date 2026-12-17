# First test of reusable routines

Can a learner trained only on one-crate warehouse jobs spend less search work on two-crate jobs if it can propose a whole familiar routine?

A robot can turn left, turn right, or move forward one square. Moving into a crate pushes it if there is room. Match every crate to a goal. A board has six by six interior squares and four randomly blocked squares. The goal test ignores the final position and orientation of the robot.

Use exhaustive search to generate 3,000 solved one-crate jobs, with shortest solutions of at least six commands. Use a separate seed and 300 solvable two-crate jobs with shortest solutions of at least twelve commands. Count each command, including failed attempts, when testing. The exhaustive solver only supplies training examples and checks eligibility and shortest lengths. The test planners get no test solutions or distances from the solver.

Discover 12 routines by repeatedly merging the most common adjacent pair of tokens in successful practice paths. Limit routines to eight commands. Train a small network to predict the next primitive command and the longest routine that matches the next commands. A primitive is a valid fallback. Use the same trained weights for all comparisons.

Compare three searches. All try ordinary commands and use the same position heuristic and tie breaking. The second search can also propose the top learned routine at each state. The third can instead follow successive single-command predictions for the length of the proposed routine. Thus this control gets the same opportunity to skip intermediate search nodes. Discard failed proposals and charge the work already spent. Keep ordinary commands available for recovery. Recheck every solution one command at a time.

Primary measure is number solved within 1,000 simulator calls per puzzle. Also measure solve curves, expanded states, network calls, total time, and solution length. Repeat with three training seeds on the same test boards. No tuning after looking at the comparison. Report losses, ties and gains. Separate offline discovery and training from test effort.
