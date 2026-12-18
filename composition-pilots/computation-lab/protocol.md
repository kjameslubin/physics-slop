# One experiment with a computer as the teacher

**Question.** Given only an integer table and example answers, can a small learner produce a fast executable replacement for one useful query?

**Workload.** For a file, show the five other files most often touched by the same commits. Break ties by ascending integer ID. Use the local STRATO Git history for .hs, .js, .ts, .tsx and .sol files. Only names and commit boundaries are needed. Feed the learner four columns of opaque numbers. Keep the original source, file names, column meanings and SQL outside the learner.

**Split.** Use the first 256 qualifying changes in reverse topological order for discovery and rejection of incorrect programs. Use the next 2,048 for deciding which intermediate data to keep. Freeze both decisions. Test on a separate table made from the rest, with freshly assigned IDs. Score every distinct query file in that table and measure a seeded sample of 512. Treat each split as a self-contained history. The queries are simulated.

**Machine.** Start with one integer. Search for short programs over column traversal, exclusion of the input, removing duplicates, ordering, frequency ranking and taking a prefix. Verify proposals by asking a reference SQLite implementation for counterexamples. Compile the successful program under different choices of cached lookups. Charge for building the lookup tables. We provide these instructions and the cache mechanism.

**Controls.** Compare the same program scanning the input and a hand-indexed SQLite query. Report exact ordered outputs, setup cost and elapsed time. Charge search separately. Use an unchanged evaluation procedure after seeing the final labels. No neural model is needed to validate the experimental setup.
