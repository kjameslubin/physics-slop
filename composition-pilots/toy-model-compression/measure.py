"""Cross-check the saved models, add two storage formats, and measure CPU prediction speed."""
import experiment as e
from experiment import np, C, D, V, SEEDS, WIDTHS, Path
from time import perf_counter_ns
import csv
import json
import argparse

def encode(p, bits):
    parts = []
    qmax = 2**(bits-1)-1
    for a in p:
        scale = np.float32(np.max(np.abs(a))/qmax) or np.float32(1)
        parts.append(np.array(scale,dtype='<f4').tobytes())
        q = np.rint(a.ravel()/scale).clip(-qmax,qmax)
        if bits == 4:
            q = (q.astype('i1').view('u1') & 15)
            assert len(q)%2 == 0
            parts.append((q[::2] | (q[1::2]<<4)).tobytes())
        else:
            parts.append(q.astype('<i2' if bits == 16 else 'i1').tobytes())
    return b''.join(parts)

def decode(blob, bits, width=256):
    out, pos = [], 0
    for a in e.init(0,width):
        scale = np.frombuffer(blob,dtype='<f4',count=1,offset=pos)[0]
        pos += 4
        if bits == 4:
            b = np.frombuffer(blob,dtype='u1',count=a.size//2,offset=pos)
            q = np.empty(a.size, dtype='i1')
            q[::2], q[1::2] = b & 15, b >> 4
            q[q>=8] -= 16
        else:
            q = np.frombuffer(blob,dtype='<i2' if bits==16 else 'i1',count=a.size,offset=pos)
        pos += a.size*bits//8
        out.append(q.astype('f').reshape(a.shape)*scale)
    assert pos == len(blob)
    return out

def check_gradient(batch):
    p = [v.astype('d') for v in e.init(103,16)]
    gs = e.gradients(p,batch)
    def cost():
        z = e.activations(p,batch[:,:C])[-1]
        return (np.log(np.exp(z).sum(1))-z[np.arange(len(z)),batch[:,C]]).mean()
    rng = np.random.default_rng(325)
    for w,g in zip(p,gs):
        direction = rng.normal(size=w.shape)
        direction /= np.linalg.norm(direction)
        orig = w.copy()
        epsilon = 1e-6
        w[:] = orig+epsilon*direction
        hi = cost()
        w[:] = orig-epsilon*direction
        lo = cost()
        w[:] = orig
        assert np.isclose((hi-lo)/(2*epsilon),np.sum(g*direction),atol=1e-7)

def speed(root, test):
    # Each timed block has the same prebuilt input batches and includes argmax.
    cfgs = [('original',256)]+[('tuned',k) for k in WIDTHS[1:]]+[(f'int{bits}',256) for bits in (16,8,4)]
    cfgs += [('mixed16',128),('mixed8',128)]
    models = {}
    for seed in SEEDS:
        for stage,k in cfgs:
            blob = (root/f'seed-{seed}'/f'{stage}-{k}.bin').read_bytes()
            if stage.startswith('mixed'):
                models[seed,stage,k] = decode(blob,int(stage[5:]),k)
            else:
                models[seed,stage,k] = decode(blob,int(stage[3:])) if stage.startswith('int') else e.unpack(blob,k)
    rng = np.random.default_rng(3210)
    raw = []
    for batch, calls in ((1,1600),(256,128)):
        cases = list(models)
        batches = np.ascontiguousarray(test[:batch*128,:C]).reshape(-1,batch,C)
        xs = (list(batches)*((calls+127)//128))[:calls]
        for p in models.values():
            for x in xs[:24]:
                e.predict(p,x)
        for trial in range(15):
            rng.shuffle(cases)
            for key in cases:
                seed,stage,k = key
                p = models[key]
                t0 = perf_counter_ns()
                for x in xs:
                    e.predict(p,x)
                elapsed = perf_counter_ns()-t0
                raw.append(dict(seed=seed, stage=stage, width=k, batch=batch, trial=trial,
                                calls=calls, us_per_call=elapsed/1000/calls))
    e.write_csv(root/'timings.csv',raw)
    return raw

def checks(root,directory):
    train,test,meta = e.data(directory)
    saved = json.loads((root/'setup.json').read_text())
    assert all(saved[k]==v for k,v in meta.items())
    alphabet = set(e.VOCAB)
    assert set(train.ravel())==set(test.ravel())==set(range(V))
    ref = " Jim's   little friend, Éva, didn't say “Hello!”\nMom? "
    cleaned = ' '.join(''.join(c if c in alphabet else ' ' for c in ref.lower()).split())
    assert ''.join(e.VOCAB[i] for i in e.normalize(ref)) == cleaned
    check_gradient(train[:32])
    with (root/'metrics.csv').open() as f:
        metrics = list(csv.DictReader(f))
    for row in metrics:
        for key in ['seed','width','parameters','bytes','correct']:
            row[key] = int(row[key])
        for key in ['accuracy_pct','bits_per_char']:
            row[key] = float(row[key])
    assert len(metrics) == len(SEEDS)*(1+2*len(WIDTHS))
    for seed in SEEDS:
        folder = root/f'seed-{seed}'
        full = e.unpack((folder/'original-256.bin').read_bytes(),256)
        half = e.unpack((folder/'tuned-128.bin').read_bytes(),128)
        for source, bits in ((full,16),(full,8),(full,4),(half,16),(half,8)):
            k = len(source[2])
            stage = ('int' if k==256 else 'mixed')+str(bits)
            blob = encode(source,bits)
            dest = folder/f'{stage}-{k}.bin'
            if stage == 'int8':
                assert blob == dest.read_bytes()
            else:
                dest.write_bytes(blob)
            quant = decode(dest.read_bytes(),bits,k)
            for w,q in zip(source,quant):
                assert np.max(np.abs(w-q)) <= np.max(np.abs(w))/(2**(bits-1)-1)*.501
            if stage != 'int8':
                metrics.append(dict(seed=seed,stage=stage,width=k,parameters=sum(a.size for a in source),
                    bytes=dest.stat().st_size,**e.evaluate(quant,test)))
        order = e.rank_units(full,train)
        for row in [r for r in metrics if r['seed']==seed]:
            stage, k = row['stage'], row['width']
            blob = (folder/f'{stage}-{k}.bin').read_bytes()
            assert len(blob) == row['bytes'] and row['parameters']==V*D+(C*D+V+1)*k+V
            if stage=='pruned':
                assert e.pack(e.prune(full,order,k)) == blob
            if stage.startswith(('int','mixed')):
                bits = int(stage[3:] if stage.startswith('int') else stage[5:])
                assert len(blob) == row['parameters']*bits//8 + 20
                p = decode(blob,bits,k)
            else:
                p = e.unpack(blob,k)
            assert sum(int(np.sum(e.predict(p,b[:,:C])==b[:,C])) for b in np.split(test,256)) == row['correct']
            assert np.isclose(row['accuracy_pct'],100*row['correct']/len(test))
    e.write_csv(root/'all-metrics.csv',metrics)
    return metrics,test

def summarize(root,metrics,raw):
    out = []
    for stage,k in dict.fromkeys((r['stage'],r['width']) for r in metrics):
        same = [r for r in metrics if r['stage']==stage and r['width']==k]
        assert sorted(r['seed'] for r in same)==list(SEEDS)
        acc = np.array([r['accuracy_pct'] for r in same])
        row = dict(stage=stage,width=k,parameters=same[0]['parameters'],bytes=same[0]['bytes'],
                   mean_accuracy_pct=acc.mean(),min_pct=acc.min(),max_pct=acc.max(),
                   mean_bits_per_char=np.mean([r['bits_per_char'] for r in same]))
        for batch in (1,256):
            us = [r['us_per_call'] for r in raw if r['stage']==stage and r['width']==k and r['batch']==batch]
            for name,q in zip(('q25','median','q75'),(.25,.5,.75)):
                row[f'b{batch}_{name}_us'] = float(np.quantile(us,q)) if us else None
        out.append(row)
        timing = f"{row['b1_median_us']:5.2f} / {row['b256_median_us']:6.2f} us" if row['b1_median_us'] else 'untimed'
        print(f"{stage:9s} {k:3d} {row['bytes']:6d} B  {acc.mean():6.3f}% [{acc.min():.3f},{acc.max():.3f}] {row['mean_bits_per_char']:.4f} bpc   {timing}")
    e.write_csv(root/'summary.csv',out)

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--data',type=Path,default=e.DEFAULT_DATA)
    parser.add_argument('--output',type=Path,default=Path('results'))
    args = parser.parse_args()
    metrics,test = checks(args.output,args.data)
    print('Model, data, gradient and accuracy checks passed.',flush=True)
    summarize(args.output,metrics,speed(args.output,test))
