from compare import *
from policy import Policy

class Joined(Reuse):
    def __init__(self,engine,policy):
        self.engine=engine
        self.policy=policy
    def library(self):
        return self.policy.actions

def paired(model,seed):
    eng=Engine(model)
    cases=world.stream(seed)[0]
    original=Policy(eng,'guided',model)
    swapped=Policy(eng,'random',model)
    aligned=Joined(eng,original)
    joined=Joined(eng,swapped)
    for i,(_,truth) in enumerate(cases):
        X=world.examples(seed,i)
        y=world.answer(truth,X)
        # Diagnostic before any arm sees results from the current task.
        ab=Bill()
        ap=aligned.probe(X,y,ab)
        modes=['base','guided','join']
        for mode in modes[i%3:]+modes[:i%3]:
            bill=Bill()
            now=perf_counter()
            if mode=='base':
                p=None
            elif mode=='guided':
                p,_=original.beam(X,y,bill)
            else:
                p=joined.probe(X,y,bill)
            hit=p is not None
            probe=bill.steps
            if not hit:
                p=meet(eng,X,y,bill)
            if mode!='base':
                (original if mode=='guided' else swapped).update(p,X,y,bill)
            elapsed=perf_counter()-now
            yield dict(model=model,seed=seed,mode=mode,pos=i,task=i,program=p,hit=int(hit),
                       probe=probe,steps=bill.steps,checks=bill.verify,seconds=elapsed,macs=bill.macs,
                       aligned_hit=int(ap is not None),aligned_steps=ab.steps)

def aggregate(rows):
    for level in ['all','short','middle','deep','unrelated','deep_first','deep_last']:
        for m in ['base','guided','join']:
            def choose(r):
                if level=='all':return True
                if level=='deep_first':return 56<=r['task']<80
                if level=='deep_last':return 80<=r['task']<104
                return r['level']==level
            rs=[r for r in rows if r['mode']==m and choose(r)]
            total=lambda k:sum(r[k] for r in rs)
            yield dict(level=level,mode=m,n=len(rs),solved=total('passed'),early=total('hit'),
                       correct=total('correct'),records=total('total'),accuracy=total('correct')/total('total'),
                       steps=total('steps'),avg_steps=total('steps')/len(rs),seconds=total('seconds'),
                       macs=total('macs'),aligned_hit=total('aligned_hit') if m=='guided' else '')

if __name__=='__main__':
    op,name=sys.argv[1:]
    assert name in ('replica','original')
    path=D/(name+'-fit.json')
    if op=='fit':
        results=[]
        for s in SEEDS:
            results.extend(paired(s,s+(180000 if name=='replica' else 0)))
            print(s,'finished',flush=True)
        path.write_text(json.dumps(results,separators=(',',':'))+'\n')
        files=[D/'matched.md',D/'matched.py',D/'compare.py',ROOT/'world.py',ROOT/'engine.py',ROOT/'policy.py',path]
        (D/(name+'.sha256')).write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+os.path.relpath(f,D)+'\n' for f in files))
    elif op=='score':
        rows=score(json.loads(path.read_text()))
        write(D/(name+'-scores.csv'),rows)
        write(D/(name+'-summary.csv'),list(aggregate(rows)))
    else:
        raise ValueError(op)
