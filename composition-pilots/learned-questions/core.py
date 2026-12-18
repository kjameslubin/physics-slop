"""The learner sees six examples, a first fit and its own candidate programs."""
from pathlib import Path
from itertools import chain
from collections import Counter
import json, sys, random, hashlib
from time import perf_counter

HERE=Path(__file__).resolve().parent
PRIOR=HERE.parent/'future-search'
REVIEW=HERE.parent/'future-search-review'
sys.path.insert(0,str(PRIOR))
import solve as engine
from screen import policy
from suites import suite, input_record
from lock import check as previous_lock

def time_ms():return 1000*perf_counter()
def read(name):return json.loads((HERE/name).read_text())
def write(name,obj):
    (HERE/name).write_text(json.dumps(obj,sort_keys=True,indent=2)+'\n')
def hashed(x):return hashlib.sha256(repr(x).encode()).hexdigest()
def record(x):
    rows,args=x
    return [[v[:-1].decode('ascii') for v in rows],[v.decode('ascii') for v in args]]
def decode(x):
    return (tuple((r+'\n').encode() for r in x[0]),tuple(s.encode() for s in x[1]))

def vocabularies():
    return dict(screened=engine.load('selection.json')['selected'],
        unscreened=[r['body'] for r in engine.load('candidates.json')['eligible']
                    if tuple(r['body']) not in engine.ROW][:3],primitive=[])

def fit(demos,goals,options,weights):
    start=time_ms()
    res=engine.search(engine.initial(demos),engine.bindings(demos),goals,options,
                      'blend',weights,budget=1600,width=8,depth=8)
    res['ms']=time_ms()-start
    return res

def predict(case,path):
    return engine.freeze(engine.atom(case[0],case[1],path))

def edits(trace,rng):
    """Single edits at expression boundaries. Use the original grammar's types."""
    body=[tuple(group) for group,_ in trace]
    flat=tuple(chain.from_iterable(body))
    assert not any(part[0] in ('decimal','negate','succ','double','pred') and len(part)>1 for part in body)
    # Expand user calls into legal expressions, treating an argument chain as one.
    groups=[]
    for op in flat:
        if op in ('has','prefix','suffix','equal','keep','reject'):
            groups[-1]+=(op,)
        else:groups.append((op,))
    assert all(s in engine.ROW or s in engine.INT for s in groups)
    seen={flat}
    alternatives=[[],[],[]]
    def offer(priority,seq):
        integer=False
        for expr in seq:
            if integer:
                if expr not in engine.INT:return
                integer=expr!=('decimal',)
            else:
                if expr not in engine.ROW:return
                integer=expr[0] in ('length','size','countLF','widest','shortest')
        path=tuple(chain.from_iterable(seq))
        if path and path not in seen:
            seen.add(path)
            alternatives[priority].append(path)
    for i in range(len(groups)+1):
        left,right=groups[:i],groups[i:]
        if right:
            offer(0,left+right[1:])
            if len(right)>1:offer(0,left+[right[1],right[0]]+right[2:])
            for op in engine.ROW+engine.INT:
                offer(0 if len(op)==len(right[0]) else 1,left+[op]+right[1:])
        for op in engine.ROW+engine.INT:
            offer(1 if len(op)==1 else 2,left+[op]+right)
    for layer in alternatives:
        rng.shuffle(layer)
        yield from layer

def rivals(demos,goals,result,seed):
    start=time_ms()
    paths=[]; efforts=steps=examples=0
    if result['program']:
        paths=[tuple(result['program'])]
        for p in edits(result['trace'],random.Random(seed)):
            if efforts>=256 or len(paths)>=12:break
            efforts+=1
            for demo,target in zip(demos,goals,strict=True):
                steps+=len(p); examples+=1
                if predict(demo,p)!=target:break
            else:paths.append(p)
    return paths,dict(edits=efforts,primitive_steps=steps,examples=examples,ms=time_ms()-start)

def disagreement(outputs):
    # Probability that two distinct, uniformly drawn programs disagree.
    n=len(outputs)
    if n<2:return 0.
    return (n*n-sum(m*m for m in Counter(outputs).values()))/(n*(n-1))

def choose(paths,queries,order):
    start=time_ms()
    scores=[disagreement([predict(q,p) for p in paths]) for q in queries] if len(paths)>1 else [0.]*len(queries)
    winner=max(order,key=scores.__getitem__)
    return winner,dict(ms=time_ms()-start,spread=scores,choice=winner,
                       primitive_steps=len(queries)*sum(map(len,paths)) if len(paths)>1 else 0)
