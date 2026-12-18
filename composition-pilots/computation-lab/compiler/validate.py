"""Independent post-freeze checks, including tests beyond the two Git queries."""
from benchmark import *
from reverse import rev_batch, Reverse

def audit():
    primary=read(ROOT/'frozen.json')
    code=cursor()
    w=lower(code,4)
    rule=primary['rule']
    assert read(ROOT/'benchmark.json')['frozen_sha256']==hashlib.sha256((ROOT/'frozen.json').read_bytes()).hexdigest()
    cases=0;matches=0
    rng=random.Random(843)
    # Every ordered pair of distinct columns. Vary the length of the result.
    for k in (1,3,5,8):
        candidates=[]; originals={}
        for a,b in itertools.permutations(range(4),2):
            original=Walk((a,b,b,a),1,3,True,k)
            selected=transfer(original,rule)
            candidates.append(selected);originals[selected]=original
        lib=Library(candidates)
        for rows,queries in probe(4,770+k):
            machine=Machine(rows)
            for plan in candidates:
                h=Handle(lib,plan,rows)
                original=originals[plan]
                for q in queries:
                    truth=machine.run(original.code(),q)
                    got=h.run(q)
                    assert got==truth,(plan,q,truth,got)
                    cases+=1
                    matches+=int(got==truth)
                h.close()
    # Independent timings for reusing the frozen rule vs re-tuning on the other task.
    task=read(ROOT/'second-program.json')['program']
    fresh=read(ROOT/'counterfactual.json')
    shape=lower(task,4)
    a=transfer(shape,rule)
    b=transfer(shape,fresh['rule'])
    lib=Library([a,b])
    table,qs=rev_batch('test',923)
    oracle=Reverse(table)
    ref=[oracle.run(q) for q in qs]
    oracle.db.close()
    times={'reuse':[],'fresh':[]}
    for r in range(9):
        for tag,p in ([('reuse',a),('fresh',b)] if r%2 else [('fresh',b),('reuse',a)]):
            t0=clock()
            h=Handle(lib,p,table)
            t1=clock();answers=[h.run(q) for q in qs];t2=clock()
            h.close()
            assert answers==ref
            times[tag].append(dict(setup_ms=t1-t0,query_ms=t2-t1,total_ms=t2-t0))
    prepare={'reuse':read(ROOT/'transfer.json')['cold']['reuse']['cost_ms'],'fresh':fresh['cost_ms']}
    medians={n:med(record) for n,record in times.items()}
    cold={n:prepare[n]+medians[n]['total_ms'] for n in medians}
    record=dict(extra_cases=cases,extra_exact=matches,queries=len(qs),times=times,
                medians=medians,once_ms=prepare,cold_sweep_ms=cold,plans=dict(reuse=a.name(),fresh=b.name()))
    print(cases,medians,cold)
    dump('audit.json',record)
if __name__=='__main__':audit()
