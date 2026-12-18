"""One input, three arguments. A value is records, a scalar, a bound argument or a masked sequence."""
import io
import sys
import json
from pathlib import Path
from dataclasses import dataclass
from collections import Counter
import numpy as np
ROOT=Path(__file__).resolve().parent
OLD=ROOT.parent/'observed-ops'
sys.path.insert(0,str(OLD))
from machine import VM,Shell
from vocabulary import invoke
from episodes import Query

old=json.loads((OLD/'results'/'library.json').read_text())
loops={t['goal']:t for t in old['tokens']}
tables={}
for g,e,a in old['table']:tables.setdefault(g,{})[e]=a

BASE='arg0 arg1 arg2 has prefix suffix equal keep reject sort unique reverse first last dropfirst droplast lower upper trim words left right length size countLF widest shortest double succ pred negate decimal newline blank terminated'.split()
LEARNED=['grep0','grep1','grep2','first0','first1','first2','wc','cat']
FUSED=['where'+str(i) for i in range(3)]
assert len(BASE)==35
@dataclass(frozen=True,slots=True)
class Bound:
    seq:tuple
    arg:bytes
@dataclass(frozen=True,slots=True)
class Mask:
    seq:tuple
    mask:tuple

def raw_lines(data):
    return tuple(io.BytesIO(data))
def freeze(v):
    # Compare final stdout. Preserve record boundaries in intermediate values.
    if isinstance(v,tuple):return b''.join(v)
    if isinstance(v,int):return str(v).encode()+b'\n'
    return None

def original(op,seq,arg,stats):
    # Adapt an already-open byte stream. The old policy handles the edges
    # outside its mined loop. No new trace for these tasks is supplied.
    token=loops[op]
    policy=tables[op]
    m=VM(Shell(None,None,None),Query(op,'',arg.decode()))
    m.stack.append((io.BytesIO(b''.join(seq)),None))
    m.event='ready'
    stats['tool_calls']+=1
    while m.code is None:
        if m.event==token['trigger']:
            t=m.ticks
            invoke(m,token,False)
            stats['loop_calls']+=1
            stats['loop_steps']+=m.ticks-t
            assert m.ticks>t
        else:m.step(policy[m.event])
    assert not m.stack
    stats['old_steps']+=m.ticks
    stats['old_reads']+=m.reads
    if op=='wc':return int(b''.join(m.output))
    return tuple(m.output)

def apply(op,x,args,stats):
    if isinstance(x,Bound):
        if op not in ('has','prefix','suffix','equal'):return None
        q=x.arg
        if op=='has':mask=tuple(q in b for b in x.seq)
        elif op=='prefix':mask=tuple(b.startswith(q) for b in x.seq)
        elif op=='suffix':mask=tuple(b.removesuffix(b'\n').endswith(q) for b in x.seq)
        else:mask=tuple(b.removesuffix(b'\n')==q for b in x.seq)
        return Mask(x.seq,mask)
    if isinstance(x,Mask):
        if op in ('keep','reject'):return tuple(b for b,hit in zip(x.seq,x.mask) if hit==(op=='keep'))
        return None
    if isinstance(x,int):
        if op=='double':return x*2
        if op=='succ':return x+1
        if op=='pred':return x-1
        if op=='negate':return -x
        if op=='decimal':return (str(x).encode(),)
        return None
    if op.startswith('arg'):return Bound(x,args[int(op[-1])])
    if op=='sort':return tuple(sorted(x))
    if op=='unique':return tuple(dict.fromkeys(x))
    if op=='reverse':return x[::-1]
    if op=='first':return x[:1]
    if op=='last':return x[-1:]
    if op=='dropfirst':return x[1:]
    if op=='droplast':return x[:-1]
    if op=='lower':return tuple(b.lower() for b in x)
    if op=='upper':return tuple(b.upper() for b in x)
    if op=='trim':return tuple(b.strip()+b'\n' for b in x)
    if op=='words':return tuple(k+b'\n' for b in x for k in b.split())
    if op=='left':return tuple((b.split() or [b''])[0]+b'\n' for b in x)
    if op=='right':return tuple((b.split() or [b''])[-1]+b'\n' for b in x)
    if op=='length':return len(x)
    if op=='size':return sum(map(len,x))
    if op=='countLF':return sum(b.count(b'\n') for b in x)
    if op=='widest':return max(map(len,x),default=0)
    if op=='shortest':return min(map(len,x),default=0)
    if op=='newline':return tuple(s+b'\n' for s in x)
    if op=='blank':return Mask(x,tuple(not s.strip() for s in x))
    if op=='terminated':return Mask(x,tuple(s.endswith(b'\n') for s in x))
    if op in FUSED:
        arg=args[int(op[-1])]
        return tuple(b for b in x if arg in b)
    if op in LEARNED:
        if op[-1].isdigit():return original(op[:-1],x,args[int(op[-1])],stats)
        return original(op,x,b'',stats)
    return None

def run(program,case):
    seq,args=case
    cost=Counter()
    for op in program:
        cost['ops']+=1
        seq=apply(op,seq,args,cost)
        assert seq is not None
    return freeze(seq),cost
