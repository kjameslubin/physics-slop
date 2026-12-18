from solve import *
from suites import suite,unix
import itertools

BOUND=144

def discover():
    hist=list(suite('history'))
    start=ms()
    stored=[]
    for i,t in enumerate(hist):
        checks=[]
        for seed in (14,52,90):
            r=fit_task(t,pack(seed=seed))
            checks.append(r)
            if r['valid']:break
        stored.append(dict(tid=t.tid,family=t.family,tries=checks,success=r['valid']))
    elapsed=ms()-start
    check_start=ms()
    for t in hist:assert unix(t.demos[0],t.code)==t.goals[0]
    rec=dict(records=stored,search_ms=elapsed,teacher_audit_ms=ms()-check_start)
    save('history.json',rec)
    print('Discovery',sum(row['success'] for row in stored),'/',len(hist),round(elapsed),'ms',flush=True)
    return hist,stored

def sample(task,record,rng):
    # Each decision is an independent starting point. There is no reward
    # for recognizing that the candidate itself is already a full answer.
    args=bindings(task.demos)
    want=prepare(task.goals)
    steps=[tuple(choice[0]) for choice in record['tries'][-1]['trace']] if record['success'] else [None]
    xs=initial(task.demos);prev=()
    for idx,next_step in enumerate(steps):
        lib=pack(seed=rng.randrange(1000000))
        choices={}
        for code,fn,_ in lib[isinstance(xs[0],int)]:
            state=tuple(fn(x,a) for x,a in zip(xs,args))
            if state==xs or output(state)==task.goals:continue
            if state not in choices or code==next_step:choices[state]=code
        pairs=list(choices.items())
        rng.shuffle(pairs)
        # Cover known successors, high-rated alternatives and random distractors.
        top=sorted(pairs,key=lambda b:review(measure(b[0],want)),reverse=True)[:3]
        selected={}
        for pair in [p for p in pairs if p[1]==next_step]+top+pairs:
            selected[pair[0]]=pair[1]
            if len(selected)==8:break
        for state,code in selected.items():
            assert output(state)!=task.goals
            t0=ms()
            outcome=search(state,args,task.goals,lib,budget=BOUND,width=3,depth=5,profile=False)
            duration=ms()-t0
            path=prev+code
            found=outcome['program']
            ok=bool(found and trusted(task,path+found))
            n=outcome['proposals']
            yield dict(task=task.tid,stage=idx,prefix=prev,choice=code,inputs=measure(state,want),
                       limit=BOUND,proposals=n,raw_steps=outcome['raw_steps'],ms=duration,success=int(ok),
                       reward=ok*(1.-.8*n/BOUND),fit=found)
        if next_step:
            xs=tuple(atom(x,a,next_step) for x,a in zip(xs,args))
            prev+=next_step

if __name__=='__main__':
    hist,rows=discover()
    start=ms();rng=random.Random(5362)
    allrows=[r for task,rec in zip(hist,rows) for r in sample(task,rec,rng)]
    report=dict(elapsed=ms()-start,labels=len(allrows),successes=sum(r['success'] for r in allrows),
                proposed=sum(r['proposals'] for r in allrows),false_fits=sum(bool(r['fit'] and not r['success']) for r in allrows))
    with (ROOT/'branches.jsonl').open('w') as f:
        for r in allrows:f.write(json.dumps(r)+'\n')
    save('rollouts.json',report)
    print(report,flush=True)
