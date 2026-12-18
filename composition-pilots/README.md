# Compression and bottom-up composition pilots

*Working research log · 16 December 2026*

**[Read the December 17 checkpoint](CHECKPOINT-2026-12-17.md)** for the later experiments, corrected comparisons and a replay of the main results.

This initial log covers 12 CPU pilots on model compression, recovery, dynamic shared references, modular specialist composition and growing program libraries. Keep the sibling directories together for offline checks and replays.

## Sequence of pilots

### 1. Compression, training from scratch, and recovery

| Folder | Question | Headline result |
|---|---|---|
| [toy-model-compression/](toy-model-compression/README.md) | How do quantization and neuron pruning compare on a 58K-param TinyStories character MLP? | `int8` lost 0.03 pp (`65.52% -> 65.49%`). At 8× size, pruned+retrained `int8` (`62.22%`) beat naive per-tensor `int4` (`51.90%`). |
| [toy-model-compression-review/](toy-model-compression-review/README.md) | Was the 4-bit collapse avoidable? | Yes. A 16-level Lloyd codebook reversed the 8× ranking across all three seeds (`62.64%` zero-retrain, `63.34%` after 1-pass STE QAT; `61.36%` / `62.01%` on 384 fresh stories). Also showed `int8` flipped 2.05% of top choices. |
| [toy-model-compression-training/](toy-model-compression-training/README.md) | Does training a small model from scratch beat pruning a larger one? | Yes at matched size and passes (`62.53%` vs. `61.82%` at 128 units; `54.77%` vs. `51.89%` at 32 units on a third fresh split). |
| [toy-model-compression-4bit/](toy-model-compression-4bit/README.md) | Does 4-bit QAT from step 0 match late switching from `fp32`? | Across 9 runs, full-run 4-bit scored `62.265%` vs. `62.200%` for late switching (using full-precision shadow weights), with 23.14% top-choice disagreement. |
| [toy-model-compression-recovery/](toy-model-compression-recovery/README.md) | Can you recover full accuracy after decoding compressed weights? | Both 4-bit 256-unit models recovered full `fp32` accuracy in 1 pass (`65.85%–66.09%`). Re-widening a pruned 128-unit model back to 256 units rose from `62.22%` to `64.40%` (`63.08%` unwidened). |

### 2. Bottom-up worlds, shared references, and modular specialists

| Folder | Question | Headline result |
|---|---|---|
| [warehouse-pilot/](warehouse-pilot/README.md) | Does learning a 1-crate rule transfer to 2-crate puzzles? | Macro action chunks failed (`72.1%` vs. `74.5%` fixed search). A 4,673-param 1-crate reachability predicate raised 2-crate solves from `71.8%` to `84.4%` (exact BFS: `84.5%`, faster). |
| [shared-references/](shared-references/README.md) | Can a frozen LM carry temporary foreign tokens across layers? | A linear decoder trained only on 512 random text vectors recovered both photo keys from a 1,024-entry bank on `255/256` boards (`252/256` held-out syntax). Rewording the two training questions broke the separate role reader (`0/256`), isolating memory preservation from semantic parsing. |
| [fork-pilot/](fork-pilot/README.md) | Do separately trained specialists compose on a shared latent bus? | Yes: `99.81%` at 6 steps and `97.88%` at 12 steps (`0.32%` for independent parents; `94.19%` after 64-example affine alignment). Attaching a 4th specialist used `6.2×` less update arithmetic than replay (`3.15` vs. `19.46 GMAC`) with zero forgetting (`100.0%` old tasks). |

### 3. Recursive libraries, declining discovery cost, and templates

| Folder | Question | Headline result |
|---|---|---|
| [callable-pilot/](callable-pilot/README.md) | Can discovering and promoting `E` make a deeper `F` cheaper? | Calling `E` cut `F` search cost `328×` vs. raw search, `10.0×` vs. repetition search, and `2.12×` vs. a 256-state cache. Distilling `E` into one fast block let `F` hit `98.61%` at `54%` lower forward MACs, but a direct network on 16,384 `F` labels got `10.78%`. |
| [stream-pilot/](stream-pilot/README.md) | Does unsupervised block mining cut discovery cost over a task stream? | Yes. Starting cold on depth-13 tasks, search fell from `32.85 ms` (tasks 1–12) to `2.34–4.17 ms` (tasks 25–48), `13.76×` fewer transitions. Across 580-task streams, mining ran `3.44×` faster overall (`11.76×` on shared deep tasks; `12%` slower on unrelated controls). Keeping skills as programs beat cheap neural distillation (`0/40` students passed). |
| [composition-review/](composition-review/README.md) | Independent audit of `stream-pilot` and boundary stress test. | Raising the check limit from `32` to `1,024` removed the `+7` pass gap (`579/579` tie on fresh streams) and kept the `3.36×–3.60×` speedup. Moving one op *inside* a mined block cut the gain from `33×` to `1.69×`; interleaving dropped it to `0.91×`. |
| [template-pilot/](template-pilot/README.md) | Can a learner survive interruptions and interleaving on an irreversible integer machine? | Yes, with zero reverse search or state caching (100% exact recovery across 2,048 tasks). Opening 1 slot solved `256/256` insertions (`59.5×` faster; `106.2×` on observed gaps). Inferring the interleaving layout from 1,120 candidates solved `160/160` later interleavings across all 8 streams (`5.17×` faster on interleavings; dropped to `2/192` when layout stopped repeating). |

## Offline checksum verification

From this directory, verify all saved checksums:

```sh
for d in callable-pilot composition-review fork-pilot shared-references stream-pilot template-pilot; do
  (cd "$d" && shasum -a 256 -c *.sha256) || exit 1
done
```

Compiled executables (`template-pilot/search` and `template-pilot/layout`) are omitted from Git. Rebuild them with `cd template-pilot && sh build.sh`.
