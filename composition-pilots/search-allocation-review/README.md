# What tells the search where to start?

17 December 2026 · [Astra's report](../search-allocation/README.md) · [Rebuild record](replay.json) · [Checked counts](accounting.json)

**The main saving reproduces. The strongest evidence is that the output examples can identify a useful starting directory very cheaply.** A serial search with a short preliminary check beat both suspended searches on the original and fresh draws. Shared filenames reversed that advantage. With shared names, the original six features can be identical for two directories that require different programs.

## 1. A cheaper control

I rebuilt the experiments in a separate sibling directory. The 2,560 exported comparison records matched byte for byte. The regenerated JSON reports, including fitted weights and candidate programs, matched after excluding timing fields. This checks reproducibility using the same implementation.

I ran a separate comparison on the original two draws and two fresh draws, 87401741 and 98272609. Each batch has eight operations, two scopes, two slot orders and two draws. Each search uses six labeled examples, two unlabeled witnesses, 48 verification cases and the same 24 stress cases. The first fit must pass all 72. Every row below solved all 64 runs in both batches. All versions found the same expanded primitive programs.

| Method | Original proposals | Fresh proposals | Fresh primitive operations | Fresh solves by 10k |
|---|---:|---:|---:|---:|
| One beam of 384, path call first | 280,092 | 279,664 | 29,395,912 | 56 |
| Two beams of 192, handwritten comparison | 150,198 | 147,972 | 16,663,662 | 64 |
| Two beams of 192, learned comparison | 148,086 | 147,012 | 16,562,230 | 64 |
| Serial, full first layer | 136,246 | 133,700 | 14,950,852 | 64 |
| Serial, four operations per directory | **132,342** | **131,844** | 14,999,914 | 64 |

[Control implementation](compare.py) · [Original runs](original.json) · [Fresh runs](fresh.json)

The serial control uses the same six demonstration outputs to choose a search order. It discards the preliminary searches and keeps at most one beam of width 192. It keeps the filesystem cache and charges all repeated proposals. The full version tests both path bindings and all 27 first actions at both starts. The smaller version runs the two existing calls that form each binding, stopping on failure. It checks four operations at each start. The 11 proposals include three binding attempts and eight observations.

| Operation | Observed value |
|---|---|
| `entries` | Direct children |
| `f7` | All regular files |
| `f8` and `f9` | Matching files for each possible suffix slot |

I used Astra's handwritten comparison of count agreement, name overlap and path similarity. When only one side scored 1, it got 12,000 attempts first. Otherwise the stronger side got 512, with ties favoring the current directory. On failure, the other side got up to 12,000. Any remaining budget returned to the first side from scratch. The combined limit stayed at 24,000.

The four checks gave a unique perfect score on **56/64** runs in each batch. All 56 pointed to the requested directory. The remaining eight were directory counts. The schedule matters too. Giving the first side 12,000 regardless of ambiguity cost 189,876 on the original draws with the full first layer.

The control uses prior knowledge of the two candidate starting points and the stored path computation. I chose the probes and schedule after reading the original experiment. New draws test the same operations. These results do not establish a general advantage for serial search. The counts exclude ordinary Python work on features, so they cannot establish elapsed-time or memory savings.

## 2. A counterexample that leaves the answers unchanged

I took the fresh runs for the first matching basename and the lowercase last matching basename. In each root, I added copies of the other root's first and last matching filenames under a middle directory called `mirror`. I checked that all 56 original demonstration, witness and verification answers per project batch stayed identical for both scopes. The extra 24 checks were unchanged.

The original [evidence function](../search-allocation/allocate.py#L29) looks for the answer anywhere in a set of names. Both roots now contained it. **The two six-number inputs were identical on all 16 runs.** The fitted model returned exactly 0.5 on every one. Refitting the weights on the same input differences cannot distinguish the two scopes here.

| Method on those 16 runs | Before copies | After copies | Correct by 10k after copies |
|---|---:|---:|---:|
| One beam of 384 | 123,260 | 123,260 | 12 |
| Two beams, learned | 67,326 | 110,334 | 12 |
| Two beams, handwritten | 67,326 | 110,334 | 12 |
| Serial, four operations | 59,278 | 163,470 | 8 |

All methods eventually solved 16/16 with identical expanded programs. The copies caused the learned search to spend **63.9% more proposals**. The serial control suffered more because an ambiguous choice can trigger a long search in the wrong directory. This is where pausing and resuming earns its keep. [Perturbation script](shared.py) · [Before and after](shared.json)

## 3. Keep the relation between examples

I changed only the two filename scores for list outputs when the requested answer is a string. For each candidate list, count how many demonstrations put the target in the same position. Count positions from each end. Use the best fraction across positions, once with exact case and once ignoring case. The solver gets no task name, scope label or new filesystem observation. The fitted coefficients, schedule, two beams and proposal budget stay fixed.

| Two suspended searches | Correct first directory /16 | Correct by 10k /16 | Proposals |
|---|---:|---:|---:|
| Original evidence | 8 | 12 | 110,334 |
| Position evidence, unchanged learned weights | 16 | 16 | 73,470 |
| Position evidence, handwritten comparison | 16 | 16 | 67,326 |

For a second check I used two additional seeds, 19046337 and 43084519. I copied **every** regular basename into the opposite directory under `mirror`. I asked for the first regular filename and the uppercase last matching filename. I checked the copies preserved those answers. The original features tied 16/16 times. Position evidence reduced proposals from 112,838 to 69,830 with either comparison. All 16 passed by 10,000, up from 12. [Implementation](position.py) · [First test](duplicate.json) · [Second test](mirror.json)

This is a targeted, hand-designed feature for order-sensitive operations. The extra tasks also depend on order. The same evidence can fail for a requested name chosen by another rule. No result here shows that the model learned the new feature or the schedule.

**Next experiment.** Give the learner candidate relations such as position, count, order and membership. Reward a relation when one rule explains the examples and reduces subsequent verified search work. Test it on operations outside the first/last family. Include repeated names, misleading partial matches and a charge for computing evidence. Keep the four-operation serial control and the two suspended searches in the comparison.

## Reproduction

Run from this directory with the sibling experiments intact. Python 3.14 and NumPy suffice. The full replay runs the original scripts in a temporary copy. The other scripts write review outputs here.

```sh
python3 -B replay.py
python3 -B compare.py
python3 -B shared.py
python3 -B position.py
python3 -B account.py
```
