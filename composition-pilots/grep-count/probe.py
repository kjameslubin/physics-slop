"""Generate distinguishing inputs from training patterns without held-out data."""
from collections import Counter
from itertools import product
from tempfile import TemporaryDirectory
from time import perf_counter
from cases import demos,put,utility,MODES
from engine import TYPES,Demo,fit,execute
from train import save,main

def generate(ds):
    # Bound the pool before looking at any answers. Exclude the missing path.
    pats=sorted({d.pattern for d in ds if d.data is not None}, key=lambda s:(len(s),s))
    alphabet=sorted(set(''.join(pats)+'\n'))
    for size in range(1,6):
        for chars in product(alphabet,repeat=size):
            data=''.join(chars).encode()
            for pat in pats:yield data,pat

def predict(policy,data,pat):
    try:return execute(policy,pat,data=data)
    except KeyError:
        raise AssertionError('The demonstrations did not visit a needed state.')

def ask(root,mode,ds):
    all_p=[]
    t=perf_counter()
    work=fit(ds,TYPES,collect=all_p)
    init_ms=(perf_counter()-t)*1000
    report={'enumeration':work,'starting_version_space':len(all_p),'enumeration_ms':init_ms,'questions':[]}
    new=[]
    for _ in range(4):
        if len(all_p)==1:break
        start=perf_counter()
        scores=[]
        trials=steps=0
        for data,pat in generate(ds):
            outcomes=[]
            for p in all_p:
                out,cost,_=predict(p,data,pat)
                outcomes.append(out)
                steps+=cost
                trials+=1
            buckets=Counter(outcomes)
            if len(buckets)>1:
                key=max(buckets.values()),sum(n*n for n in buckets.values()),len(data)+len(pat),data,pat
                scores.append((key,outcomes))
        ms=(perf_counter()-start)*1000
        report.setdefault('selection',[]).append(dict(trials=trials,steps=steps,ms=ms))
        if not scores:break
        key,outcomes=min(scores,key=lambda z:z[0])
        data,pat=key[-2:]
        answer=utility(put(root,data),pat,mode)
        survivors=[p for p,o in zip(all_p,outcomes) if o==answer]
        assert 0<len(survivors)<len(all_p)
        report['questions'].append(dict(pattern=pat,data=data.decode(),answer=[answer[0].decode(),answer[1]],
            votes=[dict(stdout=o[0].decode(),status=o[1],n=n) for o,n in sorted(Counter(outcomes).items())],
            left=len(survivors)))
        new.append(Demo(data,pat,answer))
        all_p=survivors
    report['remaining']=all_p
    return report,new

if __name__=='__main__':
    questions={};extra={}
    with TemporaryDirectory() as tmp:
        from pathlib import Path
        for mode in MODES:
            root=Path(tmp)
            questions[mode],extra[mode]=ask(root,mode,demos(root,mode))
            r=questions[mode]
            print(mode,r['starting_version_space'],r['questions'],r['selection'],flush=True)
    save('probes.json',questions)
    main(extra,'extra-')
