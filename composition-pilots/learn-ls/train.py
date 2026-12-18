"""Freeze a base and four independent edits before requesting any mixed output."""
import json,time,itertools
from pathlib import Path
from stream import stream
from language import apply
from synth import fit,possible_orders
from worlds import KEYS,training,make,observe
ROOT=Path(__file__).resolve().parent
def save(name,obj):
    (ROOT/name).write_text(json.dumps(obj,indent=2)+'\n')
def load(name):return json.loads((ROOT/name).read_text())
def collect():
    records=[]
    for entries in training():
        with make(entries) as p:
            rows=list(stream(p))
            targets={k:observe(p,k) for k in ('',*KEYS)}
            records.append((rows,targets))
    return records

def run():
    records=collect()
    start=time.perf_counter()
    model={'priority':list(KEYS),'edits':{}}
    log={}
    for opt in ('',*KEYS):
        prog,trace=fit([(r,t[opt]) for r,t in records],model.get('base'))
        log[opt or 'base']=trace
        if opt:model['edits'][opt]=prog
        else:model['base']=prog
        print(opt,prog,len(trace),sum(x['proposals'] for x in trace),flush=True)
    assert all(apply(model,k,r)==g for r,t in records for k,g in t.items())
    alternatives=possible_orders(model,KEYS)
    print('distinct orders',alternatives)
    save('independent.json',model)
    save('search.json',dict(traces=log,orders=alternatives,seconds=time.perf_counter()-start))

def question():
    from collections import Counter
    model=load('independent.json')
    choices=load('search.json')['orders']
    probes=[]
    # Rank possible requests by how many pairs of possible models they separate.
    for i,entries in enumerate(training()):
        with make(entries) as path:
            rows=list(stream(path))
            for k in range(2,len(KEYS)+1):
                for subset in itertools.combinations(KEYS,k):
                    alts=[apply(dict(model,priority=p),subset,rows) for p in choices]
                    counts=Counter(alts)
                    gain=len(choices)**2-sum(v*v for v in counts.values())
                    probes.append((-gain,k,i,subset,alts))
    score,k,i,subset,alts=min(probes)
    if score==0:raise ValueError('no discriminating cases')
    with make(list(training())[i]) as p:
        rows=list(stream(p))
        answer=observe(p,subset)
        alts=[apply(dict(model,priority=o),subset,rows) for o in choices]
    winners=[order for o,order in zip(alts,choices) if o==answer]
    assert winners
    save('question.json',dict(training_case=i,subset=subset,candidates=[a.decode() for a in alts],
                               answer=answer.decode(),retained=winners))
    model['priority']=winners[0]
    save('ordered.json',model)
    print(i,subset,winners)
if __name__=='__main__':
    run()
    question()
