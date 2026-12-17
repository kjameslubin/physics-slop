# Temporary visual tokens in a frozen language model

A linear decoder trained on **random vectors in text** recovered both new photo references on **255 of 256 boards** from a bank of 1,024 records. The complete system answered both questions on **179 boards**. Rewording the questions made the reader choose the same person twice on every board. It then scored **0 of 256** on the paired test.

[Four examples with original photos](samples.html) · [All final answers](confirmation.csv) · [Final metrics and intervals](confirm-results.json) · [Final test plan](confirmation-plan.md) · [Validation](audit.json)

## What actually happened

On board 0 the sentence was “Today [823] gave the ball to [855].” The two numbers here are for display. The model got a ship photo vector and a truck photo vector in the two name positions. It received neither the numbers nor the names of those categories. We asked for the sender and receiver. Among four new photos in a different order, it chose photo 4 (another ship) and photo 1 (another truck). With the shorter questions it selected the truck twice.

The program created each record and supplied the two mention locations. Each record held an input vector and the DINOv2 feature of a source photo. We shuffled the memory records, discarded the links from positions to records at retrieval, and asked the system to recover both keys. Within a board there was one option of each of four categories. The global bank had many examples per category. The system returned photo indices. It never had to describe an image or generate the index as a word.

1. **Frozen vision.** Use the last CLS state of DINOv2-small for each STL-10 photo. Subtract the mean of the 2,048 calibration images and normalize. Project the 384 features into 576 dimensions using a fixed random orthogonal map. Match the average norm and offset of a small set of name embeddings.
2. **Frozen language.** Replace the two marked name embeddings with those vectors. Run SmolLM2-135M-Instruct in float32 from its stored BF16 weights. No text vocabulary rows are added. Do the same test with random keys linked to the same photos.
3. **Read out identity.** Use only 256 text statements with two independent random keys each. Fit a ridge regression from the block 6 state at a marked position to the inserted vector minus the mean name embedding. There are 331,776 matrix coefficients plus centering vectors in the active decoder. There was no photo in this fit. Use cosine similarity to find its closest key in memory. The bank contains the exact input keys. This is a memory lookup, not an open-ended reconstruction test.
4. **Choose the role.** Independently fit a reader using 256 text statements with ordinary names and two supervised questions each. The reader compares statement and question features from blocks 6, 15 and 24 using a product kernel. It stores the support examples as features. It predicts which marked position is requested. A one-bit role decision alone cannot pick a record from the global bank.
5. **Select the photograph.** Find the gallery image closest to the retrieved DINOv2 value by cosine similarity. Score success only when both requested gallery choices are correct.

## Fixed final test

All figures are counts of boards out of 256. Each row uses the same boards. Each board has two questions. The training question forms are “Who was the sender?” and “Who was the receiver?”

| Input and sentence | Both keys | Both roles | Both photos | Wrong key-value links | Copy keys directly |
|---|---:|---:|---:|---:|---:|
| Photo, familiar sentence form | 255 | 248 | 179 | 16 | 179 |
| Photo, held-out sentence form | 252 | 233 | 169 | 14 | 169 |
| Random, familiar sentence form | 256 | 250 | 184 | 16 | 184 |
| Random, held-out sentence form | 256 | 236 | 172 | 12 | 172 |

For the first row, the 95% Wilson intervals are 97.82–99.93% for recovering both keys and 64.04–75.21% for both photos. These intervals describe variation across boards for one fixed system. The boards share a bank. No inference about other models or training seeds follows.

Direct cosine between the contextual states and raw keys recovered both photo keys on zero boards. The fitted decoder recovered 511 of 512 individual references. Reversing the bank order preserved all recovered references. Shifting only the values broke the association. With perfect references and roles, the fixed image matcher passed 187 boards. Directly carrying the input keys around the model matched the learned decoder in the number of complete successes. Board 116 shows why complete answers alone can hide an incorrect key.

**Why the wording failed.** The reader had seen only two question strings. After centering, the two training question vectors are exact opposites. Both “Who sent it?” and “Who received it?” fall on the same side of that learned axis. The reader then makes the same choice for both. [Question similarities](question-similarity.json) show this directly. A fixed pointer can survive without the system understanding a new way to request it.

**Limits.** The task supplied the record format, memory, argument spans and retrieval algorithm. A residual connection can retain the input signal. The decoder can recover an arbitrary identifier even if the language model never interprets the image. Random keys perform at least as well here. Nothing in this experiment demonstrates learned visual semantics inside the language model, invention of vocabulary, cheaper pretraining or superiority over explicit pointers.

## Experiment history

Each plan was saved and hashed locally before the corresponding scoring stage. These are local records, not external preregistrations. Follow-ups were motivated by earlier results.

- [First comparison](plan.md) on 600 boards used the direct position-to-photo link. The attention readout trained on names passed 64 boards with unfamiliar phrasing. Projected photos passed 58. The paired difference was 1 point with a 95% bootstrap interval from −2.17 to 4.17 points. [Results](results.json)
- [Identity check](identity-plan.md) used 100 boards with four objects of the same category. Mirroring, cropping, dimming and masking each source photo still gave 200/200 correct DINO matches. The first complete reader passed 14/100 with new wording. This is the same photograph under transformation, not the same animal photographed twice. [Results](identity-results.json)
- [Factorized reader](reader-plan.md) on 300 other boards improved familiar text from 50 to 206 full successes. Even identical placeholders passed 183 because positions still supplied the references. [Results](reader-results.json)
- [Remove explicit links](recall-plan.md) and [learn key recovery](repair-plan.md). The 300 boards and another 50 were reused for exploratory diagnosis. The fitted decoder recovered all 350 photo pairs from a four-entry bank. The independent 1,024-entry test followed. [Exploratory results](repair-diagnostic.json)
- [Final confirmation](confirmation-plan.md) used 2,048 additional images from the training split that no calibration board had used. The earlier exploratory centering operation had included the full training split. Final image centering excludes these held-out images. Decoder and reader hashes were fixed before final scoring. We did not test for foundation-model pretraining overlap.

## Reproduce locally

Use Python 3.14, NumPy 2.4.1 and Pillow. The local model cache must contain SmolLM2-135M-Instruct, DINOv2-small and tanganke/stl10. The default cache can be overridden with `HF_HUB_CACHE`. Point `PHOTO_FEATURES` at the directory with both DINO feature archives from the earlier composition experiment if outside the original workspace. The photo checks use PyArrow or the local Snappy library for this fixed dataset snapshot. No network service is required. Rerunning writes to this directory. The saved hashes refer to the original files.

```sh
python3 -B projection.py
python3 -B cases.py
python3 -B score.py
python3 -B identity.py
python3 -B verify_lm.py
python3 -B reader.py
python3 -B recall.py
python3 -B repair.py
python3 -B confirm.py
python3 -B audit.py
python3 -B samples.py
```

[Final scoring code](confirm.py) · [Decoder training](repair.py) · [Role reader](reader.py) · [Frozen LM](lm.py) · [Frozen vision](pictures.py) · [Raw outputs](confirm-outputs.npz)

Earlier inference attempts produced nonfinite values and were discarded. Projection generation was isolated and finite checks added. Two complete final scoring runs matched array for array. The exact cause of the numerical error was not established. A separate per-head LM calculation agreed within 0.000006 on 12 text prompts. Rebatching 288 examples changed zero pointer decisions. Locally computed CLS vectors for 81 training photos and 400 test photos had minimum cosine similarity above 0.99999 to cached features. No upstream Transformer library comparison was available. Costs exclude foundation training and earlier feature preparation.
