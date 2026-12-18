"""A typed composition language. Each expression transforms (value, working directory)."""
from pathlib import Path
import os, json, random, hashlib
from collections import Counter,defaultdict
from time import perf_counter
import numpy as np

OUT=Path(__file__).resolve().parent
def ms():return perf_counter()*1000
def write(k,v):(OUT/k).write_text(json.dumps(v,indent=1,sort_keys=True)+'\n')
def read(k):return json.loads((OUT/k).read_text())
def sha(k):return hashlib.sha256((OUT/k).read_bytes()).hexdigest()

# A path is a tuple of components rooted in the current disposable fixture.
# The interpreter cannot access the parent of the root. There are no symlinks.
class Disk:
    def __init__(self,root,args,start):
        self.root=root;self.args=args;self.start=start
        self.cache={};self.cost=Counter()
    def observe(self,op,key):
        self.cost['requests']+=1
        tag=(op,key)
        if tag in self.cache:return self.cache[tag]
        self.cost['uncached']+=1
        assert all(v not in ('.','..','') and '/' not in v for v in key)
        p=self.root.joinpath(*key)
        try:
            if op=='kind':out='d' if p.is_dir() else 'f' if p.is_file() else 'missing'
            elif op=='ls':out=tuple(key+(s,) for s in sorted(os.listdir(p)))
            elif op=='read':out=p.read_text()
            else:raise ValueError(op)
        except (OSError,ValueError):out=None
        self.cache[tag]=out
        return out

def join(key,name):
    if not name or name.startswith('/') or '\0' in name:return None
    for v in name.split('/'):
        if v in ('.',''):continue
        if v=='..':
            if not key:return None
            key=key[:-1]
        elif len(v)>90 or '\n' in v:return None
        else:key=key+(v,)
    return key

def unary(op,x,disk,wd):
    disk.cost['inner']+=1
    if op=='up':return x[:-1]
    if op=='entries':return disk.observe('ls',x)
    if op=='file':return disk.observe('kind',x)=='f'
    if op=='dir':return disk.observe('kind',x)=='d'
    if op=='read':return disk.observe('read',x)
    if op=='base':return x[-1] if x else '.'
    if op=='trim':return x.strip()
    if op=='lower':return x.lower()
    if op=='upper':return x.upper()
    if op=='lines':return tuple(x.splitlines())
    if op=='words':return tuple(x.split())
    if op=='resolve':return join(wd,x)
    if op=='first':return x[0] if x else None
    if op=='last':return x[-1] if x else None
    if op=='count':return len(x)
    if op=='sort':return tuple(sorted(x))
    if op=='reverse':return x[::-1]
    if op=='unique':return tuple(dict.fromkeys(x))
    if op=='not':return not x
    if op=='plus1':return x+1
    if op=='minus1':return x-1
    if op=='zero':return x==0
    if op.startswith('join'):return join(x,disk.args[int(op[-1])])
    if op.startswith('contains'):return disk.args[int(op[-1])] in x
    if op.startswith('ends'):return x.endswith(disk.args[int(op[-1])])
    if op.startswith('prefix'):return x.startswith(disk.args[int(op[-1])])
    raise ValueError(op)

TYPES=('P','S','PP','SS','I','B')
SIGN={k:[] for k in TYPES}
def add(src,dst,name,form='one',body=()):
    SIGN[src].append((src,dst,name,form,body))
for src,items in {
    'P':'up:P entries:PP file:B dir:B read:S base:S',
    'S':'trim:S lower:S upper:S resolve:P lines:SS words:SS',
    'B':'not:B','I':'plus1:I minus1:I zero:B'
}.items():
    for item in items.split():
        op,dst=item.split(':');add(src,dst,op)
for i in range(2):
    add('P','P','join'+str(i))
    for op in ['contains','ends','prefix']:add('S','B',op+str(i))
add('P','P','cd','cd')
for t in ('P','S'):
    for name in ('first','last'):add(t+t,t,name)
    for name in ('unique','reverse','sort'):add(t+t,t+t,name)
    add(t+t,'I','count')
    # Generic map and filter over compatible functions. Predicate bodies can
    # have one or two operations. No command-specific program templates.
    for _,dst,op,form,_ in SIGN[t]:
        if form!='one':continue
        if dst in ('P','S'):add(t+t,dst+dst,'map('+op+')','map',(op,))
        if dst=='B':add(t+t,t+t,'filter('+op+')','filter',(op,))
        for _,end,nxt,kind,_ in SIGN[dst]:
            if end=='B' and kind=='one':
                add(t+t,t+t,'filter('+op+' '+nxt+')','filter',(op,nxt))
    # Repeatedly apply a unary relation to every new value until stable.
    for _,dst,op,kind,_ in SIGN[t]:
        if dst in (t,t+t) and kind=='one':
            add(t,t+t,'closure('+op+')','closure',(op,dst))

def step(disk,state,action):
    if state is None:return None
    typ,x,wd=state
    src,dst,name,form,body=action
    assert typ==src
    disk.cost['steps']+=1
    if form=='call':
        for part in body:
            state=step(disk,state,part)
            if state is None:break
        return state
    if form=='cd':
        if disk.observe('kind',x)!='d':return None
        return dst,x,x
    if form=='one':y=unary(name,x,disk,wd)
    elif form in ('filter','map'):
        out=[]
        for v in x:
            b=v
            for op in body:
                b=unary(op,b,disk,wd)
                if b is None:return None
            if form=='map':out.append(b)
            elif b:out.append(v)
        y=tuple(out)
    elif form=='closure':
        op,kind=body
        # Breadth-first reflexive closure, finite by a visited set and fuel.
        seq=[x];seen={x}
        for v in seq:
            if len(seq)>256:return None
            z=unary(op,v,disk,wd)
            if z is None:continue
            for child in (z if kind==typ+typ else (z,)):
                if child in seen:continue
                if typ=='P' and disk.observe('kind',child)=='missing':continue
                seen.add(child);seq.append(child)
        y=tuple(seq)
    else:raise ValueError(form)
    return (dst,y,wd) if y is not None else None

def library(definitions=()):
    result={k:list(v) for k,v in SIGN.items()}
    for name,words in definitions:
        body=compile_words(result,words)
        addcall=('P',body[-1][1],name,'call',tuple(body))
        result['P'].append(addcall)
    return result
def compile_words(lib,words):
    t='P';body=[]
    for name in words:
        match=[x for x in lib[t] if x[2]==name]
        assert len(match)==1,(name,t)
        body.append(match[0]);t=match[0][1]
    return body
def execute(disk,program):
    s=('P',disk.start,disk.start)
    for op in program:
        s=step(disk,s,op)
        if s is None:break
    return s
def visible(s,cwd):
    if s is None:return None
    return s if cwd else s[:2]
def flattened(program):
    out=[]
    for op in program:
        if op[3]=='call':out+=flattened(op[4])
        else:out.append(op[2])
    return out
