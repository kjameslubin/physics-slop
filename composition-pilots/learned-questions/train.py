"""Evolve a bank of reusable questions from unlabeled program disagreements."""
from core import *

ARGS=(b'mu',b'nu',b'pi')
ATOMS=ARGS+(b'd',b'k',b'v')
STARTS=16
STEPS=96

def initial(rng):
    rows=[]
    for _ in range(14):
        if rows and rng.random()<.17:
            rows.append(rng.choice(rows))
        else:
            seq=[rng.choice(ATOMS) for i in range(rng.randint(1,4))]
            rows.append(b' '.join(seq))
    return tuple(rows)

def vary(seq,rng):
    out=list(seq)
    a,b=rng.sample(range(len(out)),2)
    line=out[a]
    i=rng.randint(0,len(line))
    atom=rng.choice(ATOMS)
    op=rng.randrange(9)
    if op==0:out[a],out[b]=out[b],out[a]
    elif op==1:out[a]=out[b]
    elif op==2:out[a]=line[:i]+atom+line[i:]
    elif op==3:out[a]=line[:i]+line[i+1:]
    elif op==4:out[a]=line.swapcase()
    elif op==5:out[a]=line[:i]+b' '+line[i:]
    elif op==6:out[a]=line+out[b]
    elif op==7:out[a]=line[:i]+out[b][rng.randint(0,len(out[b])):]
    else:out[a]=atom
    out[a]=out[a][:28]
    return tuple(out) if 0<sum(map(len,out))<=210 else seq

def as_case(rows):
    return tuple(r+b'\n' for r in rows),ARGS

def collect():
    start=time_ms()
    data=[]
    lib=vocabularies()['screened']
    w=policy()
    # The previous test split is now development data. Never inspect its guards.
    for j,t in enumerate(chain.from_iterable(suite(k) for k in ('history','calibrate','promote','final'))):
        res=fit(t.demos,t.goals,engine.pack(lib,1009+997*j),w)
        paths,cost=rivals(t.demos,t.goals,res,1337+j)
        data.append(dict(id=t.tid,paths=paths,edits=cost,proposals=res['proposals'],
                         primitive_steps=res['raw_steps']))
    return data,time_ms()-start

def evolve(data):
    start=time_ms()
    programs={}
    groups=[]
    for r in data:
        if len(r['paths'])<2:continue
        groups.append([programs.setdefault(tuple(p),len(programs)) for p in r['paths']])
    costs=sum(map(len,programs))
    cache={}
    def quality(rows):
        if rows not in cache:
            x=as_case(rows)
            pred=[predict(x,p) for p in programs]
            cache[rows]=sum(disagreement([pred[i] for i in group]) for group in groups)/len(groups)
        return cache[rows]
    bank=[]
    for i in range(STARTS):
        rng=random.Random(718113+i)
        rows=original=initial(rng)
        history=[quality(rows)]
        for step in range(STEPS):
            trial=vary(rows,rng)
            if quality(trial)>=quality(rows):rows=trial
            history.append(quality(rows))
        bank.append(dict(initial=record(as_case(original)),evolved=record(as_case(rows)),
                         initial_score=history[0],score=history[-1],curve=history))
    return dict(bank=bank,committees=len(groups),programs=len(programs),
                evaluated=len(cache),primitive_steps=len(cache)*costs,ms=time_ms()-start)

if __name__=='__main__':
    previous_lock()
    assert not (HERE/'freeze.json').exists()
    rows,elapsed=collect()
    write('prior.json',rows)
    report=evolve(rows)
    report.update(collect_ms=elapsed,prior_tasks=len(rows),prior_fits=sum(bool(r['paths']) for r in rows))
    write('bank.json',report)
    print({k:v for k,v in report.items() if k!='bank'})
    print('best initial and final',max(q['initial_score'] for q in report['bank']),max(q['score'] for q in report['bank']))
    print(max(report['bank'],key=lambda x:x['score'])['evolved'])
