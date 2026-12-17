"""Compute the exact cost and outcome of each completed fourth-skill run."""
from addition import *
import csv
def summarize(prefix='new'):
    data=load('additional.npz')
    gold=np.array([data['s0'][:,-1],data['s1'][:,-1]])
    original=load('predictions.npz')
    records={}
    for i,seed in enumerate(SEEDS):
        dp=load(f'{prefix}-predictions-{seed}.npz')
        runs=json.loads((ROOT/f'{prefix}-costs-{seed}.json').read_text())
        initcost=json.loads((ROOT/f'cost-{seed}.json').read_text())
        for arm,info in runs.items():
            old=info['original']
            metrics=info['curve'][-1]
            n=metrics['examples']
            oldbase=original[old][i,:,5]
            t,u=dp[arm]==gold
            if arm in ('shared','sensor') or arm.startswith('hybrid'):assert np.array_equal(oldbase,dp[arm][0])
            if old in ['shared','sensor']:
                before=[initcost[old+str(j)] for j in range(3)]
                if old=='shared':before.append(initcost['parent'])
            else:before=[initcost[old]]
            start_params=sum(z['params'] for z in before)
            start_macs=sum(z['training_macs'] for z in before)
            if arm.startswith('joint'):extra=int(arm.split('_')[0][5:])
            elif arm.startswith('rebuild'):extra=180
            else:extra=initcost['sensor0']['params']
            add=dict(seed=seed,arm=arm,dev_ok=int(metrics['qualified']),test_ok=int(t.mean()>=.99 and u.mean()>=.95),
                old_correct=int(t.sum()),mixed_correct=int(u.sum()),old_changed=int(np.sum(oldbase!=dp[arm][0])),
                old_lost=int(((oldbase==gold[0])&~t).sum()),old_gained=int(((oldbase!=gold[0])&t).sum()),
                examples=n,replayed=metrics['old_examples'],add_macs=metrics['macs'],total_macs=start_macs+metrics['macs'],
                add_seconds=metrics['seconds'],total_seconds=round(metrics['seconds']+sum(z['seconds'] for z in before),5),
                before_params=start_params,extra_params=extra,total_params=start_params+extra)
            records.setdefault(arm,[]).append(add)
    summary={}
    for k,rr in records.items():
        out={field:float(np.mean([a[field] for a in rr])) for field in rr[0] if field not in ('seed','arm')}
        for name in ('old','mixed'):
            out[name+'_pct']=round(out[name+'_correct']/24,4)
            out[name+'_seeds']=[round(a[name+'_correct']/24,3) for a in rr]
        out['update_gmacs']=round(out['add_macs']/1e9,4)
        out['lifetime_gmacs']=round(out['total_macs']/1e9,4)
        print(k,out['dev_ok'],out['test_ok'],out['old_pct'],out['mixed_pct'],out['update_gmacs'],out['lifetime_gmacs'],round(out['add_seconds'],3),out['total_params'])
        summary[k]=out
    save(f'{prefix}-summary.json',summary)
    with (ROOT/f'{prefix}-scores.csv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=next(iter(records.values()))[0].keys())
        writer.writeheader()
        for rr in records.values():writer.writerows(rr)
if __name__=='__main__':summarize(sys.argv[1] if len(sys.argv)>1 else 'new')
