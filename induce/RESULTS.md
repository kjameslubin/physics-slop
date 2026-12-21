# induce Experiment Ledger (Runs 1–764)

Summary of runs recorded on 18–20 December 2026 across 24 learner revisions, 34 worlds, and 5 blind brief rounds. Full run table: [results/runs.csv](results/runs.csv).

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
   - **Lineage A (`spindle` → `spindle_ii` → `spindle_iii` → `spindle_iv` → `spindle_v`):** Causal probing, stateful transducers, Mealy tables, BPTT circuits, and early stopping. `spindle_v` fixes global candidate-counter leaks, neural overwrites of exact symbolic fits, no-op abstraction stages, and narrow starter-alphabet probing.
   - **Lineage B (`skeinfin` → `skeinfin_ii` → `skeinfin_iii` → `skeinfin_iv`):** Compact 2-cell IR (`sf_fold` + recurrent `sf_net` with `rem_euclid`), bundled channel probing, and data-driven origin shifting.
5. **Round 5 independent builds (`brief/round5-START.md`):**
   - **`larkspur.rs`:** Fast decision-list / byte-expression table & file engine with a 40-unit tanh transfer ranker (`orven` 32/32 in 1 call, `dulvo` 16/32 record, `unix5` 29/44 fresh at budget 16).
   - **`tessera.rs`:** Neural-symbolic version-space learner archived before external evaluation.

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

### 5. Transfer & composition sweeps (Runs 171–764)

- **`referee/six` (`dulvo`, `orven`, `pelti`, `fasri`, `keslo`, `zunek`, fresh budget 32):** `skeinfin_iv` scored **168/192**, `spindle_iv` scored **127/192**, `wickfold_iv` scored **39/192**.
- **Cumulative transfer (`./curve`, `tivra`, `lodem`, `kelma`, seed 1, isolated):**
  - `spindle_iv`: `tivra` flat at 2 calls across `fresh`, `early`, and `late`; `lodem` missed across every row; `kelma` dropped `15 → 4` in *both* `early` and `late` (`4*` in `late` checkpoints 2 & 4). Causal ablation proved both `kelma` (`15 → 4`) and `lodem` (`8/32 → 27/32`) gains were `spindle_iv` bugs (a never-reset global candidate counter and an unfiltered no-op stage-1 filter), not real transfer.
  - `skeinfin_iv`: flat across `fresh`, `early`, and `late` (`tivra` 16, `lodem` miss, `kelma` `2*` → `2` identically in both orders).
- **`spindle_v` bug-fix verification (`#731–#732`, `--fresh`):** `kelma` at budget 4 rose from `0/32` to **32/32** (`175 ms`), and `lodem` at budget 16 rose from `8/32` to **32/32** (`3391 ms`, probing `0` and `9` on probes #10–#11).
- **Masked loop curriculum (`./curve --loops`: `zemri`, `povek`, `nurva`):** `spindle_iv` (`0–1/96`) and `skeinfin_iv` (`0–1/96`) missed across all histories and budgets `0..64`.
- **`larkspur` baseline & transfer (`#733–#764`):** `unix4` budget 0 **0/29** (clean anti-cheat), `orven` **32/32 in 1 call** (`#759`), `dulvo` **16/32** (`#736`, first learner to solve Group 2), `unix5` budget 16 **29/44** fresh (`#762`) vs **18/44** `--from 734` (`#763`, negative transfer from overfitted `mv`/`cp` episodes at budget 64), `keslo` **0/32**, `nelvo` **0/32**, `nurva` **5/96** (fixed unrolled formulas for `n = 1, 2, 5`), `kivro`/`sulne`/`zepra` **1–3/32**.

## Open Frontiers

1. **Compositional skill reuse:** Current learners only replay 1- or 2-stage sketches or whole episodes; none promote learned subprograms into callable primitives for deeper depth-3/4 composition or learned probing.
2. **Unbeaten worlds:** `kivro`, `sulne`, `zepra`, `nelvo`, `dulvo` (Groups 3–4), and `zemri`/`povek`/`nurva` (general scalar-driven loops) remain unsolved.
3. **Evaluation queue:** Run baseline and transfer benchmarks on archived `learners/tessera.rs`.
