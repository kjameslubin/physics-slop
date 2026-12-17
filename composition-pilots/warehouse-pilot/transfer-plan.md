# Follow-up after the pilot

The first comparison showed fewer model evaluations and a small drop in the fraction solved with routines at 1,000 simulated commands. It did not measure the benefits of using cheaper examples to train. Test that separately. Do not change the search or train on the pilot test set.

Use 600 new two-crate boards. Exclude all wall layouts that appeared in the saved pilot practice or test sets and all new training layouts. Use the same generator, solvability and minimum length criteria. Use seed 52187 for two-crate practice and 718963 for evaluation.

Give each training source the same upper limit of 9,097,869 simulated commands to find demonstrations by breadth-first search. Charge failed searches. Drop the final unfinished attempt. Use the original one-crate learner. For the two-crate learner, discover its own 12 routines. Give both learners the same number of network updates and training positions, sampling repeated shuffled passes over the smaller set. Also report a two-crate run with only 25 passes for comparison, since a small training set may suffer from too much repetition.

Primary follow-up comparison is the fraction of new boards solved by one-crate versus two-crate training when each can use routines. Limit each attempt to 1,000 simulated commands. Use the same three seeds. Also compare the two sources with single commands and with repeated prediction. Compare to the same priority search with a fixed forward, left, right order and no network. Report the paired difference, timing and mean number of network calls. Report 100 simulated commands separately because of the pilot results. Do not use that threshold to select a winner. Group repeated runs of a board together for uncertainty estimates.
