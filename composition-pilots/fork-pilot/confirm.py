"""Common checkpoint selection on validation only. Run fit before test."""
import addition as a
from addition import *
import hashlib
a.BUDGETS=tuple(range(4,121,4))
OPTIONS={f'{arm}_{lr}':(arm,lr*.001) for arm in ['append','replay50','replay75','rebuild'] for lr in [1,3]}
def setup(weights,seed,tr,key):
    branch,rate=OPTIONS[key]
    table=weights['code_sensor']
    x,u,z=tr.reshape(-1,3).T
    features=np.hstack([table[x],table[u]])
    if branch=='append':
        initw=init([32,96,96,16],seed*100+3)
        frac=0
    else:
        features=np.hstack((features,TAGS[np.arange(len(x))//4096]))
        initw=init([36,180,180,16],seed*100+4) if branch=='rebuild' else expand(weights,180)
        frac=.5 if branch=='replay50' else .75
    return learn(initw,features,table[z],seed,frac,rate),initw
def ops(weights,key,p):
    if key.startswith('append'):return [expand(weights,180)]*3+[p]
    return [p]*4

def fitcheck():
    d=load('additional.npz')
    dev=[tuple(d[l+str(i)] for l in 'sou') for i in (2,3)]
    histories={}
    chosen={}
    for key in OPTIONS:
        work=[]
        for s in SEEDS:
            weights=load(f'weights-{s}.npz')
            traj,p=setup(weights,s,d['tr'],key)
            work.append((weights,trajectory(traj,p,weights,key,dev)))
        history=[]
        for block in a.BUDGETS:
            sets=[next(z) for w,z in work]
            costs=[v[0] for v in sets]
            history.append(costs)
            if all(z['old']>=.99 and z['mixed']>=.95 for z in costs):
                arrays={f'w{j}_{k}':v for j,(_,p) in enumerate(sets) for k,v in enumerate(p)}
                np.savez(ROOT/f'checkpoint-{key}.npz',**arrays)
                chosen[key]=(costs[0]['macs'],-min(row['mixed'] for row in costs),key)
                break
        print(key,block,key in chosen,flush=True)
        histories[key]=history
        save('validation-curves.json',histories)
    picks={}
    for family in ('append','replay','rebuild'):
        opts=[v for k,v in chosen.items() if k.startswith(family)]
        if opts:picks[family]=min(opts)[-1]
    save('selected.json',picks)
    paths=['selected.json','validation-curves.json']+[f'checkpoint-{k}.npz' for k in picks.values()]
    (ROOT/'selected.sha256').write_text(''.join(hashlib.sha256((ROOT/k).read_bytes()).hexdigest()+'  '+k+'\n' for k in paths))
def trajectory(traj,p,weights,key,dev):
    for cost in traj:
        perf=[float((test(ops(weights,key,p),weights['code_sensor'],g)==g[0][:,-1]).mean()) for g in dev]
        yield dict(**cost,old=perf[0],mixed=perf[1]),p
def fresh():
    d=load('additional.npz')
    excl=np.zeros((4,256,256),bool)
    for k,(x,u,_) in enumerate(d['tr'].transpose(0,2,1)):excl[k,x,u]=True
    for i in range(4):
        s,o,u=[d[l+str(i)] for l in 'sou']
        excl[o,s[:,:-1],u]=True
    orig=load()
    excl[orig['orders'],orig['states'][:,:-1],orig['controls']]=True
    rng=np.random.default_rng(77313)
    assert (~excl).sum(2).min()>=120
    pool=(rng.random(excl.shape)+excl*2).argsort(2)[:,:,:120]
    return [programs(rng,2400,f,pool) for f in (False,True)]
def evaluate_fresh():
    for line in (ROOT/'selected.sha256').read_text().splitlines():
        sha,f=line.split()
        assert hashlib.sha256((ROOT/f).read_bytes()).hexdigest()==sha
    chosen=json.loads((ROOT/'selected.json').read_text())
    curves=json.loads((ROOT/'validation-curves.json').read_text())
    sets=fresh()
    arrays={l+str(i):t for i,ss in enumerate(sets) for l,t in zip('sou',ss)}
    records={}
    for family,key in chosen.items():
        spec=load(f'checkpoint-{key}.npz')
        records[family]=[]
        replies=[]
        for j,seed in enumerate(SEEDS):
            f=load(f'weights-{seed}.npz')
            base=json.loads((ROOT/f'cost-{seed}.json').read_text())[JOINT[180]]
            m=curves[key][-1][j]
            table=f['code_sensor']
            p=params(spec,f'w{j}')
            old=test([expand(f,180)]*4,table,sets[0])
            ans=np.stack([test(ops(f,key,p),table,gs) for gs in sets])
            replies.append(ans)
            correct=[int((ans[b]==gs[0][:,-1]).sum()) for b,gs in enumerate(sets)]
            records[family].append(dict(seed=seed,recipe=key,old=correct[0],mixed=correct[1],
             changed=int((old!=ans[0]).sum()),extra_parameters=14032 if family=='append' else 180,
             update_macs=m['macs'],total_macs=base['training_macs']+m['macs'],examples=m['examples'],
             replay=m['old_examples'],update_seconds=m['seconds'],lifetime_seconds=base['seconds']+m['seconds']))
        arrays[family]=np.stack(replies)
        print(family,key,{k:round(float(np.mean([v[k] for v in records[family]])),6) for k in records[family][0] if k not in ('seed','recipe')})
    records['validation_grid_training_macs']=sum(z['macs'] for run in curves.values() for z in run[-1])
    records['validation_grid_training_seconds']=sum(z['seconds'] for run in curves.values() for z in run[-1])
    save('confirmation.json',records)
    np.savez(ROOT/'confirmation.npz',**arrays)
if __name__=='__main__':
    if sys.argv[1]=='fit':fitcheck()
    elif sys.argv[1]=='test':evaluate_fresh()
