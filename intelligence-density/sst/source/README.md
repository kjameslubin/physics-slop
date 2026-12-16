# Reproducing the note

[Manuscript](../subspace-tuning.pdf) · [Interactive guide](../index.html) · [Experiment protocols and full tables](../cases/README.md)

Use these commands from this directory. The scripts use local files. They do not download or modify the model.

## The column swap and minimum displacement

Run `python3 -B reach.py` with NumPy. Compare the output with [reach.txt](reach.txt). The program checks the costs at seven signal mixtures, including both endpoints. It checks the formula for a general fixed head against a second calculation in the space of all matrix entries. That calculation projects the objective onto the null space of the full linear constraints. There are 100 matrix comparisons, including cases with zero gain.

Run `python3 -B ../cases/four.py` with NumPy and Tokenizers to check the separate Adam examples on page 3. [The step counts](../cases/results/four.txt) use rate 0.04 for both models. The table on page 2 requires a margin of at least 1. The step counts require a strictly positive margin.

## Shipping and calibration

The [planned test](../cases/PLAN.md) and [exploratory runs](../cases/FOLLOWUP.md) used the [original mapping](../cases/results/qwen.csv), [second mapping](../cases/results/repeat/qwen.csv) and a [refresh control](../cases/results/r10/qwen.csv). To verify the saved selections and rebuild the tables without the model, use `(cd ../cases && python3 -B summarize.py)`. The [full instructions](../cases/README.md#reproduce-locally) cover both Qwen and the engineered networks.

The epilogue uses a separate, exploratory rule. At update 36, take the lowest tested rate for each method and mapping with all 64 validation orders correct. The original 80% selection rule remains on page 4. Neither 99% variant achieved perfect validation on its grid.

Run `python3 -Bu calibrate.py` with Python 3.12, NumPy 2.5.5, Tokenizers 0.23.3 and the same cached [Qwen3-0.6B snapshot](https://huggingface.co/Qwen/Qwen3-0.6B/tree/c1899de289a04d12100db370d81485cdf75e47ca). An optional positional argument supplies another directory containing that snapshot. The script verifies the weight file hash and reuses the study's model and optimizer. It checks all 36 batch losses per run, every unadjusted test prediction and the target losses. It then performs both corrections independently.

1. For each token, subtract its mean change in log probability on 68 positions in six development sentences. Normalize the distribution again.
2. Average the change in the 1,024 hidden coordinates after final normalization at those same positions. Store this vector as float32. Subtract it before the frozen output matrix and normalize.

The [recorded run](calibrate.txt) reproduced the uncorrected answers for all four models. The two corrected methods agreed on every top token across 128 orders, 32 facts and 147 prose positions per run. The largest absolute log-probability difference was about 0.000137. Maximum total variation per position was below 0.000014. Exact equality holds in real arithmetic. Finite precision changes the last digits. The 4,096 bytes count one offset per model. Calibration needs the original model as well as the tuned one. The existing test probes have been used before.

## Build the manuscript

Run the following with ReportLab 4 and Tectonic. The two vector figures are included so the second command can also run alone.

```sh
python3 -B figures.py
tectonic --untrusted --outdir .. subspace-tuning.tex
```

[Figure 1](swap.pdf) shows the matrices and fixed head. [Figure 2](rates.pdf) reads all seven update-36 endpoints per method from the second mapping CSV. The points have equal horizontal spacing. The labels give the actual rates in millionths.
