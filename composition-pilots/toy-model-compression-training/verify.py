"""Verify all raw counts and calculate paired uncertainty for 128-neuron comparisons."""
from score import read,tests,sha,e,np,HERE,BASE,REVIEW,Path,argparse

def run(root):
    assert (HERE/'replay.csv').read_bytes()==(REVIEW/'review.csv').read_bytes()
    original=read(root/'scores.csv')
    follow=read(root/'extra-scores.csv')
    assert len(original)==126 and len(follow)==36
    parents={(a['sample'],a['seed']):int(a['correct']) for a in original if a['method']=='original'}
    for a in original+follow:
        assert int(a['correct'])==parents[a['sample'],a['seed']]+int(a['gained'])-int(a['lost'])
        assert int(a['changed'])==sum(int(a[k]) for k in ['lost','gained','wrong_to_other_wrong'])
        assert abs(float(a['accuracy'])-100*int(a['correct'])/e.NTEST)<1e-9
    data,ids=tests()[0]['third']
    y=data[:,e.C]
    targets=np.bincount(ids)
    n=len(targets)
    rng=np.random.default_rng(930172)
    draws=rng.multinomial(n,[1/n]*n,size=10000).astype('d')
    denominator=draws@targets
    pairs=[('pruned','random1'),('pruned','random1_fast'),('pruned','same_data'),
           ('pruned','same_macs'),('pruned4','same_data'),('pruned4','same_macs'),('pruned4','random10')]
    all_rows=[]
    pred={}
    for seed in e.SEEDS:
        for name in sorted(set(x for pair in pairs for x in pair)):
            blob=(root/f'seed-{seed}'/f'{name}-128.bin').read_bytes()
            assert len(blob)==29364
            p=e.unpack(blob,128,True)
            guess=np.concatenate([e.predict(p,b[:,:e.C]) for b in np.split(data,256)])
            row,=[a for a in original+follow if a['sample']=='third' and a['method']==name and
                     int(a['seed'])==seed and int(a['width'])==128]
            assert (guess==y).sum()==int(row['correct'])
            pred[seed,name]=guess
    for a,b in pairs:
        delta=[]
        mismatches=[]
        for seed in e.SEEDS:
            first,second=pred[seed,a],pred[seed,b]
            mismatches.append(np.mean(first!=second))
            delta.append(np.bincount(ids,weights=(first==y).astype(int)-(second==y).astype(int)))
        mu=np.mean(delta,axis=0)
        seeddiff=100*np.sum(delta,axis=1)/len(y)
        low,high=np.quantile(100*(draws@mu)/denominator,[.025,.975])
        all_rows.append(dict(first=a,second=b,first_minus_second_pp=100*mu.sum()/len(y),
                     story_p025=low,story_p975=high,min_seed_pp=min(seeddiff),max_seed_pp=max(seeddiff),
                     prediction_disagreement_pct=100*np.mean(mismatches)))
    e.write_csv(root/'followup-contrasts.csv',all_rows)
    comparisons=read(root/'contrasts.csv')
    assert len(comparisons)==54
    print('Scratch strictly wins accuracy and log loss in',sum(
        float(row['pruning_advantage_pp'])<0 and float(row['pruning_minus_scratch_bpc'])>0 for row in comparisons),
        'of',len(comparisons),'paired primary comparisons')
    print('Checked',len(original)+len(follow),'score rows and',len(pred),'reloaded 128-neuron predictions')
if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--out',type=Path,default=HERE/'results')
    run(parser.parse_args().out)
