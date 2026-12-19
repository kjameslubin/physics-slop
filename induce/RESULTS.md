# induce Experiment Ledger (Runs 1–170)

Summary of runs recorded on 18–19 December 2026 across 19 learner revisions, 18 worlds, and 4 blind brief rounds. Full run table: [results/runs.csv](results/runs.csv).

## Experimental Setup

- **Role separation:** Harness code (`src/`), frozen blind worlds (`worlds/`, `transfer/`), and learner authors (`brief/round*-START.md`) stay in separate sessions.
- **Runtime confinement:** Learners, teachers, and compiled students run inside macOS `sandbox-exec` by default (`src/isolation.rs`), with pure-Rust token checks (`src/process.rs`) and SHA-256 locks on learners, teachers, starters, exams, and students.
- **Anti-cheat controls:**
  - `--budget 0` runs learners on starters alone with zero queries to expose baked-in rules.
  - `induce cross` runs a 2x2 observation swap to separate active probing from synthesis.
  - **Commit-then-create:** Learner SHA-256 digests are locked before new obscured worlds are generated and frozen.
- **Optimization & diagnostics:** Learners and students compile with `rustc --edition=2021 -C opt-level=2 -C debuginfo=0 -C codegen-units=1`. `test` and `inspect` report exact matches, identity baselines, per-port counts (`exit`, `stdout`, `stderr`, `files`), source sizes, and separate learner vs compilation times.

## Learner Lineages Preserved in `learners/`

1. **Baselines & early prototypes:** `recall.rs`, `curious.rs`, `branchloom.rs`, `splice.rs`, `quillmoth.rs`.
2. **Round 1–2 blind builds:** `weftfinch.rs` (Unix-oriented DSL, 29/29 on `unix4`, 0/24 on `dax`), `axonloom.rs`.
3. **Round 3 (`wickfold` / `parallax` lineage):** `wickfold.rs`, `wickfold_ii.rs`, `wickfold_ii_budget.rs`, `wickfold_iii.rs` (+ `.pair`), `parallax.rs` (+ `.pair`), `wickfold_iv.rs`.
   - `wickfold_iii` solved `dax` 16/24 (all length 6–128 inputs) via symbolic + `pulse` byte-gate composition, but an asymmetric `patch()` MDL score caused 0/29 on `unix4` (`stderr` only) and overloaded length-1 broadcasting lost the 8 two-digit `dax` cases.
   - `wickfold_iv` fixed both bugs (`dax` 24/24, `unix4` 18/29), while staying at 0–4/32 on stateful worlds.
4. **Round 4 blinded A/B lineages (`brief/round4-START.md`):**
   - **Lineage A (`spindle` → `spindle_ii` → `spindle_iii`):** Causal probing, stateful transducers, Mealy tables, BPTT circuits, and early stopping (15 probes on clean solves).
   - **Lineage B (`skeinfin` → `skeinfin_ii` → `skeinfin_iii`):** Compact 2-cell IR (`sf_fold` + recurrent `sf_net` with `rem_euclid`), bundled channel probing, and data-driven origin shifting.

## Key Scoreboards

### 1. Cross-observation swap on `dax` (`wickfold_iii` #52 vs `parallax` #86, Runs 90–93)

| Learner | Observations from `wickfold_iii` (#52) | Observations from `parallax` (#86) |
|---|---:|---:|
| `wickfold_iii` | **16/24** (replay 25/64, #90) | 0/24 (replay 44/64, #92) |
| `parallax` | 0/24 (replay 9/64, #93) | 0/24 (replay 29/64, #91) |

### 2. Dev and original frozen blind worlds (Runs 99–158)

| World | Budget | Identity | `wickfold_iv` | `spindle_ii` | `spindle_iii` | `skeinfin_ii` | `skeinfin_iii` |
|---|---:|---:|---:|---:|---:|---:|---:|
| `kivro` (control) | 0 | 6/32 | 0/32 | — | 0/32 | 0/32 | 0/32 |
| `dax` | 64 | 0/24 | 24/24 | 24/24 | **24/24** (15p) | 24/24 | 24/24 |
| `unix4` (`cat+cp+ls+mv`) | 64 | 1/29 | 18/29 | 28/29 | **28/29** | 11/29 | 19/29 |
| `kivro` | 32 | 6/32 | 4/32 | 6/32 | 5/31 | 2/32 | 3/32 |
| `sulne` | 32 | 3/32 | 1/32 | 1/32 | 3/32 | 1/32 | 1/32 |
| `zepra` | 32 | 0/32 | 0/32 | 1/31 | 1/32 | 0/32 | 1/32 |

### 3. Middle-tier obscured ladder (built after `wickfold_iv`, `spindle_ii`, `skeinfin_ii` froze; Runs 127–155)

| World (Capability) | Identity | `wickfold_iv` | `spindle_ii` | `spindle_iii` | `skeinfin_ii` | `skeinfin_iii` |
|---|---:|---:|---:|---:|---:|---:|
| `mavor` (1-state scan mod 10) | 0/32 | 0/32 | **32/32** (15p) | **32/32** (15p) | **32/32** | 0/32 |
| `brenk` (2-state toggle) | 2/32 | 3/32 | 2/32 | **8/32** (19p) | 2/32 | 2/32 |
| `tovil` (lag-2 window mod 10) | 2/32 | 2/32 | 2/32 | **32/32** (15p) | **32/32** | **32/32** |
| `plenk` (stride-2 pair-fold mod 10) | 0/32 | 0/32 | 0/32 | **32/32** (15p) | 0/32 | 0/32 |

### 4. Post-hash blind generalization test (built *after* `spindle_iii` `cdf5660a7eaa` and `skeinfin_iii` `08acd61fce6e` locked; Runs 159–170)

| World (Non-digit / novel structure) | Identity | `wickfold_iv` | `spindle_iii` | `skeinfin_iii` |
|---|---:|---:|---:|---:|
| `dravo` (`'a'..'z'` running sum mod 26) | 0/32 | 0/32 | **32/32** (15p) | **32/32** |
| `kelma` (`'a'..'z'` stride-3 sum mod 26) | 0/32 | 0/32 | **32/32** (15p) | **32/32** |
| `norix` (`'a'..'z'` data-gated dedup) | 1/32 | 16/32 | **32/32** (15p) | **29/32** |
| `vustra` (space-separated ints running max) | 1/32 | 1/32 | 0/32 *(guard bug)* | **32/32** |
| **Total unseen exam steps** | **2/128** | **17/128** | **96/128** | **125/128 (97.7%)** |

## Open Frontiers

1. **Composed & larger-state worlds:** `brenk`, `kivro`, `sulne`, and `zepra` remain unbeaten above identity (aside from `spindle_iii` 8/32 on `brenk`).
2. **Real cross-task `memory` transfer:** Measuring probe savings from `--from` vs `--fresh` across the solved worlds (`mavor`, `tovil`, `plenk`, `dravo`, `kelma`, `norix`, `vustra`) and neural ablation checks (`FREEZE_NEURAL` / `SF_FREEZE`).
