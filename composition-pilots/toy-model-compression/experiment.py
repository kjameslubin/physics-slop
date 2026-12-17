"""Run the TinyStories compression experiment on CPU. All output paths are relative."""
import os
for key in ("VECLIB_MAXIMUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "OMP_NUM_THREADS"):
    os.environ[key] = "1"
import argparse
import csv
import hashlib
import json
import re
import time
from pathlib import Path
import numpy as np

VOCAB = " abcdefghijklmnopqrstuvwxyz.,!?'"
V, C, D = len(VOCAB), 12, 16
WIDTHS = (256, 192, 128, 64, 32, 16)
SEEDS = (17, 29, 43)
NTRAIN, NTEST = 1_572_864, 262_144
BATCH, EPOCHS = 512, 3
REV = 'f54c09fd23315a6f9c86f9dc80f725de7d8f9c64'
DEFAULT_DATA = (Path.home()/".cache"/"huggingface"/"hub"/"datasets--roneneldan--TinyStories"/"snapshots"/REV/"data")
FILES = ("train-00000-of-00004-2d5a1467fff1081b.parquet", "validation-00000-of-00001-869c898b519ad725.parquet")
LUT = bytes(VOCAB.index(chr(i)) if chr(i) in VOCAB else 0 for i in range(256))
CLEAN = bytes(i if chr(i) in VOCAB else 32 for i in range(256))

def normalize(text):
    text = re.sub(r"[^\x00-\x7f]", " ", text.lower().replace("’", "'")).encode("ascii")
    return b' '.join(text.translate(CLEAN).split()).translate(LUT)

def windows(path, n, rng, excluded):
    import pyarrow.parquet as pq
    parts, used = [], set()
    for batch in pq.ParquetFile(path).iter_batches(batch_size=128, columns=['text']):
        for s in batch.column(0).to_pylist():
            a = normalize(s)
            if len(a) <= C or a in excluded or a in used:
                continue
            used.add(a)
            parts.append(np.lib.stride_tricks.sliding_window_view(np.frombuffer(a, 'u1'), C+1))
        if sum(map(len, parts)) >= n:
            rows = np.concatenate(parts)
            return rows[rng.choice(len(rows), n, replace=False)], used
    raise ValueError('Insufficient stories')

def data(directory):
    assert normalize(VOCAB) == bytes(range(1,V))
    assert normalize("“Hi!” she’s here.") == b"hi! she's here.".translate(LUT)
    assert normalize("Jim's   kite!\nMom?") == b"jim's kite! mom?".translate(LUT)
    rng = np.random.default_rng(702)
    train, seen = windows(directory/FILES[0], NTRAIN, rng, set())
    test, held = windows(directory/FILES[1], NTEST, rng, seen)
    assert not (seen & held)
    meta = dict(train_stories=len(seen), test_stories=len(held), train_windows=len(train), test_windows=len(test),
                sha256_train=hashlib.sha256(train).hexdigest(), sha256_test=hashlib.sha256(test).hexdigest())
    print(meta, flush=True)
    return train, test, meta

def init(seed, width=256):
    rng = np.random.default_rng(seed)
    def weights(a,b,sd):
        return rng.normal(0,sd,(a,b)).astype('f')
    return [weights(V,D,.2), weights(C*D,width,np.sqrt(2/(C*D))), np.zeros(width,'f'),
            weights(width,V,np.sqrt(1/width)), np.zeros(V,'f')]

def activations(p, x):
    emb, w, b, out, bias = p
    features = emb[x].reshape(len(x),C*D)
    hidden = np.maximum(features @ w + b, 0)
    return features, hidden, hidden @ out + bias

def predict(p,x):
    return activations(p,x)[2].argmax(axis=1)

def gradients(p, batch):
    x, y = batch[:,:C], batch[:,C]
    features, h, logits = activations(p,x)
    prob = np.exp(logits - logits.max(axis=1,keepdims=True))
    prob /= prob.sum(axis=1,keepdims=True)
    prob[np.arange(len(y)), y] -= 1
    prob /= len(y)
    dh = (prob @ p[3].T)*(h>0)
    de = (dh @ p[1].T).reshape(-1,D)
    ix = (x.astype('i').reshape(-1,1)*D + np.arange(D,dtype='i')).ravel()
    demb = np.bincount(ix, weights=de.ravel(), minlength=V*D).reshape(V,D).astype('f')
    return (demb, features.T @ dh, dh.sum(0), h.T @ prob, prob.sum(0))

def fit(p, train, seed, epochs, lr):
    rng = np.random.default_rng(seed)
    m = [np.zeros_like(w) for w in p]
    v = [np.zeros_like(w) for w in p]
    steps = epochs * (len(train)//BATCH)
    t = 0
    for epoch in range(epochs):
        for batch in train[rng.permutation(len(train))].reshape(-1,BATCH,C+1):
            t += 1
            rate = lr*(.15+.85*(1+np.cos(np.pi*t/steps))/2)
            alpha = np.float32(rate*np.sqrt(1-.999**t)/(1-.9**t))
            for w, g, mt, vt in zip(p, gradients(p,batch), m, v):
                mt *= .9
                mt += .1*g
                vt *= .999
                vt += .001*g*g
                w -= alpha*mt/(np.sqrt(vt)+1e-8)
        assert all(np.isfinite(a).all() for a in p)

def rank_units(p,train):
    # RMS activation times the L2 norm of the outgoing weights, on training data only.
    sq = np.zeros(len(p[2]))
    for batch in np.split(train[:32768],32):
        h = activations(p,batch[:,:C])[1]
        sq += np.sum(h*h,axis=0,dtype='d')
    return np.argsort(-np.sqrt(sq/32768)*np.linalg.norm(p[3],axis=1))

def prune(p, order, k):
    keep = np.sort(order[:k])
    return [a.copy(order='C') for a in (p[0], p[1][:,keep], p[2][keep], p[3][keep], p[4])]

def pack(p,int8=False):
    blocks = []
    for a in p:
        if int8:
            scale = np.float32(np.max(np.abs(a))/127) or np.float32(1)
            blocks.append(np.array(scale,dtype='<f4').tobytes())
            blocks.append(np.rint(a/scale).clip(-127,127).astype('i1').tobytes())
        else:
            blocks.append(a.astype('<f4',copy=False).tobytes())
    return b''.join(blocks)

def unpack(blob, k, int8=False):
    offset, p = 0, []
    for shape in [(V,D),(C*D,k),(k,),(k,V),(V,)]:
        if int8:
            scale = np.frombuffer(blob,dtype='<f4',count=1,offset=offset)[0]
            offset += 4
        a = np.frombuffer(blob,dtype='i1' if int8 else '<f4',count=int(np.prod(shape)),offset=offset)
        offset += a.nbytes
        p.append((a.astype('f')*scale if int8 else a.copy()).reshape(shape))
    assert offset == len(blob)
    return p

def evaluate(p,test):
    nll, correct = 0., 0
    for b in np.split(test,len(test)//1024):
        y = b[:,C]
        z = activations(p,b[:,:C])[2].astype('d')
        correct += int(np.sum(z.argmax(1)==y))
        z -= z.max(1,keepdims=True)
        nll += np.sum(np.log(np.exp(z).sum(1))-z[np.arange(len(y)),y])
    return dict(correct=correct,accuracy_pct=100*correct/len(test),bits_per_char=float(nll/len(test)/np.log(2)))

def run(seed,train,test,root):
    start = time.monotonic()
    folder = root/f'seed-{seed}'
    folder.mkdir(exist_ok=True)
    results = []
    def save(p,label):
        k = len(p[2])
        int8 = label == 'int8'
        dest = folder/f'{label}-{k}.bin'
        dest.write_bytes(pack(p,int8))
        readback = unpack(dest.read_bytes(),k,int8)
        if not int8:
            assert all(np.array_equal(a,b) for a,b in zip(p,readback))
        n = sum(a.size for a in p)
        size = dest.stat().st_size
        assert size == (n+20 if int8 else 4*n)
        row = dict(seed=seed,stage=label,width=k,parameters=n,bytes=size,**evaluate(readback,test))
        results.append(row)
        print(f"{time.monotonic()-start:5.1f}s   {seed}  {label:9s}  {k:3d}  {size:6d} B  {row['accuracy_pct']:.3f}%  {row['bits_per_char']:.4f} bpc",flush=True)
    full = init(seed)
    fit(full,train,seed+1,EPOCHS,.004)
    save(full,'original')
    save(full,'int8')
    order = rank_units(full,train)
    for k in WIDTHS:
        small = prune(full,order,k)
        if k != WIDTHS[0]:
            save(small,'pruned')
        fit(small,train,seed+2,1,.002)
        save(small,'continued' if k==WIDTHS[0] else 'tuned')
    write_csv(folder/'metrics.csv',results)
    return results

def write_csv(path,rows):
    with path.open('w', newline='') as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)

def main():
    import pyarrow
    cli = argparse.ArgumentParser()
    cli.add_argument('--data',type=Path,default=DEFAULT_DATA)
    cli.add_argument('--output',type=Path,default=Path('results'))
    args = cli.parse_args()
    args.output.mkdir(exist_ok=True,parents=True)
    train,test,meta = data(args.data)
    meta.update(dict(seeds=SEEDS, numpy=np.__version__, pyarrow=pyarrow.__version__,revision=REV,
                     files=FILES,vocabulary=VOCAB,context=C,embedding=D,epochs=EPOCHS,batch=BATCH))
    (args.output/'setup.json').write_text(json.dumps(meta,indent=2)+'\n')
    results = []
    for seed in SEEDS:
        results.extend(run(seed,train,test,args.output))
    write_csv(args.output/'metrics.csv',results)

if __name__ == '__main__':
    main()
