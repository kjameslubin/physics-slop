"""The search engine sees input records, operand slots and goals only."""
from pathlib import Path
import sys,json,hashlib,random
import numpy as np
from collections import Counter
from time import perf_counter
ROOT=Path(__file__).resolve().parent
PREV=ROOT.parent/'stream-transfer'
sys.path.insert(0,str(PREV))
import world
from world import apply,freeze,BASE
from guide import prepare

def save(name,v):
    (ROOT/name).write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
def load(name):return json.loads((ROOT/name).read_text())
def digest(name):return hashlib.sha256(Path(name).read_bytes()).hexdigest()
def ms():return perf_counter()*1000

# Complete all and only the grammar's unfinished argument and mask chains
# before ranking, retaining every valid choice.
ROW=[(op,) for op in BASE if op in 'sort unique reverse first last dropfirst droplast lower upper trim words left right length size countLF widest shortest newline'.split()]
ROW += [(a,b,c) for a in BASE if a.startswith('arg') for b in ('has','prefix','suffix','equal') for c in ('keep','reject')]
ROW += [(a,b) for a in ('blank','terminated') for b in ('keep','reject')]
INT=[(op,) for op in ('double','succ','pred','negate','decimal')]
assert {a for r in ROW+INT for a in r}==set(BASE)

def atom(v,args,code):
    for op in code:v=apply(op,v,args,None)
    return v

def compile_call(code):
    # A frozen composition of the same primitive functions.
    def call(v,args):
        for op in code:v=apply(op,v,args,None)
        return v
    return call

def table_call(code):
    # Execute the identical callable body using a PC -> (action, next PC) table.
    table={i:(op,i+1) for i,op in enumerate(code)}
    def call(v,args):
        pc=0
        while pc<len(table):
            op,pc=table[pc]
            v=apply(op,v,args,None)
        return v
    return call

def pack(calls=(),seed=12,backend='macro'):
    rng=random.Random(seed)
    base=ROW.copy()
    ints=INT.copy()
    rng.shuffle(base);rng.shuffle(ints)
    factory=table_call if backend=='table' else compile_call
    extras=[(tuple(v),factory(tuple(v)),True) for v in calls]
    # Same ordering across backends. The new vocabulary is available first.
    return {False:extras+[(p,compile_call(p),False) for p in base],
            True:[(p,compile_call(p),False) for p in ints]}

def output(state):return tuple(map(freeze,state))
def initial(cases):return tuple(row for row,_ in cases)
def bindings(cases):return tuple(args for _,args in cases)
def run(cases,code):
    return tuple(freeze(atom(v,args,code)) for v,args in cases)
def trusted(task,path):
    return bool(path) and run(task.guards,path)==task.truth

def measure(xs,goals):
    # No action, program text, family, remaining trace length or hidden result.
    # Present equality is a feature. Complete fits are never sent to training.
    sums=[0.]*18
    numeric=goals[0][3]
    scalar=isinstance(xs[0],int)
    for x,(target,n,bag,_) in zip(xs,goals):
        seq=(str(x).encode()+b'\n',) if scalar else x
        count=x if scalar else len(seq)
        scale=max(1,abs(count),abs(n))
        distinct=set(seq)
        overlap=len(distinct&bag)
        a=max(1,len(seq))
        sums[0]+=count==n
        sums[1]+=count<n
        sums[2]+=abs(count-n)/scale
        sums[3]+=overlap/max(1,len(bag))
        sums[4]+=overlap/a
        sums[5]+=seq==target
        sums[6]+=bag.issubset(distinct)
        sums[7]+=bool(seq)
        sums[8]+=len(distinct)/a
        sums[9]+=len(distinct)==n
        sums[10]+=len(distinct)<n
        sums[11]+=bool(target and seq and target[0]==seq[0])
        sums[12]+=bool(target and seq and target[-1]==seq[-1])
        sums[13]+=min(2,a/16)
        sums[14]+=min(2,n/16)
        sums[15]+=bool(target and target[0] in distinct)
        sums[16]+=bool(target and target[-1] in distinct)
        sums[17]+=n==0
    return [float(numeric),float(scalar)]+[t/len(xs) for t in sums]+[float(sums[1]>0)]
def review(v):
    if v[0]:return v[2]-.8*v[3]-v[4]-4*v[-1]
    return v[5]+.5*v[6]+v[7]-.2*v[4]

def neural(x,p):
    m,scale,a,b,w,c=p
    h=np.tanh(((x-m)/scale)@a+b)
    return 1/(1+np.exp(-np.clip(h@w+c,-30,30)))
def score(vs,kind,p):
    if kind=='review':return [review(v) for v in vs]
    val=neural(np.asarray(vs,dtype='f'),p)
    if kind=='future':return val[:,1].tolist()
    if kind=='blend':return [review(v)+2*q for v,q in zip(vs,val[:,1].tolist())]
    raise ValueError(kind)

def search(start,args,goals,choices,kind='review',p=None,budget=1600,width=8,depth=8,profile=True):
    wanted=prepare(goals)
    seen={start}
    queue=[(start,(),())]
    attempts=raw=macros=scored=expanded=0
    execution=scoring=0.
    answer=trace=None
    for _ in range(depth):
        pool=[]; vs=[]
        for xs,path,history in queue:
            expanded+=1
            for body,fn,macro in choices[isinstance(xs[0],int)]:
                if attempts>=budget:break
                tick=ms() if profile else 0
                state=tuple(fn(v,a) for v,a in zip(xs,args))
                if profile:execution+=ms()-tick
                attempts+=1
                raw+=len(body)
                macros+=int(macro)
                if state in seen:continue
                seen.add(state)
                if freeze(state[0])==goals[0] and output(state)==goals:
                    answer=path+body
                    trace=history+((body,macro),)
                    break
                if profile:tick=ms()
                vs.append(measure(state,wanted))
                if profile:scoring+=ms()-tick
                pool.append((state,path+body,history+((body,macro),)))
            if answer or attempts>=budget:break
        if answer or attempts>=budget or not pool:break
        if profile:tick=ms()
        val=score(vs,kind,p)
        scored+=len(val)
        idx=sorted(range(len(pool)),key=val.__getitem__,reverse=True)[:width]
        queue=[pool[j] for j in idx]
        if profile:scoring+=ms()-tick
    return dict(program=answer,trace=trace,proposals=attempts,raw_steps=raw*len(args),macro_attempts=macros,
                expanded=expanded,scored=scored,execution_ms=execution,scoring_ms=scoring)

def fit_task(t,lib,kind='review',p=None,budget=1600):
    start=ms()
    r=search(initial(t.demos),bindings(t.demos),t.goals,lib,kind,p,budget)
    r['elapsed']=ms()-start
    tick=ms()
    r['valid']=trusted(t,r['program'])
    r['check_ms']=ms()-tick
    return r
