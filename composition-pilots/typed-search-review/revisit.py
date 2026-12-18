"""Diagnostic change to cross-depth state merging when the new calls are last."""
from priority import go
from prefix import *
def revisit(job):
    orig=beam.solve
    pattern='seen.update(v[0] for v in queue)'
    assert source.count(pattern)==1
    space=vars(beam).copy()
    replacement="seen.update(v[0] for v in queue if not any(a[2] in ('f14','f15') for a in v[1]))"
    exec(source.replace(pattern,replacement),space)
    beam.solve=space['solve']
    try:rows=go(job)
    finally:beam.solve=orig
    for r in rows:r['runs']={'revisit':r['runs']['last']}
    return rows
if __name__=='__main__':
    jobs=[('original',s,f,k) for s in t.SEEDS for f in (False,True) for k in ('tree','notes','local','file')]
    jobs.extend(('matched',s,f,None) for s in (2252381,7821601) for f in (False,True))
    with ProcessPoolExecutor(max_workers=3) as pool:rows=sum(pool.map(revisit,jobs),[])
    res={k:summ([x for x in rows if x['suite']==k]) for k in ('original','matched')}
    print(res)
    save('revisit',dict(totals=res,rows=rows))
