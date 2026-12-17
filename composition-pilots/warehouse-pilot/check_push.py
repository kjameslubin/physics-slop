"""Audit the paired comparisons, layout separation and all valid paths."""
from push import SEEDS, BUDGET, np, csv, HOME, replay, load, save, unpack, estimates, readmodel
from pilot import search
from warehouse import CELLS, move
from collections import Counter
def check():
    tests=load('push-test')
    prior=[r for name in ('practice','test','hard-practice','transfer-test') for r in load(name)]
    assert len({tuple(r['walls']) for r in tests+prior})==len(tests+prior)
    rows=list(csv.DictReader((HOME/'push.csv').open()))
    records={(r['method'],int(r['puzzle']),int(r['seed'])):r for r in rows}
    assert len(records)==len(rows)==4*3*len(tests)
    for r in records.values():
        p=tests[int(r['puzzle'])]
        assert int(r['calls'])<=BUDGET
        assert bool(r['path'])==bool(int(r['solved']))
        if r['path']:
            replay(p,r['path'])
            assert int(r['n_moves'])==len(r['path'])>=p['shortest']
    for p in tests:
        result=search(*unpack(p),None,None,'fixed')
        fixed=records['fixed',p['id'],SEEDS[0]]
        assert result['path']==fixed['path'] and result['calls']==int(fixed['calls'])
    methods=('fixed','corners','exact','learned')
    scores={}
    out={}
    for method in methods:
        grid=[[records[method,p['id'],s] for s in SEEDS] for p in tests]
        mats={k:np.array([[float(r[k]) for r in col] for col in grid]) for k in
              ('solved','calls','seconds','n_moves','prep_units','missed','false_alarm')}
        sol=mats['solved'].astype(bool)
        scores[method]=sol.astype(int)
        stats=dict(solved=sol.sum(0).tolist(),solve_pct=round(float(sol.mean()*100),3),
                   mean_search_calls=float(mats['calls'].mean()),
                   mean_prep_units=float(mats['prep_units'].mean()),
                   mean_ms=float(mats['seconds'].mean()*1e3),
                   mean_solution_length=float(mats['n_moves'][sol].mean()))
        if method=='learned':
            stats['missed_unreachable']=int(mats['missed'].sum())
            stats['false_alarm']=int(mats['false_alarm'].sum())
            stats['one_crate_accuracy']=1-(stats['missed_unreachable']+stats['false_alarm'])/(64*sol.size)
        out[method]=stats
    samples=np.random.default_rng(1002).integers(0,len(tests),(10000,len(tests)))
    pairs={}
    for m in methods[:-1]:
        diff=scores['learned']-scores[m]
        board=diff.mean(1)
        pairs[m]=dict(wins=(diff>0).sum(0).tolist(),losses=(diff<0).sum(0).tolist(),ties=(diff==0).sum(0).tolist(),
                         pp=round(float(diff.mean()*100),3),
                         interval_pp=np.percentile(100*board[samples].mean(1),[2.5,97.5]).round(3).tolist())
    save('push-results',dict(stats=out,learned_vs=pairs))
if __name__=='__main__': check()
