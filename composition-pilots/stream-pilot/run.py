"""Online fitting. Never request a test row."""
from engine import DIR, SEEDS, Engine, Bill, np, json, meet, perf_counter
from world import stream,examples,answer
import sys

def run(seed,arm):
    e=Engine(seed)
    cases,_,_=stream(seed)
    data=[]
    state=None
    if arm!='meet':
        from policy import Policy
        state=Policy(e,arm,seed)
    for i,(_,truth) in enumerate(cases):
        items=examples(seed,i)
        y=answer(truth,items)
        bill=Bill()
        now=perf_counter()
        if state:
            p,trace=state.beam(items,y,bill)
        else:
            p,trace=None,None
        beamsteps=bill.steps
        before=perf_counter()
        fallback=p is None
        if fallback:
            p=meet(e,items,y,bill)
        found=perf_counter()
        searchsteps=bill.steps
        info=state.update(p,items,y,bill) if state else {}
        end=perf_counter()
        data.append(dict(index=i,program=p,beam_trace=trace,beam_hit=not fallback,
                         beam_steps=beamsteps,search_steps=searchsteps,steps=bill.steps,
                         candidates=bill.candidates,checks=bill.verify,
                         macs=bill.macs,beam_s=before-now,fallback_s=found-before if fallback else 0,
                         update_s=end-found,seconds=end-now,heat=dict(bill.hit),**info))
    (DIR/f'choices-{arm}-{seed}.json').write_text(json.dumps(data,indent=1)+'\n')
    print(arm,seed,'solved',sum(d['program'] is not None for d in data),
          'beam',sum(d['beam_hit'] for d in data),'skills',len(data[-1].get('library',[])),
          'seconds',round(sum(d['seconds'] for d in data),2),flush=True)
if __name__=='__main__':
    for arm in (sys.argv[1:] or ('meet','fixed','random','guided')):
        for seed in SEEDS:
            run(seed,arm)
