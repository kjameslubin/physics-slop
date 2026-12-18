"""Fit both tasks and commit model choices before evaluating any held-out files."""
from pathlib import Path
from tempfile import TemporaryDirectory
from statistics import median
import csv
import json
import random
from time import perf_counter_ns
from engine import ROOT, SOURCES, read_source, ordering, fit, execute
from cases import MODES, demos

N=100
CONDITIONS=('uniform','test_first')
def save(name,obj):
    (ROOT/name).write_text(json.dumps(obj,indent=2,sort_keys=True)+'\n')

def summarize(log):
    totals={}
    for goal in MODES:
        totals[goal]={}
        for cond in CONDITIONS:
            stats={}
            block=[r for r in log if r['goal']==goal and r['order']==cond]
            base={r['seed']:r['steps'] for r in block if r['arm']=='scratch'}
            for arm in SOURCES:
                rows=[r for r in block if r['arm']==arm]
                assert len(rows)==N
                paired=[base[r['seed']]/r['steps'] for r in rows]
                stats[arm]={k:median(r[k] for r in rows) for k in ['attempts','steps','replays','interactions','ms']}
                stats[arm].update(ratio_of_sums=sum(base.values())/sum(r['steps'] for r in rows),
                    paired_median=median(paired),wins=sum(v>1 for v in paired),ties=sum(v==1 for v in paired),
                    total_steps=sum(r['steps'] for r in rows),total_attempts=sum(r['attempts'] for r in rows),
                    programs=sorted({r['policy'] for r in rows}))
            totals[goal][cond]=stats
    return totals

def main(extra=None,prefix=""):
    t=perf_counter_ns()
    prior,digest=read_source()
    cold_ms=(perf_counter_ns()-t)/1e6
    policies=[]
    records=[]
    samples={}
    with TemporaryDirectory() as folder:
        for mode in MODES:
            ds=demos(Path(folder),mode)
            if extra:
                ds.extend(extra[mode])
            samples[mode]=[dict(input=d.data.decode() if d.data is not None else None,pattern=d.pattern,stdout=d.answer[0].decode(),status=d.answer[1]) for d in ds]
            for seed in range(N):
                order=list(range(len(ds)))
                random.Random(4700+seed).shuffle(order)
                examples=[ds[i] for i in order]
                settings=[(a,b) for a in SOURCES for b in CONDITIONS]
                random.Random(1900+seed).shuffle(settings)
                for arm,cond in settings:
                    tick=perf_counter_ns()
                    choices=ordering(seed,prior,arm,cond=='test_first')
                    full,reached,work=fit(examples,choices)
                    ms=(perf_counter_ns()-tick)/1e6
                    for d in ds:
                        assert execute(full,d.pattern,data=d.data)[0]==d.answer
                    if reached not in policies:policies.append(reached)
                    records.append(dict(goal=mode,order=cond,seed=seed,permutation=''.join(map(str,order)),arm=arm,
                                         policy=policies.index(reached),ms=ms,**work))
            print('fitted',mode,flush=True)
    summary=summarize(records)
    save(prefix+'frozen.json',dict(weights_sha256=digest,source_ms=cold_ms,orders=N,examples=samples,
                            source=prior,policies=policies,summary=summary))
    with (ROOT/(prefix+'search.csv')).open('w',newline='') as f:
        w=csv.DictWriter(f,list(records[0]))
        w.writeheader()
        w.writerows(records)
    print('Saved',len(records),'searches and',len(policies),'distinct reached policies')
    for goal,orders in summary.items():
        for name,stats in orders.items():
            print(goal,name,[(a,int(d['steps']),round(d['ratio_of_sums'],2),d['wins']) for a,d in stats.items()])
if __name__=='__main__':main()
