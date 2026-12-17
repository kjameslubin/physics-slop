"""Compare every saved training schedule and two full-precision reference checkpoints."""
from fit import np, e, r, HERE, TRAINING, BASE, sha, STEPS, argparse, Path
from score import read, evaluate, compare
import json
import pyarrow.parquet as pq
from itertools import combinations

def samples():
    rng=np.random.default_rng(702)
    train,seen=e.windows(e.DEFAULT_DATA/e.FILES[0],e.NTRAIN,rng,set())
    assert sha(train)==json.loads((BASE/'results/setup.json').read_text())['sha256_train']
    old=json.loads((TRAINING/'results/tests.json').read_text())
    path=e.DEFAULT_DATA/e.FILES[1]
    pools={}
    meta={}
    for label in ['original','fresh','third','fourth']:
        dup=np.random.default_rng(123)
        dup.bit_generator.state=rng.bit_generator.state
        test,stories=e.windows(path,e.NTEST,rng,seen)
        assert seen.isdisjoint(stories)
        seen.update(stories)
        meta[label]=dict(sha256=sha(test),positions=len(test),stories=len(stories))
        if label in old:
            assert meta[label]==old[label]
        else:
            order={}
            for batch in pq.ParquetFile(path).iter_batches(batch_size=128,columns=['text']):
                for text in batch.column(0).to_pylist():
                    s=e.normalize(text)
                    if s in stories: order[s]=len(s)-e.C
                if len(order)==len(stories): break
            windows=np.concatenate([np.lib.stride_tricks.sliding_window_view(np.frombuffer(s,'u1'),e.C+1) for s in order])
            sel=dup.choice(len(windows),e.NTEST,replace=False)
            assert np.array_equal(test,windows[sel])
            ids=np.searchsorted(np.cumsum(list(order.values())),sel,side='right')
            assert len(np.unique(ids))==len(stories)
        pools[label]=test
    return pools,meta,ids

def load(root,seed):
    folder=root/f'seed-{seed}'
    orig=BASE/'results'/f'seed-{seed}'
    for name in ['original','continued']:
        blob=(orig/f'{name}-256.bin').read_bytes()
        yield name,blob,e.unpack(blob,256)
    for info in sorted(read(folder/'runs.csv'),key=lambda v:v['full_passes']):
        d=int(info['full_passes'])
        blob=(folder/f'full-{d}.bin').read_bytes()
        assert len(blob)==29232 and sha(blob)==info['sha256']
        assert int(info['updates'])==4*STEPS and int(info['quantized_updates'])==(4-d)*STEPS
        p=r.table_decode(blob)
        assert sum(a.size for a in p)==58144 and all(len(np.unique(a))<=16 for a in p)
        yield 'switch'+str(d),blob,p

def main(root):
    pools,meta,ids=samples()
    old={(a['sample'],int(a['seed']),a['method']):a for a in read(TRAINING/'results/scores.csv')}
    (root/'tests.json').write_text(json.dumps(meta,indent=2)+'\n')
    rows=[]; contrasts=[]; training=[]; predictions={}
    for seed in e.SEEDS:
        training.extend(read(root/f'seed-{seed}'/'runs.csv'))
        models=list(load(root,seed))
        assert len(models)==7
        for label,test in pools.items():
            target=test[:,e.C]
            pred={}
            for name,blob,p in models:
                guess,loss=evaluate(p,test)
                pred[name]=(guess,loss)
                correct=int(np.sum(target==guess))
                if label!='fourth' and name in ('original','switch3'):
                    prev=old[label,seed,'original' if name=='original' else 'aware_table4']
                    assert correct==int(prev['correct']) and abs(loss.mean()-float(prev['bpc']))<1e-10
                if label=='fourth':
                    predictions[seed,name]=guess
                    check=e.evaluate(p,test)
                    assert check['correct']==correct and abs(check['bits_per_char']-loss.mean())<1e-10
                rows.append(dict(sample=label,seed=seed,method=name,bytes=len(blob),correct=correct,
                         accuracy=100*correct/e.NTEST,bpc=float(loss.mean())))
            for ref,alt in [('switch3','switch0'),('switch3','switch1'),('switch3','switch2'),('switch3','switch4')]+[('continued','switch'+str(i)) for i in range(5)]:
                first,first_loss=pred[ref]
                second,second_loss=pred[alt]
                diff=(second==target).astype(int)-(first==target).astype(int)
                contrasts.append(dict(sample=label,seed=seed,reference=ref,alternative=alt,
                     accuracy_change_pp=100*float(np.mean(diff)),loss_change_bpc=float(np.mean(second_loss-first_loss)),
                     **compare(first,second,target)))
            print(label,seed,'checked',flush=True)
    for name,rr in [('scores',rows),('pairs',contrasts),('training',training)]:
        e.write_csv(root/(name+'.csv'),rr)
    summary=[]
    for label in pools:
        for name,blob,p in models:
            z=[a for a in rows if a['sample']==label and a['method']==name]
            assert len(z)==len(e.SEEDS)
            avg=lambda k: np.mean([a[k] for a in z])
            summary.append(dict(sample=label,method=name,bytes=len(blob),accuracy=avg('accuracy'),bpc=avg('bpc')))
    e.write_csv(root/'summary.csv',summary)
    seed_pairs=[]
    for name,_,_ in models:
        for a,b in combinations(e.SEEDS,2):
            pct=100*float(np.mean(predictions[a,name]!=predictions[b,name]))
            seed_pairs.append(dict(method=name,first_seed=a,second_seed=b,disagreement_pct=pct))
    e.write_csv(root/'between-seeds.csv',seed_pairs)
    y=pools['fourth'][:,e.C]
    targets=np.bincount(ids)
    n=len(targets)
    rng=np.random.default_rng(59017)
    draws=rng.multinomial(n,[1/n]*n,size=10000).astype('d')
    den=draws@targets
    joined=[]
    for ref,alt in dict.fromkeys((a['reference'],a['alternative']) for a in contrasts):
        delta=[]
        for seed in e.SEEDS:
            a=predictions[seed,ref]
            b=predictions[seed,alt]
            delta.append(np.bincount(ids,weights=(b==y).astype(int)-(a==y).astype(int)))
        mu=np.mean(delta,axis=0)
        low,high=np.quantile(100*(draws@mu)/den,[.025,.975])
        raw=[a for a in contrasts if a['sample']=='fourth' and (a['reference'],a['alternative'])==(ref,alt)]
        total=lambda k:sum(a[k] for a in raw)
        assert np.isclose(total('accuracy_change_pp')/3,100*mu.sum()/len(y))
        joined.append(dict(reference=ref,alternative=alt,delta_pp=total('accuracy_change_pp')/3,
                 story_p025=low,story_p975=high,disagree_pct=total('changed_pct')/3,
                 changes=total('changed'),lost=total('lost'),gained=total('gained'),
                 wrong_to_wrong=total('wrong_to_other_wrong')))
    e.write_csv(root/'fourth-comparisons.csv',joined)
    print(meta['fourth'],flush=True)

if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('--out',type=Path,default=HERE/'results')
    main(cli.parse_args().out)
