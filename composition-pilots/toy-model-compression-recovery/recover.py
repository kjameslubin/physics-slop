"""Recover using only compressed model inputs. Run from this directory."""
from pathlib import Path
import sys, csv, json, hashlib, argparse
HERE=Path(__file__).resolve().parent
BASE=HERE.parent/'toy-model-compression'
REVIEW=HERE.parent/'toy-model-compression-review'
SMALL=HERE.parent/'toy-model-compression-training'
sys.path[:0]=[str(BASE),str(REVIEW)]
import experiment as e
from experiment import np
import measure, review

def data():
    rng=np.random.default_rng(702)
    trainfile,valfile=[e.DEFAULT_DATA/f for f in e.FILES]
    train,seen=e.windows(trainfile,e.NTRAIN,rng,set())
    test,held=e.windows(valfile,e.NTEST,rng,seen)
    fresh,extra=e.windows(valfile,e.NTEST,rng,seen|held)
    new,newseen=e.windows(trainfile,e.NTRAIN,rng,seen|held|extra)
    assert not (newseen & (seen|held|extra))
    setup=json.loads((BASE/'results'/'setup.json').read_text())
    assert hashlib.sha256(train).hexdigest()==setup['sha256_train']
    assert hashlib.sha256(test).hexdigest()==setup['sha256_test']
    assert hashlib.sha256(fresh).hexdigest()=='b80159fc65f412e49a4767ef55cf8645fe4da1356468c48f4309cc43a91f9a10'
    print('New training pool',len(newseen),hashlib.sha256(new).hexdigest(),flush=True)
    return {'same':train,'new':new},{'original':test,'fresh':fresh}

def widen(p,seed):
    emb,w,b,out,bias=p
    # New hidden neurons receive random inputs and contribute zero to every output.
    random_inputs=e.init(10000+seed,128)[1]
    return [emb.copy(),np.concatenate([w,random_inputs],axis=1),np.r_[b,np.zeros_like(b)],
            np.vstack([out,np.zeros_like(out)]),bias.copy()]

def load(seed):
    # These three files are the complete list of model inputs.
    d=SMALL/'results'/f'seed-{seed}'
    table=(d/'aware_table4-256.bin').read_bytes()
    small=(d/'pruned-128.bin').read_bytes()
    plain=(BASE/'results'/f'seed-{seed}'/'int4-256.bin').read_bytes()
    assert (len(table),len(small),len(plain))==(29232,29364,29092)
    pruned=e.unpack(small,128,True)
    return {'table4':review.table_decode(table),'uniform4':measure.decode(plain,4),
            'pruned':pruned,'expanded':widen(pruned,seed)}

def run(seed,root):
    inputs=load(seed)
    training,tests=data()
    folder=root/f'seed-{seed}'
    folder.mkdir(exist_ok=True,parents=True)
    records=[]
    def score(name,source,p):
        width=len(p[2])
        dest=folder/f'{name}-{source}-{width}.bin'
        dest.write_bytes(e.pack(p))
        decoded=e.unpack(dest.read_bytes(),width)
        assert all(np.array_equal(a,b) for a,b in zip(p,decoded))
        for key,test in tests.items():
            s=e.evaluate(decoded,test)
            records.append(dict(seed=seed,method=name,training=source,width=width,sample=key,
                                weight_bytes=dest.stat().st_size,**s))
            print(seed,name,source,key,round(s['accuracy_pct'],4),flush=True)
    for key,test in tests.items():
        changes=0
        for batch in np.split(test,256):
            a=e.activations(inputs['pruned'],batch[:,:e.C])[2]
            b=e.activations(inputs['expanded'],batch[:,:e.C])[2]
            assert np.allclose(a,b,rtol=1e-5,atol=3e-5)
            changes+=int(np.sum(a.argmax(1)!=b.argmax(1)))
        print(seed,key,'Changes at expansion',changes,flush=True)
        assert changes==0
    for name,p in inputs.items():
        score(name,'none',p)
        for source,train in training.items():
            q=[a.copy() for a in p]
            e.fit(q,train,seed+3,1,.002)
            if name=='expanded':
                assert np.count_nonzero(q[3][128:])>0
            score(name,source,q)
        e.write_csv(folder/'scores.csv',records)
    assert len(records)==24

if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('seed',choices=e.SEEDS,type=int)
    cli.add_argument('--output',type=Path,default=HERE/'results')
    args=cli.parse_args()
    run(args.seed,args.output)
