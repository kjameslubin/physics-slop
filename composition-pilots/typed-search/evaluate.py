from beam import policy,solve
from tasks import *
from concurrent.futures import ProcessPoolExecutor
from time import perf_counter
import hashlib
BUDGET=24000
GROUPS=(('f14','f15'),('f16','f17'),('f18','f19'),('f20',),('f21','f22'),('f23',),('f24',))
ALL=sum(GROUPS,())
def run(job):
    split,seed,flip,kind,arms=job
    suite={'valid':VALID,'known':KNOWN,'new':NEW}[split]
    val=split=='valid'
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        demo,wit,queries,tests=cases(Path(tmp),seed,flip,kind,split=='known',12 if val else 24)
        disks=lambda rows:[v[0] for v in rows]
        for name,which in suite.items():
            if which!=kind:continue
            labels=[reference(v,name) for v in demo]
            runs={}
            for tag,(mode,calls) in arms.items():
                pp=policy(tuple(calls),mode)
                r=solve(pp,disks(demo),labels,disks(wit),192,BUDGET,16,1 if val else 12,pp.net is not None,
                        mode in ('both','progress','recent_progress'))
                plans=[vm.compile_words(pp.lib,f['code']) for f in r['fits']]
                assert all(vm.visible(vm.execute(d,p),False)==y for p in plans for d,y in zip(disks(demo),labels))
                if val:
                    matches=sum(vm.visible(vm.execute(v[0],plans[0]),False)==reference(v,name) for v in tests) if plans else 0
                    r.update(first=matches==len(tests),matches=matches)
                else:
                    plans=vm.planned(pp,r,disks(queries))
                    # Use only the selected answer for deciding what to return.
                    q=r['active']
                    answers=[None]*len(queries)
                    if q is not None:answers[q]=reference(queries[q],name)[1]
                    truth=[reference(v,name)[1] for v in tests]
                    vm.grade(r,plans,answers,disks(tests),truth)
                    r['answer']=answers[q] if q is not None else None
                    r['sample_prediction']=r['predictions'][q] if q is not None else None
                    for key in ('keep','random','predictions'):del r[key]
                    for f in r['fits']:
                        f['regular']=sum(a==b for a,b in zip(f['outputs'][:24],truth))
                        del f['outputs']
                r['charge']=r['fits'][0]['at'] if r['first'] else BUDGET
                runs[tag]=r
            results.append(dict(seed=seed,split=split,flip=flip,kind=kind,name=name,labels=labels,runs=runs))
    return results

def suite(pool,split,seeds,arms):
    kinds=['tree','notes']+([] if split=='known' else ['local','file'])
    jobs=[(split,s,f,k,arms) for s in seeds for f in (False,True) for k in kinds]
    return sorted(sum(pool.map(run,jobs),[]),key=lambda v:(v['seed'],v['name'],v['flip']))

def totals(rows,tag):
    rr=[v['runs'][tag] for v in rows]
    return dict(n=len(rr),first=sum(r['first'] for r in rr),charge=sum(r['charge'] for r in rr),
                attempts=sum(r['attempts'] for r in rr),inner=sum(r['costs']['inner'] for r in rr),
                ms=round(sum(r['elapsed_ms'] for r in rr),2))

def screen(pool):
    t=perf_counter()
    keep=()
    rounds=[]
    opts={'base':('both',keep)}
    records=suite(pool,'valid',[414031],opts)
    current='base'
    for group in GROUPS:
        tag='+'.join(group)
        candidate=keep+group
        more=suite(pool,'valid',[414031],{tag:('both',candidate)})
        for v,z in zip(records,more):
            assert (v['name'],v['flip'],v['labels'])==(z['name'],z['flip'],z['labels'])
            v['runs'].update(z['runs'])
        a=totals(records,current)
        b=totals(records,tag)
        accept=b['charge']<a['charge'] and b['first']>=a['first']
        rounds.append(dict(group=group,control=current,with_calls=candidate,before=a,after=b,accept=accept))
        print(tag,current,a['first'],b['first'],a['charge']-b['charge'],accept,flush=True)
        if accept:keep=candidate;current=tag
    save('selection.json',dict(keep=keep,rounds=rounds,wall_s=perf_counter()-t,rows=records))
    print('keep',keep,flush=True)

if __name__=='__main__':
    check()
    with ProcessPoolExecutor(max_workers=4) as pool:screen(pool)
