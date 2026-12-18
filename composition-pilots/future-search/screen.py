"""Tune only on development suites. Interleave arms to reduce timing drift."""
import statistics as st
import itertools,gc
from solve import *
from suites import suite,unix

DEADLINES=(1,3,10,25,60,120)
BUDGET=60
RULES=('review','future','blend')
HAND=[('arg'+str(i),'has','keep') for i in range(3)]+[
      ('unique','sort'),('left','unique'),('right','unique')]+[
      ('arg'+str(i),'has','reject') for i in range(3)]+[('words','unique')]

def policy():
    with np.load(ROOT/'policy.npz',allow_pickle=False) as f:return [f['arr_'+str(i)] for i in range(6)]

def timed(tasks,arms,p,seed,reps=3):
    # One fit, no test labels available to the search. Record the first fit
    # and refuse disagreement in any repeat, including misses.
    data={a:[] for a in arms}
    t0=ms()
    for j,t in enumerate(tasks):
        libs={a:pack(calls,seed+997*j,backend) for a,(kind,calls,backend) in arms.items()}
        shuffled=list(arms)
        random.Random(seed*101+j).shuffle(shuffled)
        measures={a:[] for a in arms}
        for k in range(reps):
            shuffled=shuffled[1:]+shuffled[:1]
            for a in shuffled:
                kind=arms[a][0]
                r=fit_task(t,libs[a],kind,p)
                measures[a].append(r)
        for a,runs in measures.items():
            r=dict(runs[0])
            for k in ('valid','trace','program','proposals','raw_steps','macro_attempts','expanded','scored'):
                assert all(x[k]==r[k] for x in runs),k
            r.update(tid=t.tid,family=t.family,fit_times=[x['elapsed'] for x in runs])
            for k in ('elapsed','scoring_ms','execution_ms','check_ms'):
                r[k]=st.median(x[k] for x in runs)
            data[a].append(r)
    return data,ms()-t0

def metrics(rows):
    hits=[r for r in rows if r['valid'] and r['elapsed']<=BUDGET]
    charged=sum(r['elapsed'] for r in hits)+BUDGET*(len(rows)-len(hits))
    return dict(n=len(rows),solves=len(hits),verified=sum(r['valid'] for r in rows),
        false_fits=sum(r['program'] is not None and not r['valid'] for r in rows),
        charged_ms=charged,throughput=1000*len(hits)/charged if charged else 0,
        utility=1-charged/(len(rows)*BUDGET),
        curve={str(t):sum(r['valid'] and r['elapsed']<=t for r in rows) for t in DEADLINES},
        rep_solves=[sum(r['valid'] and r['fit_times'][k]<=BUDGET for r in rows) for k in range(3)],
        **{k:sum(r[k] for r in rows) for k in ['elapsed','scoring_ms','execution_ms','check_ms','proposals','raw_steps','macro_attempts']})

def main():
    start=ms()
    p=policy()
    cal=list(suite('calibrate'))
    val=list(suite('promote'))
    for t in cal+val:assert unix(t.demos[0],t.code)==t.goals[0]
    setup=ms()-start
    # Warm a single calibration run per method before measuring.
    for kind in RULES:fit_task(cal[0],pack(),kind,p)
    data,duration=timed(cal,{kind:(kind,[],'macro') for kind in RULES},p,317)
    summaries={k:metrics(rows) for k,rows in data.items()}
    winner=max(RULES,key=lambda k:summaries[k]['utility'])
    save('calibration.json',dict(setup_ms=setup,elapsed_ms=duration,chosen=winner,summary=summaries,runs=data))
    print('calibration',[(k,v['solves'],round(v['utility'],4)) for k,v in summaries.items()],winner,flush=True)
    selected=[]
    offers=load('candidates.json')['shortlist']
    ledger=[]
    for i,candidate in enumerate(offers):
        new=selected+[tuple(candidate['body'])]
        paired={'current':(winner,selected,'macro'),'new':(winner,new,'macro')}
        data,duration=timed(val,paired,p,625)
        before,after=(metrics(data[k]) for k in ('current','new'))
        accept=(after['throughput']>before['throughput']*1.02 and after['solves']>=before['solves'])
        ledger.append(dict(index=i,prior=selected,proposal=candidate['body'],before=before,after=after,
                           accepted=accept,elapsed_ms=duration))
        save(f'pair-{i}.json',data)
        if accept:selected=new
        print('candidate',i,candidate['body'],before['solves'],after['solves'],round(before['throughput'],2),round(after['throughput'],2),accept,flush=True)
    save('screening.json',dict(ledger=ledger,elapsed_ms=sum(r['elapsed_ms'] for r in ledger)))
    active=selected or [tuple(c['body']) for c in offers[:3]]
    save('selection.json',dict(rule=winner,selected=selected,experimental=active,hand=HAND[:len(active)],
                               diagnostic_only=not bool(selected),deadlines=DEADLINES))
if __name__=='__main__':main()
