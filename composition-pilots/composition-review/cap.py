from compare import *
import inspect
import nested
from policy import Policy

def set_limit(n,src=inspect.getsource(nested.bidirectional)):
    assert src.count('checked>=32')==2
    exec(src.replace('checked>=32',f'checked>={n}'),vars(nested))

def measure(m,mode,limit):
    eng=Engine(m)
    policy=Policy(eng,'random',m)
    seed=m+nested.SHIFT
    saved=json.loads((ROOT/f'choices-{mode}-{m}.json').read_text())
    for i,(_,truth) in enumerate(world.stream(seed)[0]):
        x=world.examples(seed,i)
        y=world.answer(truth,x)
        bill=Bill()
        start=perf_counter()
        p,_,stage,_=nested.solve(eng,x,y,bill,policy.actions)
        seconds=perf_counter()-start
        primary_steps=bill.steps
        retry=None
        again=0
        if limit>32 and p is None:
            start=perf_counter()
            retry,*_=nested.solve(eng,np.roll(x,-2,axis=1),np.roll(y,-2),bill,policy.actions)
            again=perf_counter()-start
        start=perf_counter()
        if mode=='mined':
            policy.update(p,x,y,bill)
        seconds+=perf_counter()-start
        if limit==32:
            assert saved[i]['program']==(list(p) if p is not None else None)
            assert saved[i]['steps']==primary_steps
        yield dict(model=m,seed=seed,mode=mode,task=i,limit=limit,program=p,hit=int(stage==2),
                   steps=primary_steps,seconds=seconds,retry=retry,retry_steps=bill.steps-primary_steps,
                   retry_seconds=again,checks=bill.verify)

def evaluate(allrows):
    for n in (32,1024):
        rows=[r for r in allrows if r['limit']==n]
        primary=score(rows)
        retry=score([dict(r,program=r['program'] if r['program'] is not None else r['retry']) for r in rows])
        for a,b in zip(primary,retry):
            assert (a['model'],a['mode'],a['task'])==(b['model'],b['mode'],b['task'])
            yield dict(**a,after_retry=b['passed'],correct_after_retry=b['correct'])

def totals(rows):
    for n in (32,1024):
        for mode in ('plain','mined'):
            rs=[r for r in rows if r['limit']==n and r['mode']==mode]
            yield dict(limit=n,mode=mode,n=len(rs),**{k:sum(r[k] for r in rs)
                     for k in ('passed','after_retry','correct','correct_after_retry','steps','retry_steps','seconds','retry_seconds')})
if __name__=='__main__':
    path=D/'cap-fit.json'
    if sys.argv[1]=='fit':
        data=[]
        for limit in (32,1024):
            set_limit(limit)
            for s in SEEDS:
                for arm in ('plain','mined'):
                    data.extend(measure(s,arm,limit))
                print(limit,s,'ok',flush=True)
        path.write_text(json.dumps(data,separators=(',',':'))+'\n')
        files=[D/'cap.md',D/'cap.py',D/'compare.py',ROOT/'world.py',ROOT/'engine.py',ROOT/'policy.py',ROOT/'nested.py',path]
        (D/'cap.sha256').write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+os.path.relpath(f,D)+'\n' for f in files))
    elif sys.argv[1]=='score':
        rows=list(evaluate(json.loads(path.read_text())))
        write(D/'cap-scores.csv',rows)
        write(D/'cap-summary.csv',list(totals(rows)))
