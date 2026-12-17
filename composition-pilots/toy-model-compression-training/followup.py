"""Does pruning help if the large checkpoint is already available?"""
from score import *
from train import training_data
import time

def work(seed,root):
    train=training_data()
    folder=root/f'seed-{seed}'
    base=BASE/'results'/f'seed-{seed}'
    templates={a['method']:a for a in read(folder/'training.csv') if a['width']=='128'}
    inherited=e.unpack((base/'pruned-128.bin').read_bytes(),128)
    p=e.unpack((base/'original-256.bin').read_bytes(),256)
    assert e.pack(e.prune(p,e.rank_units(p,train),128)) == e.pack(inherited)
    times=[]
    for name,passes,rate in [('random1',1,.002),('random1_fast',1,.004),('pruned4',4,.002),('random10',10,.002)]:
        t=time.perf_counter()
        warm=name=='pruned4'
        weights=[a.copy() for a in inherited] if warm else e.init(seed,128)
        if passes>1:
            e.fit(weights,train,seed+1,passes-1,.004)
        e.fit(weights,train,seed+2,1,rate)
        blob=e.pack(weights,True)
        assert len(blob)==29364
        fname=folder/f'{name}-128.bin'
        fname.write_bytes(blob)
        assert fname.read_bytes()==blob
        elapsed=time.perf_counter()-t
        times.append(dict(seed=seed,method=name,prior_large_passes=3 if warm else 0,
                    small_passes=passes,small_training_s=elapsed,bytes=len(blob),sha256=sha(blob)))
        print(seed,name,round(elapsed,2),'s',flush=True)
    e.write_csv(folder/'followup.csv',times)

def summarize(root):
    pools,meta=tests()
    output=[]
    timings=[]
    for seed in e.SEEDS:
        folder=root/f'seed-{seed}'
        timing=read(folder/'followup.csv')
        timings+=timing
        parent=e.unpack((BASE/'results'/f'seed-{seed}'/'original-256.bin').read_bytes(),256)
        for label,(test,ids) in pools.items():
            ref,_=evaluate(parent,test)
            for info in timing:
                blob=(folder/(info['method']+'-128.bin')).read_bytes()
                assert sha(blob)==info['sha256'] and len(blob)==29364
                pred,loss=evaluate(e.unpack(blob,128,True),test)
                y=test[:,e.C]
                output.append(dict(sample=label,seed=seed,method=info['method'],width=128,bytes=len(blob),
                           correct=int(np.sum(pred==y)),accuracy=100*float(np.mean(pred==y)),
                           bpc=float(np.mean(loss)),**compare(ref,pred,y)))
    e.write_csv(root/'extra-training.csv',timings)
    e.write_csv(root/'extra-scores.csv',output)
    combined=output+[a for a in read(root/'scores.csv') if int(a['width'])==128]
    table=[]
    for label in pools:
        for method in ('random1','random1_fast','pruned','same_data','pruned4','same_macs','random10'):
            rows=[a for a in combined if a['method']==method and a['sample']==label]
            assert len(rows)==3
            def avg(k): return np.mean([float(a[k]) for a in rows])
            row=dict(sample=label,method=method,accuracy=avg('accuracy'),bpc=avg('bpc'),disagree=avg('changed_pct'))
            table.append(row)
            print(label,method,*[round(row[k],4) for k in ('accuracy','bpc','disagree')])
    e.write_csv(root/'followup-summary.csv',table)

if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('--out',type=Path,default=HERE/'results')
    cli.add_argument('--seed',type=int,choices=e.SEEDS)
    args=cli.parse_args()
    if args.seed: work(args.seed,args.out)
    else: summarize(args.out)
