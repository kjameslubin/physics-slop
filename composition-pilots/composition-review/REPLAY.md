# Reproduce the review

Use Python 3 and NumPy. Run from this directory. Keep the sibling study folders in place. The study used the source stream, callable and fork models. All checks run locally. The source models and choices stay unchanged.

Check the saved inputs and choices first.

```sh
shasum -a 256 -c source.sha256 fresh.sha256 original.sha256 replica.sha256 transfer.sha256 cap.sha256 replication.sha256
```

To recompute the results, work in a copy of this directory alongside the same sibling folders. Reruns overwrite the review copies of the choices, times, hashes and scores. The fit commands save choices before the score commands access any corresponding test labels. The cap test changes the two verification limits only in the running Python process. The score files use zero-based task indices. Astra's tables use one-based task numbers.

```sh
for run in fresh source
do
    python3 -B compare.py fit "$run"
    python3 -B compare.py score "$run"
done
for run in replica original
do
    python3 -B matched.py fit "$run"
    python3 -B matched.py score "$run"
done
for run in transfer cap replication
do
    python3 -B "$run.py" fit
    python3 -B "$run.py" score
done
python3 -B verify.py
```

For each cap test, add retry_steps to steps and retry_seconds to seconds only when evaluating after_retry. The checks column includes retry verification. For the 32 limit there is no retry. The aligned_hit column in the matched test is an offline diagnostic. It uses the guided dictionary as it existed before the task. Its cost is outside the timing for the three independent solvers.
