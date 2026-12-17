"""Independent checks of saved models on three pools. Resample whole stories in paired comparisons."""
from train import BASE,HERE,REVIEW,WIDTHS,SETUP,FRESH_HASH,sha,e,np,r
from pathlib import Path
import argparse, csv, json
import pyarrow.parquet as pq

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))

def tests():
    rng = np.random.default_rng(702)
    train, seen = e.windows(e.DEFAULT_DATA/e.FILES[0], e.NTRAIN, rng, set())
    assert sha(train)==SETUP['sha256_train']
    path=e.DEFAULT_DATA/e.FILES[1]
    pools,meta={},{}
    for label in ('original','fresh','third'):
        # Replay row sampling separately to associate each target with its story.
        check=np.random.default_rng(0)
        check.bit_generator.state=rng.bit_generator.state
        test,stories=e.windows(path,e.NTEST,rng,seen)
        assert not seen.intersection(stories)
        order={}
        for b in pq.ParquetFile(path).iter_batches(batch_size=128,columns=['text']):
            for text in b.column(0).to_pylist():
                x=e.normalize(text)
                if x in stories:
                    order[x]=len(x)-e.C
            if len(order)==len(stories):
                break
        endpoints=np.cumsum(list(order.values()))
        positions=check.choice(endpoints[-1],e.NTEST,replace=False)
        ids=np.searchsorted(endpoints,positions,side='right')
        joined=np.concatenate([np.lib.stride_tricks.sliding_window_view(np.frombuffer(x,'u1'),e.C+1) for x in order])
        assert np.array_equal(test,joined[positions])
        assert len(np.unique(ids))==len(order)==len(stories)
        seen.update(stories)
        meta[label]=dict(stories=len(stories),positions=len(test),sha256=sha(test))
        pools[label]=(test,ids)
    assert meta['original']['sha256']==SETUP['sha256_test']
    assert meta['fresh']['sha256']==FRESH_HASH
    return pools,meta

def evaluate(p,test):
    pred,loss=[],[]
    for batch in np.split(test,256):
        z=e.activations(p,batch[:,:e.C])[-1].astype('d')
        pred.append(np.argmax(z,axis=1))
        z-=z.max(axis=1,keepdims=True)
        loss.append(np.log2(np.exp(z).sum(axis=1))-z[np.arange(len(batch)),batch[:,e.C]]/np.log(2))
    return np.concatenate(pred),np.concatenate(loss)

def compare(ref,guess,y):
    valid=ref==y
    accurate=guess==y
    loss=int(np.sum(valid&~accurate))
    gain=int(np.sum(~valid&accurate))
    changed=int(np.sum(ref!=guess))
    assert loss-gain==np.sum(valid)-np.sum(accurate)
    return dict(changed=changed, lost=loss, gained=gain, wrong_to_other_wrong=changed-loss-gain,
                changed_pct=100*changed/len(y))

def load_models(root,seed,records):
    src=BASE/'results'/f'seed-{seed}'
    orig=(src/'original-256.bin').read_bytes()
    parent=e.unpack(orig,256)
    yield 'original',256,orig,parent
    for bits in (8,4):
        blob=(src/f'int{bits}-256.bin').read_bytes()
        yield f'int{bits}',256,blob,r.m.decode(blob,bits)
    blob=r.table_encode(parent,r.choose_tables(parent))
    yield 'table4',256,blob,r.table_decode(blob)
    for line in records:
        method=line['method']
        w=int(line['width'])
        blob=(root/f'seed-{seed}'/f'{method}-{w}.bin').read_bytes()
        assert sha(blob)==line['sha256'] and len(blob)==int(line['bytes'])
        p=r.table_decode(blob) if method=='aware_table4' else e.unpack(blob,w,True)
        yield method,w,blob,p

