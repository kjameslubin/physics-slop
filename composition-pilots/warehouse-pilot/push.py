"""Use simple one-crate questions to guide two-crate planning. See push-plan.md."""
from learn import SEEDS, HOME, np, json, time, DIST, train, readmodel
from warehouse import STEP, CELLS, make, unpack, move, replay, ACTIONS
from pilot import BUDGET
from transfer import load, save
import heapq, csv

def reach(walls,g):
    # From c, look for possible predecessors p. The robot must fit one more square back.
    todo=[g]
    seen={g}
    while todo:
        c=todo.pop()
        for k in STEP:
            p=c+k
            if p not in walls and p not in seen and p+k not in walls:
                seen.add(p)
                todo.append(p)
    return seen,4*len(seen)

def inputs(walls,goals):
    # 49 local occupancy bits and two signed goal displacements encoded separately.
    free=[p for p in CELLS if p not in walls]
    assert len(free)==32
    q=np.array(free)
    x=q%8
    y=q//8
    mask=np.ones((12,12),dtype='f')
    mask[y+2,x+2]=0
    a=np.zeros((len(goals),32,71),dtype='f')
    a[:,:,:49]=np.lib.stride_tricks.sliding_window_view(mask,(7,7))[y-1,x-1].reshape(32,49)
    for i,g in enumerate(goals):
        a[i,np.arange(32),49+5+g%8-x]=1
        a[i,np.arange(32),60+5+g//8-y]=1
    return a.reshape(-1,71),free

def fit(x,y,seed):
    rng=np.random.default_rng(seed)
    params=[rng.normal(0,.13,(71,64)).astype('f'),np.zeros(64,'f'),
            rng.normal(0,.13,64).astype('f'),np.zeros(1,'f')]
    m=[np.zeros_like(p) for p in params]
    v=[np.zeros_like(p) for p in params]
    step=0
    for epoch in range(20):
        for ix in np.array_split(rng.permutation(len(x)),375):
            step+=1
            a,b,c,d=params
            obs=x[ix]
            h=np.maximum(obs@a+b,0)
            z=h@c+d
            dz=(1/(1+np.exp(-np.clip(z,-40,40)))-y[ix])/len(ix)
            dh=dz[:,None]*c*(h>0)
            grads=(obs.T@dh,dh.sum(0),h.T@dz,dz.sum(keepdims=True))
            rate=np.float32(.004*(1-.8*epoch/20)*np.sqrt(1-.999**step)/(1-.9**step))
            for p,u,w,grad in zip(params,m,v,grads):
                u*=.9
                u+=.1*grad
                w*=.999
                w+=.001*grad*grad
                p-=rate*u/(np.sqrt(w)+1e-8)
    np.savez(HOME/f'push-{seed}.npz',*params)
    return dict(seed=seed,steps=step,parameters=sum(p.size for p in params))

def setup():
    xx=[]
    yy=[]
    checks=0
    t=time.perf_counter()
    for row in load('practice'):
        s,goals,walls=unpack(row)
        mat,free=inputs(walls,goals)
        ok,n=reach(walls,goals[0])
        assert s[2][0] in ok
        checks+=n
        xx.append(mat)
        yy.extend(p in ok for p in free)
    x=np.concatenate(xx)
    y=np.array(yy,dtype='f')
    meta=dict(examples=len(x),checks=checks,positive=float(y.mean()),prep_seconds=time.perf_counter()-t,models=[])
    for seed in SEEDS:
        t=time.perf_counter()
        out=fit(x,y,seed)
        meta['models'].append(dict(**out,seconds=time.perf_counter()-t))
    print(meta,flush=True)
    excluded={tuple(r['walls']) for name in ('practice','test','hard-practice','transfer-test') for r in load(name)}
    meta['test']=make('push-test',2,600,12,29591,excluded)
    save('push-training',meta)

def estimates(method,goals,walls,params):
    if method=='fixed':
        return (set(),set()),0
    if method=='corners':
        stuck={k for k in CELLS if k not in walls and (k-1 in walls or k+1 in walls) and (k-8 in walls or k+8 in walls)}
        return tuple(stuck-{g} for g in goals),32
    if method=='exact':
        free=set(CELLS)-walls
        est=[reach(walls,g) for g in goals]
        return tuple(free-ok for ok,_ in est),sum(n for _,n in est)
    assert method=='learned'
    x,free=inputs(walls,goals)
    a,b,c,d=params
    ok=(np.maximum(x@a+b,0)@c+d>=0).reshape(2,32)
    return tuple({p for p,v in zip(free,k) if not v} for k in ok),len(x)

def priority(s,goals,blocked):
    p,_,(a,c)=s
    x,y=goals
    u,v=blocked
    r=((a in u)+(c in v),DIST[a][x]+DIST[c][y])
    k=((a in v)+(c in u),DIST[a][y]+DIST[c][x])
    if k<r or (k==r and (a==y or c==x)):
        x,y=y,x
    if a==x or (c!=y and DIST[p][a]>DIST[p][c]): a=c
    return (*min(r,k),DIST[p][a])

def solve(start,goals,walls,blocked):
    queue=[(*priority(start,goals,blocked),0,start,'')]
    seen={start}
    calls=0
    while queue and calls<BUDGET:
        *_,s,path=heapq.heappop(queue)
        for action in ACTIONS:
            if calls==BUDGET: break
            nxt=move(s,action,walls)
            calls+=1
            if nxt is None or nxt in seen: continue
            if nxt[2]==goals: return path+action,calls
            seen.add(nxt)
            heapq.heappush(queue,(*priority(nxt,goals,blocked),len(seen),nxt,path+action))
    return '',calls

def run():
    data=load('push-test')
    records=[]
    methods=['fixed','corners','exact','learned']
    for j,seed in enumerate(SEEDS):
        params=readmodel(seed,'push')
        for row in data:
            start,goals,walls=unpack(row)
            offset=(row['id']+j)%4
            results={}
            for method in methods[offset:]+methods[:offset]:
                tick=time.perf_counter()
                blocked,work=estimates(method,goals,walls,params)
                path,calls=solve(start,goals,walls,blocked)
                seconds=time.perf_counter()-tick
                if path:
                    replay(row,path)
                    assert len(path)>=row['shortest']
                results[method]=blocked
                record=dict(puzzle=row['id'],seed=seed,method=method,solved=int(bool(path)),
                            calls=calls,prep_units=work,seconds=round(seconds,8),path=path,
                            n_moves=len(path),shortest=row['shortest'],missed=0,false_alarm=0)
                records.append(record)
                if method=='learned': target=record
            target['missed']=sum(len(x-y) for x,y in zip(results['exact'],results['learned']))
            target['false_alarm']=sum(len(y-x) for x,y in zip(results['exact'],results['learned']))
        print(seed,{m:sum(r['solved'] for r in records if r['seed']==seed and r['method']==m) for m in methods},flush=True)
    with (HOME/'push.csv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=records[0].keys())
        writer.writeheader()
        writer.writerows(records)

if __name__=='__main__':
    setup()
    run()
