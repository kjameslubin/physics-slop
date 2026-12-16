"""Replay the four shipping endpoints and check a 4 KiB hidden-vector correction.

Read one local, unmodified snapshot. No downloads, persistent weights or test
labels are used to estimate the correction. Pass the snapshot path optionally.
"""
import hashlib
import json
import os
from pathlib import Path
import sys

for name in ("VECLIB_MAXIMUM_THREADS", "OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ[name] = "4"
sys.dont_write_bytecode = True
import numpy as np

cases = Path(__file__).resolve().parents[1] / "cases"
sys.path.insert(0, str(cases))
from routing import Score, copy_pair, double, refresh
from qwen import MODEL, MATRICES, Weights, Tokenizer, forward, positions, rms
from experiment import adam_step
from examples import FACTS
from prepare import batch, prose
from orders import orders

model = Path(sys.argv[1]) if len(sys.argv)>1 else MODEL
store = Weights(model)
with store.file.open("rb") as f:
    assert hashlib.file_digest(f,"sha256").hexdigest()=="f47f71177f32bcd101b7573ec9171e6a57f4f4d31148d38e382306f42996874b"
tok = Tokenizer.from_file(str(model/"tokenizer.json"))


def hidden(pair, group):
    x, idx = group
    h = double(x, pair)
    return rms(h[idx[0], idx[1]], score.norm)


def encode(groups):
    emb = store.get("model.embed_tokens")
    hidden = {name: (emb[ids],idx) for name,(ids,idx) in groups.items()}
    del emb
    for i in range(26):
        w = store.block(i)
        for h,idx in hidden.values():
            for j in range(0,len(h),96):
                h[j:j+96] = forward(h[j:j+96], w)
    return hidden

def fit(method, lr, train, history):
    pair = copy_pair(score.base)
    m, v = [[{k:np.zeros_like(w[k]) for k in MATRICES} for w in pair] for _ in range(2)]
    X, I = train
    for t in range(36):
        j = 16*t
        idx = I[:,j:j+16].copy()
        idx[0] -= j
        loss, grad = score.train(X[j:j+16],idx,pair)
        np.testing.assert_allclose(loss,history[t],rtol=.001,atol=.0001)
        for layer,w in enumerate(pair):
            for key in MATRICES:
                step = adam_step(grad[layer][key],m[layer][key],v[layer][key],t+1,lr)
                w[key] += proj[layer](key,step) if method=="sst90" else step
        if (t+1)%12==0:
            print("  step", t+1, "batch loss", round(loss,7), flush=True)
    return pair

def run(rep):
    root = cases/"results"/("repeat" if rep else "")
    measurements = json.loads((root/"test.json").read_text())
    validation = json.loads((root/"validation.json").read_text())
    rows = orders(rep)
    print("Mapping", 1+int(rep), "computing frozen features", flush=True)
    data = encode({"train":batch(tok,rows["train"]), "new":batch(tok,rows["test"])})
    data.update(fixed)
    targets = data["facts"][1][2]
    old = (np.array(measurements["base"]["facts"]["pred"])==targets)
    code = np.unique(data["new"][1][2])
    assert old.sum()==19 and len(code)==4
    for method in ("sft","sst90"):
        lr = min(z["lr"] for z in validation if z["method"]==method and z["step"]==36 and z["new_acc"]==1.)
        label = f"{method}-{lr}"
        print(label,flush=True)
        history = [loss for z in validation if z["method"]==method and z["lr"]==lr for loss in z["batch_loss"]]
        pair = fit(method,lr,data["train"],history)
        bias = (score.measure(pair,data["olddev"])[1] - dev_base).mean(axis=0,dtype=np.float64)
        # Form d after the final RMS normalization, before the frozen vocabulary head.
        diff = hidden(pair,data["olddev"]) - hidden(score.base,data["olddev"])
        assert diff.shape == (68,1024)
        d = diff.mean(axis=0,dtype=np.float64).astype(np.float32)
        assert d.nbytes == 4096
        print("hidden correction",d.nbytes,"bytes")
        for key in ["new","facts","old"]:
            report, z = score.measure(pair,data[key])
            ref = measurements[label][key]
            assert ref["truth"]==report["truth"]
            assert ref["pred"]==report["pred"]
            np.testing.assert_allclose(report["nll"], ref["nll"],rtol=1e-3,atol=1e-3)
            y = data[key][1][2]
            # Compare two routes to the calibrated distribution on every test row.
            logits = (hidden(pair,data[key])-d) @ score.vocab.T
            adjusted = logits - np.logaddexp.reduce(logits.astype(float),axis=1)[:,None]
            ref_scores = z-bias
            ref_scores -= np.logaddexp.reduce(ref_scores,axis=1)[:,None]
            # Record rounding effects as well as the discrete decision. Close
            # log probabilities of very unlikely tokens can differ in float32.
            logerr = np.max(np.abs(adjusted-ref_scores))
            tv = np.abs(np.exp(adjusted)-np.exp(ref_scores)).sum(axis=1).max()/2
            print(key,"max |log p change| between implementations",f"{logerr:.3g}",
                  "max total variation",f"{tv:.3g}")
            assert np.isfinite(logerr) and tv<.001
            assert np.array_equal(adjusted.argmax(1), ref_scores.argmax(1))
            choices = []
            for name,zc in [("raw",z),("adjusted",adjusted)]:
                winner = zc.argmax(axis=1)
                hits = winner==y
                choices.append(winner)
                if key=="old":
                    zn = zc - np.logaddexp.reduce(zc.astype(float), axis=1)[:,None]
                    kl = (np.exp(old_base)*(old_base-zn)).sum(axis=1,dtype=float).mean()
                    print(key,name,"KL",round(kl,5))
                if key=="facts":
                    expected = {(False,"sft"):(8,17),(False,"sst90"):(18,18),
                                (True,"sft"):(14,18),(True,"sst90"):(18,19)}
                    assert (old&hits).sum() == expected[rep,method][int(name=="adjusted")]
                    print(key,name,"kept",int((old&hits).sum()),"total",int(hits.sum()),"lost to bay codes",int((old&~hits&np.isin(winner,code)).sum()))
                if key=="new":
                    assert hits.sum()==len(y)==128
                    print(key,name,"hits",int(hits.sum()),"of",len(y))
            if key=="facts":
                fails = [old & (winner!=y) for winner in choices]
                print("recovered", [FACTS[i][1] for i in np.flatnonzero(fails[0]&~fails[1])],
                      "new losses", [FACTS[i][1] for i in np.flatnonzero(~fails[0]&fails[1])])
        print("Raw predictions match the saved run. Both corrections agree.",flush=True)

fixed = encode({"facts":positions(tok,"facts"),"old":positions(tok,"prose"),"olddev":prose(tok)})
score = Score(store)
dev_base = score.measure(score.base,fixed["olddev"])[1]
old_base = score.measure(score.base,fixed["old"])[1]
proj = refresh(score.base,.90)
for flag in [False,True]:
    run(flag)
