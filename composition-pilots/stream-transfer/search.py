"""Uniform enumeration with observational pruning. Inputs are demonstrations and target bytes."""
import time
from collections import deque,Counter
from world import apply,freeze

def search(cases,targets,ops,cap,limit=12,unique=70000):
    clock=time.perf_counter()
    args=tuple(a for _,a in cases)
    initial=tuple(rows for rows,_ in cases)
    todo=deque([(initial,())])
    seen={initial}
    cost=Counter()
    matched={}
    while todo and cost['attempts']<cap and len(seen)<unique:
        xs,program=todo.popleft()
        if len(program)>=limit:continue
        for op in ops:
            if cost['attempts']>=cap or len(seen)>=unique:break
            cost['attempts']+=1
            y=apply(op,xs[0],args[0],cost)
            if y is None:continue
            cost['valid']+=1
            vals=(y,)+tuple(apply(op,x,a,cost) for x,a in zip(xs[1:],args[1:]))
            if vals in seen:continue
            seen.add(vals)
            code=program+(op,)
            if freeze(y) is not None:
                key=tuple(map(freeze,vals))
                if key in targets and targets[key] not in matched:
                    matched[targets[key]]=dict(program=code,work=dict(cost),seconds=time.perf_counter()-clock)
            todo.append((vals,code))
    return dict(work=dict(cost),depth=len(program)+1,unique=len(seen),seconds=time.perf_counter()-clock,matched=matched)
