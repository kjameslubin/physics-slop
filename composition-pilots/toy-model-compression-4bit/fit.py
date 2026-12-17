"""Four passes and identical final 4-bit storage. Change the first quantized step."""
from pathlib import Path
import sys, argparse, time
HERE=Path(__file__).resolve().parent
TRAINING=HERE.parent/'toy-model-compression-training'
sys.path.insert(0,str(TRAINING))
from train import e, r, np, training_data, BASE, sha
STEPS=e.NTRAIN//e.BATCH
EARLY={1,2,4,8,16,32,64,128,256}

def one(train,seed,delay,root):
    folder=root/f'seed-{seed}'
    folder.mkdir(parents=True,exist_ok=True)
    start=time.perf_counter()
    params=e.init(seed)
    refdir=BASE/'results'/f'seed-{seed}'
    reference=TRAINING/'results'/f'seed-{seed}'/'aware_table4-256.bin'
    original=e.gradients
    step=0
    calls=0
    refresh=0
    tables=None
    def calc(weights,batch):
        nonlocal step,calls,tables,refresh
        offset=step-delay*STEPS
        if offset>=0:
            if step==3*STEPS or (step<3*STEPS and (offset in EARLY or offset%512==0)):
                tables=r.choose_tables(weights)
                refresh+=1
            assert tables is not None
            weights=r.lookup(weights,tables)
            if calls==0 or step%STEPS==0:
                assert all(len(np.unique(a))<=16 for a in weights)
            calls+=1
        step+=1
        return original(weights,batch)
    e.gradients=calc
    try:
        e.fit(params,train,seed+1,3,.004)
        if delay>=3 and seed in e.SEEDS:
            assert e.pack(params)==(refdir/'original-256.bin').read_bytes()
        e.fit(params,train,seed+2,1,.002)
    finally:
        e.gradients=original
    assert step==4*STEPS and calls==(4-delay)*STEPS
    if delay==4:
        assert e.pack(params)==(refdir/'continued-256.bin').read_bytes()
        tables=r.choose_tables(params)
        refresh+=1
    blob=r.table_encode(params,tables)
    if delay==3 and seed in e.SEEDS:
        assert blob==reference.read_bytes()
    path=folder/f'full-{delay}.bin'
    path.write_bytes(blob)
    assert len(blob)==29232 and blob==path.read_bytes()
    row=dict(seed=seed,full_passes=delay,quantized_passes=4-delay,bytes=len(blob),
             updates=step,quantized_updates=calls,table_fits=refresh,sha256=sha(blob),
             elapsed_s=round(time.perf_counter()-start,3))
    print(seed,delay,'full passes',calls,'quantized steps',row['elapsed_s'],'s',flush=True)
    return row

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('seed',type=int,choices=e.SEEDS)
    parser.add_argument('--out',type=Path,default=HERE/'results')
    args=parser.parse_args()
    train=training_data()
    rows=[one(train,args.seed,d,args.out) for d in [0,3,4,2,1]]
    e.write_csv(args.out/f'seed-{args.seed}'/'runs.csv',rows)
