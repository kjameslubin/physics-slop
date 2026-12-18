"""No Git, database or file-specific vocabulary is used here."""
from collections import Counter, defaultdict
from functools import lru_cache
from itertools import product
from time import perf_counter

def instructions(width):
    return (['drop_input','dedup','ascending','frequent','rare'] +
            [f'first {k}' for k in (1,3,5,10)] +
            [f'follow {a} {b}' for a in range(width) for b in range(width) if a!=b])

def transform(op,x,q):
    if op=='drop_input':return tuple(v for v in x if v!=q)
    if op=='dedup':return tuple(dict.fromkeys(x))
    if op=='ascending':return tuple(sorted(x))
    if op in ('frequent','rare'):
        n=Counter(x)
        d=-1 if op=='frequent' else 1
        return tuple(sorted(n,key=lambda v:(d*n[v],v)))
    if op.startswith('first '):return x[:int(op.split()[1])]
    raise ValueError(op)

def follow(rows,a,b,x,cache=None):
    # Each distinct key is visited once, in first occurrence order.
    keys=dict.fromkeys(x)
    if cache is None:
        found=defaultdict(list)
        for r in rows:
            if r[a] in keys:found[r[a]].append(r[b])
    else:found=cache
    return tuple(v for k in keys for v in found.get(k,()))

def pair(op):
    _,a,b=op.split()
    return int(a),int(b)

class Executable:
    def __init__(self,rows,program,materialize=()):
        self.rows=rows;self.program=program
        self.maps={op:defaultdict(list) for op in materialize}
        for op,target in self.maps.items():
            a,b=pair(op)
            for row in rows:target[row[a]].append(row[b])
    def run(self,q,trace=None):
        x=(q,)
        for op in self.program:
            if op.startswith('follow '):
                x=follow(self.rows,*pair(op),x,self.maps.get(op))
            else:x=transform(op,x,q)
            if trace is not None:
                trace.append(dict(op=op,length=len(x),head=x[:12]))
        return x

def synthesize(rows,pool,ask,limit=500000):
    # Each pass finds the shortest match on the examples. Distinct programs
    # reaching identical states are equivalent *on these examples*. Reopen
    # them after every counterexample, where that equivalence can break.
    ops=instructions(len(rows[0]))
    examples=[];rounds=[]
    @lru_cache(maxsize=None)
    def answer(q):return ask(q)
    def attempt(queries):
        target=tuple(answer(q) for q in queries)
        @lru_cache(maxsize=4000)
        def link(op,keys):
            return follow(rows,*pair(op),keys)
        def step(op,x,q):
            if op.startswith('follow '):
                return link(op,tuple(dict.fromkeys(x)))
            return transform(op,x,q)
        init=tuple((q,) for q in queries)
        if init==target:return (),1
        frontier=[(init,())]
        visited={init}
        proposals=0
        for state,prog in frontier:
            if len(prog)==7:break
            for op in ops:
                proposals+=1
                if proposals>limit:raise RuntimeError('search budget exceeded')
                state2=tuple(step(op,v,q) for v,q in zip(state,queries))
                if state2==target:return prog+(op,),proposals
                if state2 not in visited:
                    visited.add(state2)
                    frontier.append((state2,prog+(op,)))
        raise RuntimeError('no solution in grammar')
    examples.append(pool[0])
    for _ in range(len(pool)):
        prog,n=attempt(examples)
        candidate=Executable(rows,prog)
        record=dict(examples=list(examples),program=prog,proposals=n)
        rounds.append(record)
        for q in pool:
            predicted=candidate.run(q)
            if predicted!=answer(q):
                record['failure']=dict(q=q,got=predicted[:10],length=len(predicted),expected=answer(q))
                examples.append(q)
                break
        else:
            return prog,dict(rounds=rounds,proposals=sum(r['proposals'] for r in rounds),
                             instructions=len(ops),verifier_queries=answer.cache_info().misses)
    raise RuntimeError('counterexample loop failed')

def tune(rows,program,queries):
    # Search every storage choice on the tuning table. Score build + batch time.
    from statistics import median
    ops=list(dict.fromkeys(op for op in program if op.startswith('follow ')))
    options=[tuple(op for op,yes in zip(ops,mask) if yes) for mask in product([False,True], repeat=len(ops))]
    reference=None
    trials=[]
    for cache in options:
        times=[]
        for _ in range(3):
            t=perf_counter()
            f=Executable(rows,program,cache)
            results=[f.run(q) for q in queries]
            times.append((perf_counter()-t)*1000)
            if reference is None:reference=results
            assert results==reference
        trials.append(dict(cache=cache,ms=median(times)))
    return min(trials,key=lambda r:r['ms'])['cache'],trials
