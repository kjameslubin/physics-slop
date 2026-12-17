"""Check the stored traces. Bootstrap paired differences over boards, keeping seeds together."""
from learn import HOME, SEEDS, np, json
from pilot import BUDGET
from warehouse import replay
import csv

def read(split):
    return json.loads((HOME/f'{split}.json').read_text())

def summarize(filename,test,comparisons):
    n=len(test)
    data={}
    with (HOME/filename).open() as f:
        for r in csv.DictReader(f):
            label=r.get('source','model')+'-'+r['method']
            t=data.setdefault(label,{})
            key=int(r['puzzle']),int(r['seed'])
            assert key not in t
            if int(r['solved']):
                replay(test[key[0]],r['path'])
                assert len(r['path'])==int(r['n_moves'])>=test[key[0]]['shortest']
                assert ''.join(r['plan'].split())==r['path']
            t[key]=r
    keys=[(i,s) for i in range(n) for s in SEEDS]
    totals={}
    runs={}
    for label,t in sorted(data.items()):
        assert set(t)==set(keys)
        mat={k:np.array([float(t[key][k]) for key in keys]).reshape(n,-1) for k in
                     ['solved','calls','expanded','nn_calls','n_moves','seconds','shortest']}
        assert mat['calls'].max()<=BUDGET
        solved=mat['solved'].astype(bool)
        calls=np.where(solved,mat['calls'],BUDGET+1)
        runs[label]=calls,mat
        stats={f'mean_{k}':round(v.mean().item(),8) for k,v in mat.items() if k not in ('n_moves','shortest')}
        stats.update(attempts=len(keys),by_seed=solved.sum(0).tolist(),
                solved_by_call={str(b):int((calls<=b).sum()) for b in (50,100,250,500,1000)},
                capped_cost=float(np.minimum(calls,BUDGET).mean()),
                mean_length=float(mat['n_moves'][solved].mean()),
                mean_shortest=float(mat['shortest'][solved].mean()))
        totals[label]=stats
        print(label,stats['by_seed'],[round(100*v/len(keys),2) for v in stats['solved_by_call'].values()],
              round(stats['mean_nn_calls'],2),round(stats['mean_seconds']*1000,3))
    samples=np.random.default_rng(1002).integers(0,n,(10000,n))
    pairs={}
    for a,b in comparisons:
        ca,ma=runs[a];cb,mb=runs[b]
        shared=(ca<=BUDGET)&(cb<=BUDGET)
        pair=dict(both_solve=int(shared.sum()),on_shared={})
        for metric in ['nn_calls','n_moves','calls','shortest','seconds']:
            pair['on_shared'][metric]=[float(m[metric][shared].mean()) for m in [ma,mb]]
        for limit in (100,1000):
            d=(ca<=limit).astype(int)-(cb<=limit).astype(int)
            means=d.mean(1)[samples].mean(1)
            pair[str(limit)]=dict(wins=int((d>0).sum()),losses=int((d<0).sum()),ties=int((d==0).sum()),
                     pp=round(float(d.mean()*100),4),interval_pp=np.percentile(100*means,[2.5,97.5]).round(3).tolist())
        pairs[a+' vs '+b]=pair
        print(a,b,pair['100'],pair['1000'])
    return dict(boards=n,totals=totals,pairs=pairs)

if __name__=='__main__':
    walls=set()
    for name in ('practice','test','hard-practice','transfer-test'):
        for r in read(name):
            layout=tuple(r['walls'])
            assert layout not in walls
            walls.add(layout)
            if 'practice' in name: replay(r,r['path'])
            else: assert 'path' not in r
    combos=[('model-routine','model-single'),('model-routine','model-rollout')]
    pilot=summarize('scores.csv',read('test'),combos)
    follow=summarize('transfer.csv',read('transfer-test'),combos+[
           ('model-'+m,'hard-'+m) for m in ('routine','single','rollout')]+[
           ('model-routine','short-routine'),('model-routine','none-fixed'),
           ('model-single','none-fixed'),('hard-routine','none-fixed')])
    (HOME/'results.json').write_text(json.dumps(dict(pilot=pilot,transfer=follow),indent=2)+'\n')
