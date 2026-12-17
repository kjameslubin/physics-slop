from compare import *
from policy import Policy
from nested import solve
def variants(p):
    a,t,b=p[:6],p[6:7],p[7:]
    inter=tuple(v for pair in zip(a,b) for v in pair)
    choices={'intact':p,'boundary':a[:3]+t+a[3:]+b,'interior':a[:1]+t+a[1:]+b,
             'interleaved':inter[:6]+t+inter[6:]}
    assert all(sorted(q)==sorted(p) and len(q)==13 for q in choices.values())
    return choices
def solve_pair(s):
    seed=s+270000+int(s==29)
    eng=Engine(s)
    policy=Policy(eng,'random',s)
    raw=policy.actions[:6]
    for i,(level,p) in enumerate(world.stream(seed)[0][:104]):
        items=world.examples(seed,i)
        group=variants(p) if i>=56 else {'warmup':p}
        keys=list(group)
        j=i%len(keys)
        for k,variant in enumerate(keys[j:]+keys[:j]):
            y=world.answer(group[variant],items)
            modes=('plain','mined') if (i//len(keys)+k+s)%2 else ('mined','plain')
            for mode in modes:
                actions=policy.actions if mode=='mined' else raw
                bill=Bill()
                t0=perf_counter()
                q,code,stage,extra=solve(eng,items,y,bill,actions)
                if i<56 and mode=='mined':
                    policy.update(q,items,y,bill)
                elapsed=perf_counter()-t0
                yield dict(model=s,seed=seed,task=i,variant=variant,mode=mode,program=q,
                           library=len(policy.actions[6::2]) if mode=='mined' else 0,
                           hit=int(stage==2),steps=bill.steps,extra=extra,seconds=elapsed)
def check(rs):
    for s in SEEDS:
        seed=s+270000+int(s==29)
        eng=Engine(s)
        cases=world.stream(seed)[0]
        for r in (z for z in rs if z['model']==s):
            i,p=r['task'],r['program']
            orig=cases[i][1]
            q=orig if i<56 else variants(orig)[r['variant']]
            a=world.examples(seed,i)
            b=world.examples(seed,i,True)
            assert set(map(tuple,a.T)).isdisjoint(map(tuple,b.T))
            n=0
            if p is not None:
                assert np.mean(eng.run(p,a)==world.answer(q,a))>=.95
                n=int(np.sum(eng.run(p,b)==world.answer(q,b)))
            yield dict(**r,correct=n,passed=int(n>=.95*1024))
def summary(rows):
    for v in ('warmup','intact','boundary','interior','interleaved'):
        for m in ('plain','mined'):
            rs=[r for r in rows if r['mode']==m and r['variant']==v]
            yield dict(variant=v,mode=m,n=len(rs),**{k:sum(r[k] for r in rs)
                        for k in ('passed','correct','hit','steps','extra','seconds')})
if __name__=='__main__':
    path=D/'transfer-fit.json'
    if sys.argv[1]=='fit':
        results=[]
        for s in SEEDS:
            results.extend(solve_pair(s))
            print(s,'finished',flush=True)
        path.write_text(json.dumps(results,separators=(',',':'))+'\n')
        files=[D/'transfer.md',D/'transfer.py',D/'compare.py',ROOT/'world.py',ROOT/'engine.py',ROOT/'policy.py',ROOT/'nested.py',path]
        (D/'transfer.sha256').write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+os.path.relpath(f,D)+'\n' for f in files))
    elif sys.argv[1]=='score':
        rows=list(check(json.loads(path.read_text())))
        write(D/'transfer-scores.csv',rows)
        write(D/'transfer-summary.csv',list(summary(rows)))
