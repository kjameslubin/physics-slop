# Fourth operator | follow-up after the initial six-step comparison

The existing three operators nearly saturate this task with a shared parent, a common raw sensor or a jointly trained model. Test adding a new mechanism D that reverses the bits of the state, then XORs them with its control. Again offer 16 control records per starting state (4,096 examples). Use the original old programs as a retention set. Use 2,400 new six-step programs containing D twice, all three old operations at least once, and one random old operation. Use separate development sets of 600 old and 600 mixed programs. No true development transition appears in a test or the training set. Use seed 23087. Keep all old model checkpoints fixed at their original settings before adding D.

Train the following alternatives for each of the five initializations.

1. Append a new 96-wide branch sharing the trained parent. Only train D.
2. Append a 96-wide branch to the raw-sensor specialists. Reuse the identical new D branch after either of the previous joint models as a hybrid. This tests whether shared ancestry is necessary.
3. Continue each monolithic sensor model (96 wide after 120 epochs, 180 wide after 40). Add a fourth indicator row initialized to zero. Update the whole model. Compare new-only training, 50% replay and 75% replay of the old transitions. Count replayed examples.
4. Retrain one 180-wide network on the four operations from scratch as a further baseline.

Select the first scheduled checkpoint with at least 99% old and 95% mixed development accuracy per seed and method. If none qualifies use the last checkpoint and flag the failure. Check every 4, 8, 16, 32, 64 and 120 blocks of 4,096 total examples. Train with batch size 256, Adam, constant learning rate 0.003 for a new branch or new network, 0.001 for continued joint training. At the selected checkpoints record exact old and mixed six-step accuracies, disagreement with original predictions on old tasks, new branch storage, training MACs, training time and total costs including the initial build. These are comparisons among fixed recipes. Do not extrapolate to optimized continual learning or general language models.
