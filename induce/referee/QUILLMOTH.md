# What Quillmoth tried and what its program retained

18 December 2026 · [Learner](../learners/quillmoth.rs) · [Unix world](../worlds/unix) · Fresh memory · Seed 1 · 64 calls · Runtime isolation on

Two requests in the recorded run differed only in the contents of `b.txt`. Both ran `cat b.txt` with stdin `xgqfql` and `a.txt` set to `hello\n`. Here `\n` denotes one newline.

| Request | Contents of `b.txt` | Real stdout | Submitted program on replay |
|---|---|---|---|
| 12 | `world\n` | `world\n` | `world\n` |
| 42 | `\ndlrow` | `\ndlrow` | `world\n` |

The experiment exposed the dependence on file contents. The generated Rust function returned a constant for each command. It returned `world\n` for every `cat` and `a.txt\nb.txt\n` for every `ls`.

| Command | Requests | Distinct real outputs | Exact replays |
|---|---:|---:|---:|
| `ls` | 10 | 1 | 10 |
| `cat` | 32 | 18 | 0 |
| `cat a.txt` | 2 | 1 | 0 |
| `cat b.txt` | 20 | 6 | 9 |

The student matched **19 of 64** practice requests and **0 of 5** unseen steps across four development cases. Only stdout differed on those five steps. The 81 bytes of retained memory contained the format tag and 78 quantized neural weights. The learner saved no reusable formulas.

## Where the evidence was lost

All 32 calls to `cat` without arguments returned stdin exactly. The learner can express this rule using the input length and the byte at each index. But it groups the observations by executable and tries to fit one rule for stdout across all 54 calls to `cat`. When the search fails, `fit` falls back to the most frequent output. The learner has no operation to select a file by an argument at prediction time.

The ten `ls` requests all used the same two names. The learner varied file contents and stdin. Its stopping rule accepted a constant answer before it ever saw a different directory listing. This run cannot tell us whether neural scoring improved the choice of experiments.

## Repeat the experiment

After [building](../README.md#build-and-check), run these commands from the directory containing the launcher. The first command starts a new run. The remaining commands use the latest run named `quillmoth`.

```sh
~/.local/bin/agent-budget heavy ./induce learn --fresh --trace --seed 1 --budget 64 quillmoth worlds/unix
~/.local/bin/agent-budget heavy ./induce test quillmoth
./induce inspect quillmoth 12 --details
./induce inspect quillmoth 42 --details
./induce export quillmoth | sed -n '/^fn run(x:Input)/,/^pub fn entry/p'
```

The observations above come from the original SQLite record and saved student source. The run database stays local. The bundled development cases are visible to anyone who reads this repository. The world uses the host's `/bin/cat` and `/bin/ls`.
