"""Mine observable cycles, with no file, goal or event names baked into the search."""
from collections import defaultdict,Counter
import numpy as np
from machine import EVENTS, OPS
from episodes import GOALS

SEEDS=(14,52,90)
H=48
SLOTS=8
WIDTH=len(OPS)+SLOTS

def learn_table(traces):
    table={}
    for goal,trace in traces:
        for event,action in trace:
            assert table.setdefault((goal,event),action)==action
    return table

def mine(traces):
    # Between two successive visits to an observable state, collect the paths
    # actually taken. Merge their local transitions only when unambiguous.
    paths=defaultdict(Counter)
    for goal,trace in traces:
        pos={}
        for j,(ev,op) in enumerate(trace):
            if ev in pos:
                paths[goal,ev][tuple(trace[pos[ev]:j])]+=1
            pos[ev]=j
    candidates=defaultdict(list)
    for (g,ev),cnt in paths.items():
        body={}
        for path in cnt:
            for s,a in path:
                assert body.setdefault(s,a)==a
        savings=sum((len(path)-1)*n for path,n in cnt.items())-2*len(body)
        if savings>0:
            most=max(cnt,key=lambda p:(cnt[p]*(len(p)-1),p))
            candidates[g].append((savings,ev,body,most,sum(cnt.values())))
    # One candidate per training goal at most. Slots are a resource limit.
    tokens=[]
    for g,opts in candidates.items():
        val,ev,body,most,n=max(opts,key=lambda o:(o[0],o[1]))
        tokens.append(dict(goal=g,trigger=ev,body=body,linear=most,occurrences=n,saving=val))
    return sorted(tokens,key=lambda tok:-tok['saving'])[:SLOTS]

def invoke(m,token,linear):
    # Runtime gets only the live event, an interpreter, and the selected
    # token's definition. No access to future rows or the command oracle.
    if token['trigger']!=m.event:raise RuntimeError('invalid token entry')
    if linear:
        for event,op in token['linear']:
            if m.code is not None or m.event!=event:break
            m.step(op)
    else:
        while m.code is None and m.event in token['body']:
            m.step(token['body'][m.event])

def features():
    # Abstractions are goal ID and observation type only. No result, path,
    # position, length, hidden fixture ID or table lookup in neural inputs.
    ids=np.eye(len(GOALS)+len(EVENTS),dtype=np.float32)
    return {(g,e):ids[i]+ids[len(GOALS)+j] for i,g in enumerate(GOALS) for j,e in enumerate(EVENTS)}

X=features()

def init(seed):
    rng=np.random.default_rng(seed)
    w=lambda i,j:(rng.normal(size=(i,j))*np.sqrt(2/i)).astype('f')
    return [w(len(GOALS)+len(EVENTS),H),np.zeros(H,'f'),w(H,WIDTH),np.zeros(WIDTH,'f')]

def forward(x,p,count):
    a,b,w,c=p
    h=np.maximum(x@a+b,0)
    logits=h@w+c
    logits[:,count:]=-np.inf
    prob=np.exp(logits-logits.max(axis=1,keepdims=True))
    return h,prob/prob.sum(axis=1,keepdims=True)

def train(p,table,tokens,steps):
    # Uniform over distinct labeled states. Revisits are deliberately deduplicated.
    aliases={(t['goal'],t['trigger']):len(OPS)+i for i,t in enumerate(tokens)}
    x=np.stack([X[k] for k in table])
    y=np.array([aliases.get(k,OPS.index(action)) for k,action in table.items()])
    moments=[np.zeros_like(t) for t in p]
    variance=[np.zeros_like(t) for t in p]
    for i in range(1,steps+1):
        h,d=forward(x,p,len(OPS)+len(tokens))
        d[np.arange(len(y)),y]-=1
        d/=len(y)
        dh=(d@p[2].T)*(h>0)
        grads=[x.T@dh,dh.sum(0),h.T@d,d.sum(0)]
        for param,grad,mm,vv in zip(p,grads,moments,variance):
            mm*=.9
            mm+=.1*grad
            vv*=.999
            vv+=.001*grad**2
            param-=.018*np.sqrt(1-.999**i)/(1-.9**i)*mm/(np.sqrt(vv)+1e-8)
    _,pred=forward(x,p,len(OPS)+len(tokens))
    return dict(samples=len(y),steps=steps,hits=int((pred.argmax(1)==y).sum()),training_macs=steps*len(y)*H*(2*x.shape[1]+3*WIDTH))

def branch(p,tokens):
    t=[w.copy() for w in p]
    aliases=list(range(len(OPS)))+[OPS.index(token['body'][token['trigger']]) for token in tokens]
    k=len(aliases)
    t[2][:,:k]=p[2][:,aliases]
    t[3][:k]=p[3][aliases]-np.log(np.bincount(aliases)[aliases])
    x=np.stack(list(X.values()))
    _,old=forward(x,p,len(OPS))
    _,new=forward(x,t,k)
    merged=np.zeros_like(old)
    for j,i in enumerate(aliases):merged[:,i]+=new[:,j]
    err=float(np.max(np.abs(merged-old)))
    assert err<1e-5
    return t,err

def choose(model,goal,event,count):
    a,b,w,c=model
    return int(np.argmax((np.maximum(X[goal,event]@a+b,0)@w+c)[:count]))
