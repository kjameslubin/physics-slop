# Polynomial-Time Prediction Near Regular Liouville Tori

## Reproduce the printed endpoint bounds

Use Python 3.11 or later with assertions enabled. From the directory containing this guide, run the following standard library check. It needs no solver and reads the two printed predictions in [the experiment log](quartic-lp/results.txt).

```sh
python3 -B check_endpoints.py
```

The last two lines enclose the maximum absolute errors at time 2³⁰. The native error lies in [5.414695, 5.414696] × 10⁻³⁸. The mixed error lies in [5.246409, 5.246410] × 10⁻³⁸. The checker treats the printed decimals as exact rationals. The log compares longer internal values with a separate numerical reference, so its last digits differ. The checker ignores that reference. It reconstructs a point on each energy curve, encloses its time of flight, and bounds the state change for the remaining time.

The first line reproduces an unsafe half-width estimate on a translated box. The reported separation above 512 is expected for the deliberately incorrect estimate. Section 5.2 uses absolute coordinates or translates the polynomial first. The single-oscillator line uses the 24-decimal state printed in [the return test](expected/return.txt).

## Regenerate the experiment

The LP experiment requires the Z3 executable on PATH. It uses no Python solver binding. The recorded environment used Python 3.14.6 and Z3 5.4.1. Run the following commands in sequence. If your site schedules CPU-intensive jobs, use its scheduler for the LP and mechanical runs. Keep the saved results intact.

```sh
python3 -B quartic-lp/run.py > new-run.txt
python3 -B check_endpoints.py new-run.txt
```

Check for PASS, two positive predictions and two infeasible first action problems at coupling 1/10. Other solver versions can choose different feasible points. The [experiment description](quartic-lp/README.md) gives the domain, polynomial basis, bounds for the grid rows, inversion method and exact restrictions on the comparison. Each positive run solves five smaller LPs with 71 variables and 870 signed inequalities in total. No dense Markov grid is allocated.

## Additional checks

| Command | Test | Recorded output |
|---|---|---|
| `python3 -B check_uniform.py` | Period and return of one quartic at 2¹⁸⁰ + 77 | [Return](expected/return.txt) |
| `python3 -B check_kam_scales.py` | Arithmetic of a two-frequency coverage example in Section 6 | [Scales](expected/scales.txt) |
| `python3 -B check_mechanical.py` | Permutations, address arithmetic, switching bound and rotations in Sections 8 to 10 | [Mechanics](expected/mechanical.txt) |
| `python3 -B check_endpoints.py` | Rational error enclosures and translated-box regression | [Enclosures](expected/enclosures.txt) |

All four checks use the Python standard library. The mechanical test includes floating-point rotations. Last digits can vary across platforms. The SHA256SUMS file covers the original files in this directory and its subdirectories, excluding the checksum file itself.

## What is tested

The mixed example uses a supplied change of variables. The LP works with a restricted basis and uses sufficient coefficient bounds for most rows. Newton recovery uses decimal arithmetic. Rejection of the coupled control concerns this basis. The scripts do not implement the general chart search, certify integrability, locate KAM tori, or prove any theorem.
