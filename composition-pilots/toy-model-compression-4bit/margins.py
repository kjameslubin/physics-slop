"""Relate 8-bit prediction changes to the original top-two softmax gap."""
from evaluate import e, r, np, BASE, HERE, TRAINING, samples, read, argparse, Path

def run(root):
    pools,meta,ids=samples()
    info={(a['sample'],int(a['seed'])):a for a in read(TRAINING/'results/scores.csv') if a['method']=='int8'}
    cut=[0,.01,.05,.10,.25,1.01]
    out=[]
    for seed in e.SEEDS:
        src=BASE/'results'/f'seed-{seed}'
        a=e.unpack((src/'original-256.bin').read_bytes(),256)
        b=e.unpack((src/'int8-256.bin').read_bytes(),256,True)
        for name in ['original','fourth']:
            test=pools[name]
            probs=[]; predictions=[]
            for batch in np.split(test,256):
                x=batch[:,:e.C]
                z=e.activations(a,x)[-1].astype('d')
                p=np.exp(z-z.max(1,keepdims=True))
                probs.append(p/p.sum(1,keepdims=True))
                predictions.append(e.predict(b,x))
            p=np.concatenate(probs)
            before=p.argmax(1)
            after=np.concatenate(predictions)
            top=p[np.arange(len(p)),before].copy()
            p[np.arange(len(p)),before]=-1
            second=p.argmax(1)
            gap=top-p.max(1)
            switched=before!=after
            y=test[:,e.C]
            assert np.all((gap>=0)&(gap<=1))
            if name=='original':
                assert int(np.sum(switched))==int(info[name,seed]['changed'])
            for lo,hi in zip(cut,cut[1:]):
                mask=(gap>=lo)&(gap<hi)
                diff=mask&switched
                out.append(dict(sample=name,seed=seed,lower_pp=round(100*lo),upper_pp=round(100*hi),
                                predictions=int(np.sum(mask)),changes=int(np.sum(diff)),
                                to_runner_up=int(np.sum(diff&(second==after))),
                                lost_correct=int(np.sum(diff&(y==before))),
                                gained_correct=int(np.sum(diff&(y==after)))))
    e.write_csv(root/'margins.csv',out)
    for name in ['original','fourth']:
        sub=[a for a in out if a['sample']==name]
        total=sum(a['changes'] for a in sub)
        assert sum(a['predictions'] for a in sub)==3*e.NTEST
        for k in ['changes','to_runner_up','lost_correct','gained_correct']:
            print(name,k,sum(a[k] for a in sub))
        for lo in [0,1,5,10,25]:
            rows=[a for a in sub if a['lower_pp']==lo]
            n=sum(a['predictions'] for a in rows)
            c=sum(a['changes'] for a in rows)
            print(name,lo,n,c,'share of changes',round(100*c/total,4),'change rate',round(100*c/n,6))
if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('--out',type=Path,default=HERE/'results')
    run(cli.parse_args().out)
