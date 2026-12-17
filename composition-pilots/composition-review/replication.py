from cap import *
def fit_new(s,limit,mode):
    seed=s+360000+int(s==83)
    eng=Engine(s)
    miner=Policy(eng,'random',s)
    for i,(_,truth) in enumerate(world.stream(seed)[0]):
        x=world.examples(seed,i)
        y=world.answer(truth,x)
        bill=Bill()
        start=perf_counter()
        p,_,stage,_=nested.solve(eng,x,y,bill,miner.actions)
        seconds=perf_counter()-start
        primary_steps=bill.steps
        retry=None
        again=0
        if limit>32 and p is None:
            start=perf_counter()
            retry,*_=nested.solve(eng,np.roll(x,-2,axis=1),np.roll(y,-2),bill,miner.actions)
            again=perf_counter()-start
        start=perf_counter()
        if mode=='mined':
            miner.update(p,x,y,bill)
        seconds+=perf_counter()-start
        yield dict(model=s,seed=seed,mode=mode,task=i,limit=limit,program=p,hit=int(stage==2),
                   steps=primary_steps,seconds=seconds,retry=retry,retry_steps=bill.steps-primary_steps,
                   retry_seconds=again,checks=bill.verify)
if __name__=='__main__':
    path=D/'replication-fit.json'
    if sys.argv[1]=='fit':
        data=[]
        for limit in (32,1024):
            set_limit(limit)
            for j,s in enumerate(SEEDS):
                for arm in (('plain','mined') if j%2 else ('mined','plain')):
                    data.extend(fit_new(s,limit,arm))
                print(limit,s,'ok',flush=True)
        path.write_text(json.dumps(data,separators=(',',':'))+'\n')
        files=[D/'replication.md',D/'replication.py',D/'cap.py',D/'compare.py',ROOT/'world.py',ROOT/'engine.py',ROOT/'policy.py',ROOT/'nested.py',path]
        (D/'replication.sha256').write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+os.path.relpath(f,D)+'\n' for f in files))
    elif sys.argv[1]=='score':
        rows=list(evaluate(json.loads(path.read_text())))
        write(D/'replication-scores.csv',rows)
        write(D/'replication-summary.csv',list(totals(rows)))
