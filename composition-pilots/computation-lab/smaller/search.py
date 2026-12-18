"""Search for a composition, keeping distinct machine states on the current examples."""
from basis import Machine,OPS
from time import perf_counter
from pathlib import Path
from functools import lru_cache
import json,sys
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT.parent))
from fit import batch
from reference import Teacher

def attempt(machine,examples,ops=OPS,depth=14,budget=500000):
    # Intern the maps for all examples as one exact state. The memo tables have
    # no access to the task and are cleared when a new counterexample is added.
    mem=[]; lookup={}
    def intern(group):
        key=tuple(tuple(sorted(m.items())) for m in group)
        if key not in lookup:
            lookup[key]=len(mem)
            mem.append(group)
        return lookup[key]
    initial=intern(tuple({x:1} for x,y in examples))
    empty=intern(tuple({} for _ in examples))
    targets=tuple(y for x,y in examples)
    ends=tuple(len(t) for t in targets)
    begin=(initial,empty,tuple(0 for _ in examples),0)
    @lru_cache(None)
    def advance(state,op):
        return intern(tuple(machine.step(a,int(op[-1])) for a in mem[state]))
    @lru_cache(None)
    def negate(state):
        return intern(tuple({k:-v for k,v in a.items()} for a in mem[state]))
    @lru_cache(None)
    def masked(state,reg):
        if reg==empty:return state
        return intern(tuple({k:v for k,v in a.items() if k not in r} for a,r in zip(mem[state],mem[reg])))
    @lru_cache(None)
    def minima(state):
        return tuple(min(a,key=lambda k:(a[k],k)) if a else None for a in mem[state])
    @lru_cache(None)
    def popped(state):
        return intern(tuple({k:v for k,v in a.items() if k!=pick} for a,pick in zip(mem[state],minima(state))))
    def act(op,a,b,c):
        if op.startswith('step'):return advance(a,op),b,c
        if op=='save':return a,a,c
        if op=='mask':return masked(a,b),b,c
        if op=='negate':return negate(a),b,c
        if op=='pop':
            cursor=list(c)
            for i,k in enumerate(minima(a)):
                if k is not None:
                    if c[i]>=ends[i] or k!=targets[i][c[i]]:return None
                    cursor[i]+=1
            return popped(a),b,tuple(cursor)
        raise ValueError(op)
    seen={begin}; queue=[(begin,())]
    proposals=0
    def finish(status,p):
        return dict(status=status,program=p,proposals=proposals,states=len(seen),map_groups=len(mem))
    if begin[2]==ends:return finish('match',())
    for (a,b,c,cursor),p in queue:
        if len(p)>=depth:break
        for op in ops:
            if proposals>=budget:return finish('budget',None)
            proposals+=1
            if op=='next':
                s=(a,b,c,(cursor+1)%machine.width)
            else:
                result=act('step'+str(cursor) if op=='step' else op,a,b,c)
                if result is None:continue
                s=result+(cursor,)
            if s in seen:continue
            if s[2]==ends:return finish('match',p+(op,))
            # Each pop writes at most one ID. No instruction can revive an
            # empty active map. Skip prefixes that cannot possibly finish.
            remain=depth-len(p)-1
            if any(end-j>remain or (end>j and not m) for end,j,m in zip(ends,s[2],mem[s[0]])):continue
            seen.add(s);queue.append((s,p+(op,)))
    return finish('depth exhausted',None)

def learn(rows,qs,teacher,presence=False,ops=OPS,depth=14,verbose=True):
    start=perf_counter()
    ask=lru_cache(None)(teacher.run)
    machine=Machine(rows,presence)
    examples=[(qs[0],ask(qs[0]))]
    rounds=[]
    while True:
        r=attempt(machine,examples,ops=ops,depth=depth)
        r['examples']=[x for x,y in examples]
        rounds.append(r);program=r['program']
        if verbose:print('presence' if presence else 'sum',r,flush=True)
        if program is None:break
        assert all(machine.run(program,x)==y for x,y in examples)
        for q in qs:
            predicted=machine.run(program,q)
            if predicted!=ask(q):
                r['failure']=dict(q=q,got=predicted,expected=ask(q))
                examples.append((q,ask(q)))
                break
        else:break
    return dict(presence=presence,depth=depth,ops=ops,program=program,rounds=rounds,
                proposals=sum(r['proposals'] for r in rounds),verifier_queries=ask.cache_info().misses,
                fit_ms=1000*(perf_counter()-start))
if __name__=='__main__':
    rows,qs=batch('fit',721)
    teacher=Teacher(rows)
    for label in ['sum','presence']:
        result=learn(rows,qs,teacher,label=='presence')
        print('total',label,result['proposals'],result['fit_ms'],flush=True)
        (ROOT/(label+'.json')).write_text(json.dumps(result,indent=2)+'\n')
