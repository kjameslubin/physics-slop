"""Replay from the captured command output. Keep the test sets outside search."""
from learn import ROOT, BODIES, search, source, variants, accuracy, render, World
import json, random, time, gc, statistics

def run():
    data=json.loads((ROOT/'observations.json').read_text())
    start=time.perf_counter()
    demos,lib=source(data['find'])
    elapsed=1000*(time.perf_counter()-start)
    t=data['build'];g=data['deep']
    choices=variants(lib)
    # Extra control. Make every small loop available cheaply, but collapse
    # identical behavior before search using only non-target probe data.
    choices['screened_loops']=screen()
    trials=[]
    for i,rows in enumerate(t['demos']):
        order=list(choices)
        random.Random(i).shuffle(order)
        for mode in order:
            gc.collect()
            r=search(t,rows,choices[mode])
            e=r['program']
            scores=[accuracy(table,e) if e else None for table in (t,g)]
            trials.append(dict(split=i,method=mode,build=scores[0],deep=scores[1],**r))
            print(i,mode,r['attempts'],round(r['ms'],1),scores,r['text'],flush=True)
    stats=dict(source_ms=elapsed,source_attempts=sum(v['attempts'] for v in demos.values()),
               source=demos,learned=list(map(render,lib)),trials=trials,
               screened=list(map(render,choices['screened_loops'])),limit=250000)
    for m in choices:
        rows=[r for r in trials if r['method']==m]
        print(m, {k:statistics.median(r[k] for r in rows) for k in ['attempts','distinct','ms']})
    print('source',elapsed,stats['source_attempts'],stats['screened'])
    (ROOT/'results.json').write_text(json.dumps(stats,indent=2)+'\n')

def screen():
    rng=random.Random(449)
    graph=dict(n=13,edges=[(i,j) for i in range(13) for j in range(i+1,13) if rng.random()<.23])
    rows=[dict(x=[i],y=[],out=[]) for i in range(13)]
    w=World(graph,rows)
    seen={w.x,0}
    keep=[]
    for b in BODIES:
        profile=w.repeat(b,w.x)
        if profile is not None and profile not in seen:
            seen.add(profile)
            keep.append(b)
    return tuple(keep)

if __name__=='__main__':run()
