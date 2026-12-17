"""Follow-up in transfer-plan.md. Practice sources differ. The search is identical."""
from learn import SEEDS, HOME, vocab, dataset, train, readmodel, time, json
from warehouse import CELLS, exact, unpack, replay, make
from pilot import METHODS, search, BUDGET
import random,csv

def load(stem):
    return json.loads((HOME/f'{stem}.json').read_text())

def save(stem,data):
    (HOME/f'{stem}.json').write_text(json.dumps(data,indent=2)+'\n')

def harder(excluded,cap):
    rng=random.Random(52187)
    rows=[]
    used=attempts=0
    start=time.perf_counter()
    while used<cap:
        attempts+=1
        a=rng.sample(CELLS,9)
        wall=tuple(sorted(a[:4]))
        if wall in excluded: continue
        row=dict(id=len(rows),walls=wall,robot=a[4],heading=rng.randrange(4),
                 boxes=sorted(a[5:7]),goals=sorted(a[7:]))
        path,cost=exact(*unpack(row),limit=cap-used)
        used+=cost
        if not path or len(path)<12: continue
        row.update(shortest=len(path),path=path)
        replay(row,path)
        rows.append(row)
        excluded.add(wall)
    info=dict(used=used,attempts=attempts,accepted=len(rows),seconds=round(time.perf_counter()-start,5))
    save('hard-practice',rows)
    return rows,info

def setup():
    excluded={tuple(r['walls']) for name in ('practice','test') for r in load(name)}
    assert len(excluded)==3300
    rows,info=harder(excluded,load('generation')[0]['solver_calls'])
    print(info,flush=True)
    start=time.perf_counter()
    tokens,merges=vocab([r['path'] for r in rows])
    info['discovery_seconds']=time.perf_counter()-start
    x,y=dataset(rows,tokens)
    fit=[]
    for stem,n in [('hard',load('training')['samples']),('short',len(x))]:
        for seed in SEEDS:
            t=time.perf_counter()
            result=train(x,y,tokens,seed,stem,n)
            fit.append(dict(source=stem,seconds=round(time.perf_counter()-t,4),**result))
    info.update(fit=fit,tokens=tokens,merges=merges,samples=len(x))
    info['test']=make('transfer-test',2,600,12,718963,excluded)
    save('hard-training',info)

def score():
    data=load('transfer-test')
    vocabs={'model':load('training')['tokens'],'hard':load('hard-training')['tokens']}
    vocabs['short']=vocabs['hard']
    conditions=[(source,m) for source in vocabs for m in METHODS]+[('none','fixed')]
    cases=[]
    for j,seed in enumerate(SEEDS):
        models={stem:readmodel(seed,stem) for stem in vocabs}
        for i,row in enumerate(data):
            args=unpack(row)
            offset=(i+j)%len(conditions)
            for stem,m in conditions[offset:]+conditions[:offset]:
                weights,tokens=models.get(stem),vocabs.get(stem)
                if not i: search(*args,weights,tokens,m)
                t=time.perf_counter()
                result=search(*args,weights,tokens,m)
                elapsed=time.perf_counter()-t
                if result['solved']:
                    replay(row,result['path'])
                    assert result['n_moves']>=row['shortest']
                assert result['calls']<=BUDGET
                cases.append(dict(puzzle=i,seed=seed,source=stem,method=m,
                                  **result,shortest=row['shortest'],seconds=round(elapsed,8)))
        print(seed,{stem+'-'+m:sum(c['solved'] for c in cases if c['seed']==seed and c['source']==stem and c['method']==m) for stem,m in conditions},flush=True)
    with (HOME/'transfer.csv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=cases[0].keys())
        writer.writeheader()
        writer.writerows(cases)

if __name__=='__main__':
    setup()
    score()
