# Check the candidate limit on new streams

Use each of the five models on a new stream. Choose the first generator-valid seed at or above model seed plus 360000. The generator rejected 360083 for duplicate programs, so the fifth seed is 360084. The other four are unchanged. Compare the original 32 limit, the 1024 limit and the latter with a single retry using the next two screening records. Apply the same solver, mining, tests, charging and retry rules as in cap.py. Compare the paired task outcomes and total work. Use a single timing run for context.
