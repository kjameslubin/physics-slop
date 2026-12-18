"""Enumerate pure set expressions and test for agreement on all demonstrations."""
from collections import Counter, defaultdict
from functools import lru_cache
from pathlib import Path
import json,time
ROOT=Path(__file__).resolve().parent

def render(e):
    if isinstance(e,str):return e
    if e[0]=='repeat':return 'repeat('+render(e[1])+', '+render(e[2])+')'
    if e[0] in ('out','in'):return e[0]+'('+render(e[1])+')'
    return '('+render(e[1])+' '+e[0]+' '+render(e[2])+')'

def mirror(e):
    if isinstance(e,str):return e
    return ({'out':'in','in':'out'}.get(e[0],e[0]),)+tuple(mirror(x) for x in e[1:])

def cost(e):
    return 1 if isinstance(e,str) else 1+sum(cost(t) for t in e[1:])

def bodies(max_nodes=4):
    # Generate all small single-argument expressions, only skipping commutative duplicates.
    bysize={1:['s']}
    for k in range(2,max_nodes+1):
        layer=[(o,x) for o in ('out','in') for x in bysize[k-1]]
        for i in range(1,k-1):
            j=k-i-1
            for a in bysize[i]:
                for b in bysize[j]:
                    for op in ('|','&','-'):
                        if op=='-' or (i,render(a))<=(j,render(b)):layer.append((op,a,b))
        bysize[k]=layer
    return tuple(t for seq in bysize.values() for t in seq)
BODIES=bodies()

def binary(op,a,b):
    if op=='|':return a|b
    if op=='&':return a&b
    assert op=='-'
    return a&~b

class World:
    # Bit i of block j records membership of vertex i in example j. Examples never mix.
    def __init__(self,graph,rows):
        self.n=n=graph['n']
        self.k=len(rows)
        self.mask=(1<<n)-1
        self.x,self.y,self.goal=[sum(1<<(i+n*j) for j,r in enumerate(rows) for i in r[k])
                                 for k in ('x','y','out')]
        adj={'out':[0]*n,'in':[0]*n}
        for a,b in graph['edges']:
            adj['out'][a]|=1<<b
            adj['in'][b]|=1<<a
        self.work=Counter()
        @lru_cache(maxsize=150000)
        def one(op,x):
            vec=adj[op]
            y=0
            while x:
                bit=x&-x
                y|=vec[bit.bit_length()-1]
                x-=bit
            return y
        @lru_cache(maxsize=60000)
        def step(op,x):
            y=0
            self.work['steps']+=1
            j=0
            while x:
                y|=one(op,x & self.mask)<<j
                x>>=n;j+=n
            return y
        self.step=step

    def apply(self,e,s):
        if e=='s':return s
        op=e[0]
        a=self.apply(e[1],s)
        if op in ('out','in'):return self.step(op,a)
        return binary(op,a,self.apply(e[2],s))

    def repeat(self,body,x):
        seen=set()
        for _ in range(self.n+1):
            y=self.apply(body,x)
            if y==x:return x
            if y in seen:return None
            seen.add(x);x=y
        return None

    def eval(self,e):
        if e=='X':return self.x
        if e=='Y':return self.y
        op=e[0]
        if op=='repeat':
            x=self.eval(e[2])
            return None if x is None else self.repeat(e[1],x)
        a=self.eval(e[1])
        if a is None:return None
        if op in ('out','in'):return self.step(op,a)
        b=self.eval(e[2])
        if b is None:return None
        return binary(op,a,b)

def search(graph,rows,short=(),limit=250000,maxcost=15):
    # Fixed grammar and operator order. Only code length of named bodies changes.
    start=time.perf_counter()
    w=World(graph,rows)
    rates={b:1 if b in short else 1+cost(b) for b in BODIES}
    seen=set()
    levels=defaultdict(list)
    calls=0
    def propose(k):
        if k==1:
            yield w.x,'X'
            yield w.y,'Y'
            return
        for op in ('out','in'):
            for x,e in levels[k-1]:yield w.step(op,x),(op,e)
        for body,price in rates.items():
            if k>price:
                for x,e in levels[k-price]:yield w.repeat(body,x),('repeat',body,e)
        for i in range(1,(k-1)//2+1):
            j=k-1-i
            for m,(x,a) in enumerate(levels[i]):
                for l,(y,b) in enumerate(levels[j]):
                    if i==j and m>l:continue
                    yield x|y,('|',a,b)
                    yield x&y,('&',a,b)
                    yield x&~y,('-',a,b)
                    if x!=y:yield y&~x,('-',b,a)
    def done(e,k):
        return dict(program=e,text=render(e) if e else None,price=k,attempts=calls,distinct=len(seen),
                    steps=w.work['steps'],ms=(time.perf_counter()-start)*1000)
    for k in range(1,maxcost+1):
        for x,e in propose(k):
            calls+=1
            if x==w.goal:return done(e,k)
            if calls>=limit:return done(None,None)
            if x is None or x in seen:continue
            seen.add(x)
            levels[k].append((x,e))
    return done(None,None)

def mine(runs):
    counts=Counter()
    def visit(e):
        if isinstance(e,str):return
        if e[0]=='repeat':
            counts[e[1]]+=1
            visit(e[2])
        else:
            for a in e[1:]:visit(a)
    for r in runs.values():
        if r['program']:visit(r['program'])
    # Charge the body plus repeat and one name for its definition.
    return [a for a,n in counts.items() if n*cost(a)>cost(a)+2]

def source(fs):
    runs={k:search(fs,rows) for k,rows in fs['tasks'].items()}
    return runs,mine(runs)

def accuracy(graph,program):
    rows=graph['tests']
    w=World(graph,rows)
    x=w.eval(program)
    if x is None:return 0
    return sum(((x^w.goal)>>(i*w.n))&w.mask==0 for i in range(w.k))

def variants(lib):
    return {'plain':(), 'learned':tuple(lib), 'learned_reverse':tuple(lib)+tuple(map(mirror,lib)),
             'all_loops':BODIES}
if __name__=='__main__':
    data=json.loads((ROOT/'observations.json').read_text())
    runs,lib=source(data['find'])
    for name,run in runs.items():print(name,run,flush=True)
    print('saved',list(map(render,lib)),len(BODIES),flush=True)
    for label,short in variants(lib).items():
        r=search(data['build'],data['build']['demos'][0],short)
        print(label,r,flush=True)
