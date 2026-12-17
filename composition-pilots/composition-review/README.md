# Review of model compression and composition

16 December 2026 · Local review of [the stream experiment](../stream-pilot/README.md) and its predecessors

**Keep the program library.** The system learned useful sequences from earlier solutions and used them to reduce the cost of finding later programs. When I raised the limit on how many candidates each solver could check, they passed the same tasks. The library still made search about 3.5 times faster. That is the result I would build on.

## 1. The extra seven passes depend on a search limit

I reproduced the saved programs and transition counts for both methods on all 580 tasks. I also recomputed the targets for the original stream experiments with a separate implementation of the bit operations. The reported pass counts agree.

The [search code](../stream-pilot/nested.py#L43-L59) uses two training examples to find candidate programs. Several programs can agree on those examples. At each split between forward and reverse search, the solver checks up to 32 candidates against all 64 training examples. The library changes which candidates it checks first. On the stream for model 17, task 80, the plain solver stopped at 32 checks. With a higher limit it found a program on check 62 that got all 1,024 test records right.

I changed the limit to 1,024 for both methods in a separate process. Each task passed if its solution got at least 95% of 1,024 new 16-bit answers exactly right. A missing solution failed. Work counts include failed attempts, verification and fallback. One transition applies one elementary operation to one two-register record, forward or backward.

| Five streams per group | Limit | Plain passes | Library passes | Plain / library transitions | Plain / library time |
|---|---:|---:|---:|---:|---:|
| Original follow-up, replay | 32 | 565 | 572 | 4.15× | 3.44× |
| Same tasks | 1,024 | 575 | 575 | 4.13× | 3.36× |
| New streams | 32 | 574 | 574 | 4.42× | 3.56× |
| Same new streams | 1,024 | 579 | 579 | 4.40× | 3.60× |

Each row contains 580 tasks. With the higher limit the two methods passed exactly the same task IDs in both groups. On the new streams, search and updates took 10.51 seconds without the library and 2.92 seconds with it. The five individual speed ratios ranged from 3.40 to 3.80. The methods differed by just one correct record in 593,920. Retrying the remaining training misses once with the next two screening records brought both methods to 579 passes on the original streams. It left both at 579 on the new streams.

The higher limit costs little because the first passing candidate stops the search. It can also prevent a much larger search at the next depth. Accuracy claims should always specify this limit.

[Original limits and retries](cap-summary.csv) · [Task pairs](cap-scores.csv) · [New streams](replication-summary.csv) · [New task pairs](replication-scores.csv) · [Test design](cap.md)

## 2. Which parts must repeat?

The [generator](../stream-pilot/world.py#L22-L55) builds each long problem from two six-step blocks and one extra operation. Each six-step block contains two shorter blocks. This makes it possible to describe 13 steps with very few calls. I tested what happens when the parts are familiar but the order changes.

On five more streams I let the original solver mine blocks from the first 56 tasks. I then froze the library. For each of the 240 long programs I kept the inputs, operation counts and argument choices, changed the order and recalculated the correct answers. Each method received the same endpoints per variant. I used the source five-call search and original limit of 32. The table covers the long tasks alone.

| Order of the same 13 operations | Solved through the library | Plain passes | Library passes including fallback | Plain / library transitions | Plain / library time |
|---|---:|---:|---:|---:|---:|
| Six steps, extra operation, six steps | 237 | 231 | 237 | 35.31× | 12.97× |
| Extra operation after step three, between shorter blocks | 238 | 233 | 238 | 33.06× | 11.58× |
| Extra operation after step one, inside a shorter block | 117 | 229 | 232 | 1.69× | 1.64× |
| Alternate the two blocks and keep the extra operation in the middle | 0 | 219 | 219 | 0.91× | 0.91× |

**The boundary matters.** Moving the operation to another boundary preserved most of the gain. Inserting it inside a familiar block removed most of the gain. Interleaving cost 9.9% more transitions and 10.2% more time. All five streams showed that penalty. The search can use at most five calls. Breaking a block can push the shortest available description beyond that limit. A different solver could use more fragments. The variants can differ in difficulty, so each ratio uses the plain solver on that exact order.

Charging the 56 introductory tasks to each stream once gives elapsed speed ratios of 10.51×, 9.60×, 1.61× and 0.91× in table order. No unrelated tasks enter this particular experiment. The full 580-task comparisons above include 60 unrelated tasks each.

[Order test design](transfer.md) · [Totals](transfer-summary.csv) · [Paired results](transfer-scores.csv) · [Code](transfer.py)

## 3. What learned, and what got cheaper?

- **Learning a library helped.** In [Astra's run without introductory tasks](../stream-pilot/curve.csv), the first 12 tasks per stream took 32.85 ms each and the last 12 took 4.17 ms. The preceding group took 2.34 ms. The 7.88× figure compares the first and last groups. Across all 240 tasks, the fixed solver took 35.40 ms per task and the growing solver took 11.51 ms, a 3.08× speedup. This shows rapid reuse within a recurring family. It gives no basis for a continuing decline as the tasks diversify.
- **The search method mattered.** On five additional streams, I used the same mining rule and replaced the neural beam with a forward and reverse search of at most three calls, followed by the original fallback. It found 200 of 240 long programs before fallback. The neural beam found 80. Using exactly the beam's dictionary before each task also gave 200 training hits. Across all 580 tasks, my solver took 4.00 s and passed 572. The neural beam took 10.85 s and passed 571. The plain solver took 10.63 s and passed 570. The three-call limit fits the generator well. [Method](matched.md) · [New runs](replica-summary.csv) · [Original runs](original-summary.csv)
- **A simpler control also worked.** Counting frequent fragments saved 42% of transitions across another 580 tasks. Rotating the operation identities in those fragments erased the saving. Shuffling task order kept most of it. This comparison used its own mining rule. [Design](design.md) · [Fresh counts](fresh-summary.csv) · [Original counts](source-summary.csv)

The fast method uses cached predictions of three frozen neural operations. A shortcut in search still expands into its original operations when executed. All methods receive 64 labels per task. These measurements exclude shared model training, compiling the tables, generating labels and final scoring. They measure program discovery. They do not establish a reduction in the training cost of a language model.

## Earlier results

| Experiment | What the saved data support |
|---|---|
| [Character prediction](../toy-model-compression-4bit/README.md) | Using 4-bit values throughout scored 62.265% versus 62.200% with a late switch across nine runs. Training still used full-precision copies. The two paths differed on 23.14% of top choices. |
| [Smaller network](../toy-model-compression-training/README.md) | At 128 units, direct training scored 63.10% at the same number of dense matrix operations versus 61.82% after pruning. This test gives no reason to train a larger network first solely to get that smaller model. |
| [Warehouse](../warehouse-pilot/README.md) | A learned feasibility check raised the solve rate from 71.83% to 84.39%. The exact check reached 84.50%. A human supplied the decomposition. |
| [Visual references](../shared-references/README.md) | Both keys were recovered on 255 of 256 boards. Rewording the questions reduced paired photo accuracy from 179 to zero while key recovery held steady. This separates memory access from role interpretation. |
| [Specialists](../fork-pilot/README.md) | A common learned interface got 11,746 of 12,000 long programs right. The raw shared interface got all 12,000. Adding a separate fourth operation used 6.19 times less update arithmetic than replay, kept all old answers and grew the model by 33%. Mixed accuracy fell from 99.33% with replay to 98.39%. |
| [Calling a learned block](../callable-pilot/README.md) | Reuse and repetition-aware search returned identical answers on 122,880 tests. In the first single-register task, replacing two calls with a student cut forward arithmetic 54% and changed 381 of 20,480 answers. The student added parameters and took about 1.05 million executions to repay its training cost. |
| [Two-register students](../stream-pilot/jit.csv) | All 40 students failed the fidelity threshold. They matched 9 of 81,920 records in total. The task, training set size and training schedule all changed. This comparison cannot isolate the cause. |

## Recommendation

Keep the mined library and the bidirectional solver as the baseline. Use the higher verification limit. Test whether a solver can decide when to use or skip the library on a mixed stream where no one supplies the boundaries. Charge for wrong decisions. Measure elapsed time and work at matched pass rates, then run the same comparison on a task family with irreversible operations. I would defer more student training until a student can beat the cached executor at the required accuracy.

## Evidence and limits

I read the generator before designing the checks. This is a local exploratory review. Each new group uses five new task streams and the same five frozen neural libraries. Tasks share history within a stream. The counts do not represent hundreds of independent training runs. Timings are single local runs unless attributed to Astra. The source generator rejected two proposed seeds because it produced duplicate programs. I used the next valid seed in each case before scoring, as recorded in [the order test](transfer.md) and [replication](replication.md).

I recomputed the stream and callable targets with separate bit operations and used the source routines to generate the input rows. I checked the saved predictions against those targets, reconstructed the fourth-operation paths and recounted the other tables from saved records. I did not retrain the original networks. [Recounts](recount.json) · [Verification code](verify.py) · [Rerun instructions](REPLAY.md)
