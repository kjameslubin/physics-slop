"""A small search language over the original one-line-at-a-time VM."""
from dataclasses import dataclass
import hashlib
import io
import json
from pathlib import Path
import random
import re
import sys

ROOT=Path(__file__).resolve().parent
PRIOR=ROOT.parent/'observed-ops'
sys.path.insert(0,str(PRIOR))
from machine import VM, Shell, OPS
from vocabulary import SEEDS, choose
from episodes import Query
import numpy as np

# The first three actions are the supplied skeleton for a file stream.
FIXED={'start':'file','ready':'read','eof':'close'}
EXITS=('ok','no','error')
REDUCE=('emit','skip','countLF','inc','bytes','occurrences','close')
TESTS=('hidden','match','regex','prefix','suffix','equals','blank','terminated')
TYPES={
    'line':REDUCE+TESTS,'yes':REDUCE,'no':REDUCE,'sent':('skip','close'),
    'empty':EXITS+('number',),'closed':EXITS+('number',),
    'done':EXITS+('testZero',),'zero':EXITS,'nonzero':EXITS,'err':EXITS,
}
SOURCES={'scratch':(), 'grep':('grep',),'wc':('wc',),'both':('grep','wc'),
         'cat':('cat',),'first':('first',),'all':('grep','wc','first','cat','ls','find','cd')}

def read_source():
    folder=PRIOR/'results'
    lib=json.loads((folder/'library.json').read_text())
    assert hashlib.sha256((folder/'weights.npz').read_bytes()).hexdigest()==lib['digest']
    observed={}
    with np.load(folder/'weights.npz',allow_pickle=False) as archive:
        for seed in SEEDS:
            model=[archive[f'{seed}_primitive_{i}'] for i in range(4)]
            for g,e,truth in lib['table']:
                action=OPS[choose(model,g,e,len(OPS))]
                assert action==truth
                assert observed.setdefault(g,{}).setdefault(e,action)==action
    for token in lib['tokens']:
        for e,a in token['body'].items():
            assert observed[token['goal']][e]==a
    return observed,lib['digest']

def ordering(seed,source,arm,structured=False):
    rng=random.Random(seed+51280)
    order={}
    for state,options in TYPES.items():
        arr=list(options)
        rng.shuffle(arr)
        if structured and state=='line':
            arr.sort(key=lambda op:op not in TESTS)
        # Equal treatment of both parents. Stable tie order from the scratch run.
        prior={source[g].get(state) for g in SOURCES[arm]}
        arr.sort(key=lambda op:op not in prior)
        order[state]=arr
    return order

@dataclass(frozen=True)
class Demo:
    data: bytes|None
    pattern: str
    answer: tuple

class Stream(VM):
    """Use a replay stream in search and the original file action in final tests."""
    def __init__(self,pattern,data=None,path=None):
        root=path.parent if path else None
        super().__init__(Shell(root,root,root),Query('unknown',path.name if path else 'input',pattern))
        self.replay=path is None
        self.data=data
        self.key=pattern.encode()

    def step(self,op):
        if op=='file' and self.replay:
            self.interact()
            if self.data is None:self.event='err'
            else:
                self.stack.append((io.BytesIO(self.data),None))
                self.event='ready'
        elif op in ('inc','bytes','occurrences'):
            if op=='inc': self.total+=1
            if op=='bytes': self.total+=len(self.buf)
            if op=='occurrences': self.total+=self.buf.removesuffix(b'\n').count(self.key)
            self.event='ready'
        elif op=='testZero':
            self.event='zero' if self.total==0 else 'nonzero'
        elif op in ('regex','prefix','suffix','equals','blank','terminated'):
            line=self.buf.removesuffix(b'\n')
            # All patterns are from a fixed common subset of POSIX BRE and Python bytes regex.
            if op=='regex': hit=re.search(self.key,line) is not None
            elif op=='prefix':hit=line.startswith(self.key)
            elif op=='suffix':hit=line.endswith(self.key)
            elif op=='equals':hit=line==self.key
            elif op=='blank':hit=not line
            else:hit=self.buf.endswith(b'\n')
            self.event='yes' if hit else 'no'
        else:
            return super().step(op)
        self.ticks+=1

def execute(policy,pattern,path=None,data=None):
    m=Stream(pattern,data,path)
    try:
        while m.code is None:
            m.step(policy[m.event])
        return (b''.join(m.output),m.code),m.ticks,m.obs
    finally:m.cleanup()

def fit(demos,order,collect=None):
    # Each guess replays from the first example. Costs include rejected prefixes.
    policy=FIXED.copy()
    work=dict(attempts=0,steps=0,interactions=0,replays=0)
    def check():
        work['attempts']+=1
        for d in demos:
            work['replays']+=1
            m=Stream(d.pattern,d.data)
            try:
                while m.code is None:
                    a=policy.get(m.event)
                    if a is None:return m.event
                    m.step(a)
                    if a in ('emit','number') and not d.answer[0].startswith(b''.join(m.output)):
                        return False
                if (b''.join(m.output),m.code)!=d.answer:return False
            finally:
                m.cleanup()
                work['steps']+=m.ticks
                work['interactions']+=m.obs
        return True
    def visit():
        event=check()
        if event is True and collect is not None:
            collect.append(policy.copy())
            return False
        if isinstance(event,bool):return event
        for action in order[event]:
            policy[event]=action
            if visit():return True
        del policy[event]
        return False
    success=visit()
    if collect is not None:return work
    if not success:raise ValueError('no consistent policy')
    # Unvisited states receive the current prior's first legal action.
    return {**{s:v[0] for s,v in order.items()},**policy},policy,work
