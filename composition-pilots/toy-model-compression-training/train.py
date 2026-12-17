"""Reproduce the parent, then compare equal-width 8-bit learners without using evaluation scores."""
import argparse
import hashlib
import json
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = HERE.parent/'toy-model-compression'
REVIEW = HERE.parent/'toy-model-compression-review'
sys.path[:0] = [str(BASE), str(REVIEW)]
import experiment as e
from experiment import np
import review as r

WIDTHS = (128, 64, 32)
FRESH_HASH = 'b80159fc65f412e49a4767ef55cf8645fe4da1356468c48f4309cc43a91f9a10'
SETUP = json.loads((BASE/'results'/'setup.json').read_text())

def sha(b):
    return hashlib.sha256(b).hexdigest()

def training_data():
    a,seen = e.windows(e.DEFAULT_DATA/e.FILES[0], e.NTRAIN,np.random.default_rng(702),set())
    assert sha(a)==SETUP['sha256_train'] and len(seen)==SETUP['train_stories']
    return a

def training(seed, root):
    train = training_data()
    ref = BASE/'results'/f'seed-{seed}'
    out = root/f'seed-{seed}'
    out.mkdir(exist_ok=True,parents=True)
    records = []
    def clock():
        return np.array([time.perf_counter(),time.process_time()])
    def record(method,w,blob,start_width,initial_epochs,elapsed):
        path = out/f'{method}-{w}.bin'
        path.write_bytes(blob)
        assert blob == path.read_bytes()
        # Forward and backward each evaluate the input and output matrices.
        # Training uses three matrix products per layer: forward, input and weight gradients.
        macs = 3*(e.C*e.D+e.V)*len(train)*(start_width*initial_epochs+w)
        rows = len(train)*(initial_epochs+1)
        records.append(dict(seed=seed,method=method,width=w,start_width=start_width,
                            initial_passes=initial_epochs,final_passes=1,training_examples=rows,
                            steps=rows//e.BATCH,dense_training_macs=macs,bytes=len(blob),
                            wall_s=round(float(elapsed[0]),4),cpu_s=round(float(elapsed[1]),4),sha256=sha(blob)))
        print(seed,method,w,len(blob),'bytes',round(elapsed[0],2),'s',flush=True)
    t = clock()
    parent = e.init(seed)
    e.fit(parent,train,seed+1,3,.004)
    prior = clock()-t
    assert e.pack(parent)==(ref/'original-256.bin').read_bytes()
    t = clock()
    order = e.rank_units(parent,train)
    rank_time = clock()-t
    for w in WIDTHS:
        for method,start,passes in [('pruned',256,3),('same_data',w,3),('same_macs',w,768//w)]:
            t = clock()
            if method == 'pruned':
                p = e.prune(parent,order,w)
                overhead = prior+rank_time
            else:
                p = e.init(seed,w)
                e.fit(p,train,seed+1,passes,.004)
                overhead = np.zeros(2)
            e.fit(p,train,seed+2,1,.002)
            raw = e.pack(p,True)
            elapsed = clock()-t+overhead
            if method == 'pruned':
                assert e.pack(p)==(ref/f'tuned-{w}.bin').read_bytes()
                if w==128:
                    assert raw==(ref/'mixed8-128.bin').read_bytes()
            assert len(raw)==e.V*e.D+(e.C*e.D+e.V+1)*w+e.V+20
            record(method,w,raw,start,passes,elapsed)
        a,b,c=records[-3:]
        assert a['bytes']==b['bytes']==c['bytes']
        assert a['dense_training_macs']==c['dense_training_macs']
        assert a['training_examples']==b['training_examples']
    t=clock()
    tables=r.choose_tables(parent)
    adapted=r.adapt(parent,lambda weights:r.lookup(weights,tables),train,seed)
    raw=r.table_encode(adapted,tables)
    record('aware_table4',256,raw,256,3,clock()-t+prior)
    e.write_csv(out/'training.csv',records)

if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('seed',type=int,choices=e.SEEDS)
    cli.add_argument('--out',type=Path,default=HERE/'results')
    args=cli.parse_args()
    training(args.seed,args.out)