def main(root):
    pools,meta=tests()
    (root/'tests.json').write_text(json.dumps(meta,indent=2)+'\n')
    replay={(a['sample'],int(a['seed']),a['method']):a for a in read(REVIEW/'review.csv')}
    acc,contrasts,stories,training=[],[],[],[]
    for seed in e.SEEDS:
        rows=read(root/f'seed-{seed}'/'training.csv')
        assert len(rows)==10
        training.extend(rows)
        models=list(load_models(root,seed,rows))
        for label,(test,ids) in pools.items():
            y=test[:,e.C]
            forecasts={}
            for method,w,blob,p in models:
                pred,loss=evaluate(p,test)
                forecasts[method,w]=pred,loss
                teacher=forecasts['original',256][0]
                correct=int(np.sum(pred==y))
                row=dict(sample=label,seed=seed,method=method,width=w,bytes=len(blob),correct=correct,
                         accuracy=100*correct/len(test),bpc=float(np.mean(loss)),**compare(teacher,pred,y))
                ref_method='mixed8' if method=='pruned' and w==128 else method
                if (label,seed,ref_method) in replay:
                    before=replay[label,seed,ref_method]
                    assert (correct,row['changed'],row['lost'],row['gained'],len(blob))==tuple(int(before[x]) for x in
                        ('correct','changed_best_guess','lost_correct','gained_correct','bytes'))
                    assert abs(row['bpc']-float(before['bits_per_character']))<1e-10
                acc.append(row)
            for w in WIDTHS:
                inherited,inherited_loss=forecasts['pruned',w]
                for alt in ('same_data','same_macs'):
                    scratch,scratch_loss=forecasts[alt,w]
                    delta=(inherited==y).astype('i')-(scratch==y).astype('i')
                    loss_diff=inherited_loss-scratch_loss
                    contrasts.append(dict(sample=label,seed=seed,width=w,control=alt,
                           pruning_advantage_pp=100*float(np.mean(delta)),
                           pruning_minus_scratch_bpc=float(np.mean(loss_diff)),
                           **compare(scratch,inherited,y)))
                    if label=='third':
                        hits=np.bincount(ids,weights=delta)
                        diff=np.bincount(ids,weights=loss_diff)
                        for j,n in enumerate(np.bincount(ids)):
                            stories.append(dict(seed=seed,width=w,control=alt,story=j,targets=n,
                                           extra_correct=int(hits[j]),extra_bits=float(diff[j])))
            print(seed,label,'checked',len(models),'models',flush=True)
    e.write_csv(root/'training.csv',training)
    e.write_csv(root/'scores.csv',acc)
    e.write_csv(root/'contrasts.csv',contrasts)
    e.write_csv(root/'story-differences.csv',stories)
    summary=[]
    for label in pools:
        for method,w,blob,_ in models:
            group=[a for a in acc if (a['sample'],a['method'],a['width'])==(label,method,w)]
            assert len(group)==3 and {a['bytes'] for a in group}=={len(blob)}
            def avg(col):
                return float(np.mean([a[col] for a in group]))
            summary.append(dict(sample=label,method=method,width=w,bytes=len(blob),
                   accuracy=avg('accuracy'),bpc=avg('bpc'),changed_from_parent_pct=avg('changed_pct'),
                   total_lost=sum(a['lost'] for a in group),total_gained=sum(a['gained'] for a in group)))
    e.write_csv(root/'summary.csv',summary)
    # Same resampled story multiplicities for all methods and all seeds.
    n=meta['third']['stories']
    rng=np.random.default_rng(930172)
    draws=rng.multinomial(n,[1/n]*n,size=10000).astype('d')
    intervals=[]
    for w in WIDTHS:
        for control in ('same_data','same_macs'):
            sub=[a for a in stories if a['width']==w and a['control']==control]
            assert [a['story'] for a in sub]==list(range(n))*len(e.SEEDS)
            def summed(col):
                return np.array([a[col] for a in sub]).reshape(len(e.SEEDS),n).sum(0)
            target=summed('targets')
            score=summed('extra_correct')
            delta=100*score.sum()/target.sum()
            low,high=np.quantile(100*(draws@score)/(draws@target),[.025,.975])
            per=[a['pruning_advantage_pp'] for a in contrasts if a['width']==w and a['control']==control and a['sample']=='third']
            assert abs(delta-np.mean(per))<1e-10
            intervals.append(dict(width=w,control=control,pruning_advantage_pp=delta,
                 story_p025=low,story_p975=high,seed_min=min(per),seed_max=max(per)))
    e.write_csv(root/'intervals.csv',intervals)

if __name__=='__main__':
    cli=argparse.ArgumentParser()
    cli.add_argument('--out',type=Path,default=HERE/'results')
    main(cli.parse_args().out)
