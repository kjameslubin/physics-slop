# Polynomial-Time Prediction Near Regular Liouville Tori

[Read the paper](output/pdf/prediction.pdf) · [LaTeX source](source/prediction.tex) · [Replication guide](replication/README.md)

Can the equations of motion alone give an efficient way to predict a distant state when the coordinates that linearize the flow are unknown?

The paper studies this question for fixed rational polynomial fields on compact sets covered by regular torus charts. It extends the argument to selected Diophantine tori and gives two analytic mechanical examples with PSPACE-hard prediction at high energy. Page 3 states the hypotheses and conclusions of all three results.

## Check the numerical example

The two oscillators have a frequency ratio of √2, so their joint trajectory has no positive return time. Page 19 describes the test at time 2³⁰. To check the printed predictions with Python 3.11 or later, run this command from the `uniform-prediction` directory.

```sh
python3 -B replication/check_endpoints.py
```

The last two lines enclose the maximum errors in the original and mixed coordinates. Both are below 5.42 × 10⁻³⁸. The experiment uses a supplied polynomial basis. It tests the prediction steps for these examples and leaves the general chart search to the proof.

The [replication guide](replication/README.md) describes the solver, negative controls and additional checks. Download the [TeX archive](source.zip) or the [replication archive](replication.zip) to work with the files separately. [Checksums](SHA256SUMS) cover both archives, the source and the reading copy.

## Manuscript status

This is an unsigned research draft. The reading copy was rendered from the manuscript text with a separate typesetting tool. The native TeX build still needs verification. The paper discloses AI assistance in Section 12.2.
