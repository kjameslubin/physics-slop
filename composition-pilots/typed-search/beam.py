"""Adapted from functional-os/solve.py. Identical enumeration and state merging."""
from learn import Guide,split
from common import *
from language import step,visible,ms,TYPES,flattened
from guide import soft
from functools import lru_cache

@lru_cache(None)
def policy(groups,mode):
    old=vm.load_policy(True).lib
    lib,items=build()
    additional=[a for a in items if a['name'] in groups]
    for t in lib:
        lib[t]=[a for a in lib[t] if a in old[t] or a[2] in groups]
    if mode.startswith('recent'):
        lib['P'].sort(key=lambda a:-int(a[2][1:]) if a[3]=='call' else 1)
    if mode in ('guide','both'):
        with np.load(HERE/'policy.npz',allow_pickle=False) as archive:
            net=[archive[k] for k in archive.files]
        sample=(np.zeros((1,net[0].shape[0]),'f'),np.full((1,4),len(vm.vocab(old))),None)
        net,_=split(net,old,lib,additional,sample)
        return Guide(lib,net)
    return vm.Policy(lib,None)

def progress(states,goals):
    src=states[0][0];dst=goals[0][0]
    if dst=='I' and src in ('I','PP','SS','S'):
        def closeness(x,y):
            return 1-abs(x-y)/max(1,abs(x),abs(y))
        # Cheap one-step projections. The same projection must fit all demos.
        size=distinct=0.
        for s,(_,y) in zip(states,goals):
            v=s[1]
            if src=='I':size+=closeness(v,y)
            elif src=='S':size+=closeness(len(v.splitlines()),y)
            else:
                size+=closeness(len(v),y)
                if src=='SS':distinct+=closeness(len(set(v)),y)
        return max(size,distinct)/len(goals)
    if dst in ('SS','PP') and src in ('SS','PP'):
        score=0.
        for s,(_,y) in zip(states,goals):
            x=s[1]
            if src=='PP' and dst=='SS':x=[p[-1] for p in x if p]
            m=max(len(x),len(y),1)
            score+=.25*(1-abs(len(x)-len(y))/m)+.75*len(set(x)&set(y))/m
        return score/len(goals)
    if src==dst:return sum(s[1]==y[1] for s,y in zip(states,goals))/len(goals)
    return 0.

def solve(policy,demos,goals,witnesses=(),width=144,budget=20000,depth=13,k=12,learned=True,continuous=True):
    policy.ds=demos
    start=ms()
    disks=list(demos)+list(witnesses)
    for d in disks:d.cost.clear();d.cache.clear()
    initial=tuple(('P',d.start,d.start) for d in disks)
    queue=[(initial,[],policy.start,0.)]
    seen={initial};fits=[];chosen=set()
    use_cwd=len(goals[0])==3
    n=len(goals);work=0;layers=[]
    def finish():
        return dict(fits=fits,attempts=work,elapsed_ms=ms()-start,layers=layers,
                    costs=dict(sum([d.cost for d in disks],Counter())))
    for level in range(depth):
        if not queue:break
        scores=policy.ranks([(x,h) for x,prog,h,value in queue],goals) if learned else None
        choices=[]
        for j,(states,program,h,prior) in enumerate(queue):
            src=states[0][0]
            items=policy.lib[src]
            ids=[policy.ids[src,a[2]] for a in items]
            if learned:logp=np.log(np.maximum(1e-8,soft(scores[j:j+1,ids])[0]))
            for m,(action,idx) in enumerate(zip(items,ids)):
                rank=.82*prior+float(logp[m]) if learned else 0.
                choices.append((rank,j,action,idx))
        if learned:choices.sort(key=lambda x:-x[0])
        pool=[];pending=set()
        for rank,j,action,idx in choices:
            if work>=budget:return finish()
            work+=1
            states,program,h,prior=queue[j]
            z=[]
            for i,d in enumerate(disks):
                x=step(d,states[i],action)
                if i<n and x is None:break
                z.append(x)
            if len(z)!=len(disks):continue
            z=tuple(z)
            if z in seen or z in pending:continue
            pending.add(z)
            path=program+[action]
            if z[0][0]==goals[0][0] and all(visible(x,use_cwd)==y for x,y in zip(z,goals)):
                words=tuple(flattened(path))
                if words not in chosen:
                    chosen.add(words)
                    fits.append(dict(code=[a[2] for a in path],raw=list(words),at=work))
                    if len(fits)==k:return finish()
                continue
            pool.append((z,path,h[1:]+[idx],rank))
        # A value already equal to the requested one can still require a
        # state change. A collection may have the requested cardinality.
        def close(entry):
            state=entry[0];tag=state[0][0];dest=goals[0][0]
            if tag==dest:return all(v[1]==y[1] for v,y in zip(state,goals))
            if tag in ('PP','SS') and dest=='I':
                return all(len(v[1])==y[1] for v,y in zip(state,goals))
            return False
        if continuous:
            pool.sort(key=lambda e: 0.35*e[3]+10*progress(e[0],goals),reverse=True)
        else:
            pool.sort(key=close,reverse=True)
        # Reserve some beam positions per result type. A rare path or integer
        # should still get a chance when many candidate lists look similar.
        counts=Counter();queue=[];rest=[]
        for entry in pool:
            tag=entry[0][0][0]
            if counts[tag]<width//len(TYPES):
                counts[tag]+=1;queue.append(entry)
            else:rest.append(entry)
        queue+=rest[:width-len(queue)]
        seen.update(v[0] for v in queue)
        layers.append([work,len(queue),len(fits)])
    return finish()

