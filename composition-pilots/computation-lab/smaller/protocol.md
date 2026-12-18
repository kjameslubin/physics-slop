# Smaller basis experiment

Use exactly the parent experiment's numbered tables, query order, answer oracle and score. Use the original 500,000 candidate-extension budget per synthesis round. Allow longer programs (up to 14 instructions) because a program must now write answers individually. Use breadth-first search with the first failed query as a counterexample. No neural model, source program or labels for intermediate states.

Start with unit weight on the query, an empty scratch register and an empty output. Provide eight concrete instructions.

* Four column steps. The table is a bipartite graph. Each step moves every weight along the edges of one column, between row nodes and cell values. Weights meeting at a node add.
* Save the current weighted map in scratch.
* Remove keys present in scratch from the active map.
* Negate all weights in the active map.
* Remove the smallest pair (signed weight, node ID) and emit its ID. An empty map emits nothing.

No operation ranks the full input, refers directly to the original query or selects five items. The accumulation and the lexicographic minimum are supplied. Each column counts as a separate instruction under the same counting convention as the previous 21. The two machines have different state and length limits. This is a test of expressiveness, not equal search cost.

As a control, run the same search with presence in place of summed multiplicity. Each reached node keeps one vote with the same sign. On every accepted program, check all 309 discovery queries. Freeze before checking the previous 11,982 evaluation queries. Reuse of a known task makes this an ablation, not a new blind benchmark.

## Follow-up before running the evaluation set

Try a second encoding with six instructions. Replace the four column instructions with a column cursor initially at 0, an advance instruction modulo the table width and a step at the current column. Search this machine directly, with the cursor in the search state and a 20-instruction limit to permit the extra cursor movements. This changes addressing. It leaves the graph and arithmetic in place. Also run the eight-instruction search with no scratch memory (omit save and mask) to check the contribution of memory. Do not interpret these bounds as a proof of minimality.
