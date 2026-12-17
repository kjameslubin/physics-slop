# Can a small model learn something useful in a simpler world?

A small network learned to predict which goals a single crate could still reach. A search program used those predictions to solve two-crate warehouse puzzles. It solved about 75 additional puzzles out of 600 at a fixed search limit. A hand-written calculation for one crate did just as well and ran faster.

The most useful part was knowing which question to teach. This experiment used a human-designed decomposition. It does not demonstrate automatic discovery of that decomposition or a reduction in total training cost.

## A specific prediction

Run `python3 -B demo.py` to replay board 94. Specify another board and seed with `python3 -B demo.py 17 29`. The arrow marks the robot, `#` a wall, `$` a crate and `o` a goal.

```text
......
##..$#
.....o
...v.$
......
.o#...
```

The crate in the rightmost column can go up to the nearby goal. It can never get to the bottom-left goal. To push it left, the robot would need to stand outside the board. The other crate can reach either goal if it is alone. All three trained models found a 37-command solution in 226 simulated commands. The shortest solution has 31 commands. The ordinary search and the corner rule both ran out of budget at 1,000. This example was selected after scoring to illustrate a win.

## Predict which goals remain possible

For each of the 3,000 one-crate practice layouts, remove the need to walk. Allow the robot to start each push from any free position. Work backwards from the goal. Label all 32 free squares as possible or impossible starting positions for a crate. An impossible result in this simpler world rules out a delivery in the real puzzle. A possible result does not guarantee one.

The network has 4,673 parameters. It sees the walls in a seven-by-seven area around the crate and the horizontal and vertical distances to the goal. Train on 96,000 labels. On each new board, predict all 32 squares for each of two goals in a single batch. For each state, score both assignments of crates to goals. Give priority to assignments with fewer predicted impossible deliveries. Use the distance rule to break ties. The search can recover from an incorrect prediction because it keeps all states.

The table gives mean results over three training seeds on the **same 600 new boards**. The deterministic controls have the same result for every seed. A success requires both crates on distinct goals within 1,000 attempted simulator commands. An attempted turn, step, blocked move or move to a known state costs one command. Each path passed a separate replay check.

| Search priority | Solved out of 600 | Solved | Mean attempted commands | Mean ms per board |
|---|---:|---:|---:|---:|
| Distance alone | 431 | 71.8% | 475 | 0.208 |
| Avoid trapped corners | 491 | 81.8% | 410 | 0.185 |
| Learned one-crate prediction | 507, 506, 506 | 84.4% | 395 | 0.228 |
| Exact one-crate calculation | 507 | 84.5% | 394 | 0.187 |

The learned method gained 12.56 percentage points over distance alone. The paired 95% bootstrap interval was 10.00 to 15.22 points. It gained 2.56 points over the corner rule, with an interval of 1.39 to 3.89. No seed lost a board solved by either of those controls. Against the exact one-crate calculation, the difference was −0.11 points, with an interval of −0.50 to 0.17. The classifier agreed with the simplified labels on 99.83% of square and goal pairs. That percentage measures a different task from solving a complete puzzle.

The simulator limit excludes preparation. The corner rule inspects 32 squares. The learned method makes 64 predictions in one batch. The exact method checks an average of 131 candidate push directions. The times include preparation and search. They exclude training, model loading, puzzle generation and replay. These are short local CPU measurements. The learned model used 17% fewer simulator commands than distance alone and about 10% more elapsed time.

[Plan](push-plan.md) · [Training and search](push.py) · [Training costs](push-training.json) · [Boards](push-test.json) · [Raw paths and costs](push.csv) · [Paired results](push-results.json) · [Checks](check_push.py)

## What we tried first

The robot can move forward, turn left or turn right. Forward can push one crate. A breadth-first solver produced successful one-crate paths. Repeatedly joining common adjacent commands gave 12 routines. A 6,098-parameter network learned to predict both the next command and the longest available routine from each practice position.

On 300 new two-crate boards, single commands solved 73.8%, routines solved 72.1%, and repeated single predictions with the same look-ahead length solved 70.6%. All used the same network. The routines reduced average network calls from 151 to 84. Against single commands they gained 51 and lost 66 of 900 paired attempts. The paired difference was −1.67 points, with a 95% interval from −5.44 to 2.00.

A second test compared sources of practice. The same 9,097,869 simulator commands produced 3,000 solved one-crate examples or 177 solved two-crate examples. Both main fits used 4,725 updates of the same size. This matches training positions and demonstration search calls. It does not match every operation.

| Practice and search | Solved at 100 calls | Solved at 1,000 calls |
|---|---:|---:|
| One crate, routines | 34.4% | 72.1% |
| Two crates, routines | 31.9% | 72.9% |
| Two crates, routines with fewer updates | 31.9% | 73.4% |
| One crate, single commands | 13.2% | 73.9% |
| One crate, repeated predictions | 36.4% | 71.3% |
| Fixed search, no network | 9.2% | 74.5% |

These are 600 different boards from both other tests. At the primary 1,000-call limit the difference between the two main sources of practice was −0.89 points, with an interval of −3.17 to 1.44. We included the 100-call comparison after seeing the first test. Repeated prediction could also obtain the early gain. These results motivated the separate test of predicting impossible deliveries.

[First plan](plan.md) · [Second plan](transfer-plan.md) · [Routine learning](learn.py) · [Search](pilot.py) · [Transfer](transfer.py) · [First scores](scores.csv) · [Second scores](transfer.csv) · [Results](results.json)

## Scope and reproduction

All boards have a six-by-six interior and four blocked squares. An exhaustive solver selected solvable puzzles with shortest paths of at least six commands for one crate or twelve for two. All saved wall layouts are distinct. Test searches receive the start position, goals and walls. They never receive the shortest distance or the solution. Each uncertainty interval uses 10,000 resamples of whole boards with all three training seeds kept together. The intervals describe board variation conditional on these trained models.

The third test reused the one-crate layouts and goals selected in the first test. Creating its additional labels used 194,160 reverse direction checks. Using the original selected layouts also incurred the original demonstration generation cost. We did not run a matched two-crate training comparison for this objective. The planner, decomposition, target and simpler simulator were supplied by hand. Cross-test differences in solve rates can reflect which boards were sampled.

The scripts use Python and NumPy. The recorded run used Python 3.14.6 and NumPy 2.4.1. Run these commands in this directory to regenerate the files. Training runs overwrite local models and scores. To verify saved scores without training, run only `analyze.py` and `check_push.py`.

```sh
python3 -B warehouse.py
python3 -B learn.py
python3 -B pilot.py
python3 -B transfer.py
python3 -B analyze.py
python3 -B push.py
python3 -B check_push.py
python3 -B demo.py
```
