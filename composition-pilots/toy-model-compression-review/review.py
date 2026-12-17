"""Run from the original toy-model-compression directory with NumPy and PyArrow.
Read checkpoints and cached data. Write per-seed results on stdout.
"""
import sys, csv, json, hashlib
from pathlib import Path
sys.path.insert(0, str(Path.cwd()))
import experiment as e
from experiment import np
import measure as m

def choose_steps(p):
    # Select one scale per tensor using only the weights in the checkpoint.
    result=[]
    for a in p:
        def loss(s):
            return np.mean((s*np.clip(np.rint(a/s), -7, 7) - a)**2)
        candidates = np.linspace(.2, 1., 161, dtype='f')*(np.max(np.abs(a))/7)
        result.append(min(candidates, key=loss))
    return result

def grid(p, steps):
    return [s*np.clip(np.rint(a/s), -7, 7) for a,s in zip(p, steps)]

def pack_pairs(codes):
    c=codes.ravel().astype('i1').view('u1') & 15
    return (c[::2] | (c[1::2]<<4)).tobytes()

def store4(p, steps):
    parts=[]
    for a,s in zip(p,steps):
        parts.extend([np.array(s,dtype='<f4').tobytes(),pack_pairs(np.clip(np.rint(a/s),-7,7))])
    blob=b''.join(parts)
    assert len(blob)==29092
    assert all(np.array_equal(x,y) for x,y in zip(m.decode(blob,4),grid(p,steps)))
    return blob

def choose_tables(p):
    # Lloyd's algorithm fits 16 levels for each array. Each table takes 32 bytes.
    tables=[]
    for a in p:
        x=a.ravel().astype('d')
        t=x.std()*np.linspace(-2.75,2.75,16)
        for _ in range(100):
            idx=np.searchsorted((t[:-1]+t[1:])/2,x)
            count=np.bincount(idx,minlength=16)
            means=np.bincount(idx,weights=x,minlength=16)/count.clip(1)
            next_t=np.where(count,means,t)
            if np.array_equal(t,next_t):
                break
            t=next_t
        tables.append(np.sort(t).astype('<f2').astype('f'))
    return tables

def index(a,t):
    return np.searchsorted((t[:-1]+t[1:])/2,a)

def lookup(p,tables):
    return [t[index(a,t)] for a,t in zip(p,tables)]

def table_encode(p,tables):
    parts=[]
    for a,t in zip(p,tables):
        parts.extend([t.astype('<f2').tobytes(),pack_pairs(index(a,t))])
    blob=b''.join(parts)
    assert len(blob)==29232
    assert all(np.array_equal(x,y) for x,y in zip(table_decode(blob),lookup(p,tables)))
    return blob

def table_decode(blob):
    result=[]
    pos=0
    for a in e.init(0):
        t=np.frombuffer(blob,dtype='<f2',offset=pos,count=16).astype('f')
        pos+=32
        packed=np.frombuffer(blob,dtype='u1',offset=pos,count=a.size//2)
        pos+=a.size//2
        index=np.stack((packed&15, packed>>4),axis=1).reshape(a.shape)
        result.append(t[index])
    assert pos==len(blob)
    return result

def adapt(p, quantize, train, seed):
    # Model calculations use quantized weights. Updates use a full precision copy.
    # The straight-through estimator treats rounding as the identity for gradients.
    q=[a.copy() for a in p]
    original=e.gradients
    try:
        e.gradients=lambda weights,batch: original(quantize(weights),batch)
        e.fit(q,train,seed+2,1,.002)
    finally:
        e.gradients=original
    return q

def data(saved):
    rng=np.random.default_rng(702)
    train,seen=e.windows(e.DEFAULT_DATA/e.FILES[0],e.NTRAIN,rng,set())
    val=e.DEFAULT_DATA/e.FILES[1]
    test,held=e.windows(val,e.NTEST,rng,seen)
    assert hashlib.sha256(train).hexdigest()==saved['sha256_train']
    assert hashlib.sha256(test).hexdigest()==saved['sha256_test']
    fresh,extra=e.windows(val,e.NTEST,rng,seen|held)
    assert not (seen&held or (seen|held)&extra)
    print('New stories',len(extra),'New sample SHA256',hashlib.sha256(fresh).hexdigest(),file=sys.stderr)
    return train,{'original':test,'fresh':fresh}

def main():
    root=Path('results')
    train,tests=data(json.loads((root/'setup.json').read_text()))
    with (root/'all-metrics.csv').open() as f:
        scores={(int(r['seed']), r['stage']):r for r in csv.DictReader(f) if r['stage'] in ('original','int8','int4','mixed8','continued')}
    out=csv.writer(sys.stdout,lineterminator='\n')
    out.writerow(['sample','seed','method','bytes','correct','accuracy_pct','bits_per_character','changed_best_guess','lost_correct','gained_correct'])
    for seed in e.SEEDS:
        dr=root/f'seed-{seed}'
        def read(name,width=256):
            return (dr/f'{name}-{width}.bin').read_bytes()
        p=e.unpack(read('original'),256)
        steps=choose_steps(p)
        tables=choose_tables(p)
        def guesses(w,test):
            return np.concatenate([e.predict(w,b[:,:e.C]) for b in np.split(test,256)])
        refs={k:guesses(p,v) for k,v in tests.items()}
        def report(name,blob,bits=32,width=256):
            if bits=='table':
                w=table_decode(blob)
            else:
                w=e.unpack(blob,width) if bits==32 else m.decode(blob,bits,width)
            for sample,test in tests.items():
                ref=refs[sample]
                r=e.evaluate(w,test)
                pred=guesses(w,test)
                y=test[:,e.C]
                assert r['correct']==np.sum(pred==y)
                if sample=='original' and (seed,name) in scores:
                    row=scores[seed,name]
                    assert r['correct']==int(row['correct']) and len(blob)==int(row['bytes'])
                    assert abs(r['bits_per_char']-float(row['bits_per_char']))<1e-6
                out.writerow([sample,seed,name,len(blob),r['correct'],r['accuracy_pct'],r['bits_per_char'],
                              np.sum(ref!=pred),np.sum((ref==y)&(pred!=y)),np.sum((ref!=y)&(pred==y))])
        report('original',read('original'))
        report('int8',read('int8'),8)
        report('int4',read('int4'),4)
        report('mixed8',read('mixed8',128),8,128)
        report('continued',read('continued'))
        report('int4_mse',store4(p,steps),4)
        continued=e.unpack(read('continued'),256)
        report('continued_int4_mse',store4(continued,choose_steps(continued)),4)
        report('aware_int4_mse',store4(adapt(p,lambda w:grid(w,steps),train,seed),steps),4)
        report('table4',table_encode(p,tables),'table')
        report('aware_table4',table_encode(adapt(p,lambda w:lookup(w,tables),train,seed),tables),'table')
        print('Complete',seed,file=sys.stderr)

if __name__=='__main__':
    main()
