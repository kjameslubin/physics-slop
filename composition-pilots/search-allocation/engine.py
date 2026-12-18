"""Typed search as a resumable iterator. A yield charges one proposed instruction."""
from pathlib import Path
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from time import perf_counter
import json,sys,tempfile,random
HERE=Path(__file__).resolve().parent
REVIEW=HERE.parent/'typed-search-review'
sys.path.insert(0,str(REVIEW))
import paired
from prefix import beam,t,vm
import numpy as np
CAP=24000
def write(name,data):
    (HERE/name).write_text(json.dumps(data,indent=1)+'\n')
def read(path):
    return json.loads((HERE/path).read_text())
BASE=beam.policy((),'recent').lib
PAIR=beam.policy(t.GROUPS[0],'recent').lib
LAST={**PAIR,'P':PAIR['P'][2:]+PAIR['P'][:2]}
SHORT=PAIR['P'][:2]
assert LAST['P'][:-2]==BASE['P']
def start(ds):
    for d in ds:d.cost.clear();d.cache.clear()
    return tuple(('P',d.start,d.start) for d in ds)
def advance(ds,state,op,n):
    out=[]
    for i,d in enumerate(ds):
        y=vm.step(d,state[i],op)
        if y is None and i<n:return None
        out.append(y)
    return tuple(out)
def match(state,goals):
    return state and state[0][0]==goals[0][0] and all(s[:2]==g for s,g in zip(state,goals))

def stream(ds,goals,initial,lib,stats,prefix=(),restore=False,width=192,observe=None):
    """Same type quotas, end checks and within-layer pruning as the original."""
    n=len(goals)
    queue=[(initial,prefix)]
    seen={initial:prefix}
    saved={}
    for level in range(len(prefix),16):
        if not queue:break
        pool=[];pending=set()
        for state,path in queue:
            for a in lib[state[0][0]]:
                # The state and action completely determine the next state.
                key=(state,a) if restore else None
                if restore and key in saved:
                    z=saved[key];stats['replayed']+=1
                else:
                    z=advance(ds,state,a,n)
                    if restore:saved[key]=z
                child=path+(a,)
                if observe is not None and z:observe(z,child)
                if z is not None and z not in pending:
                    allowed=z not in seen
                    if not allowed and restore:
                        # A previously accepted tokenization may have lost its
                        # descendants. Give the SAME raw code one second route.
                        old=seen[z]
                        allowed=(old is not None and len(old)<len(child)
                                 and vm.flattened(old)==vm.flattened(child))
                        if allowed:stats['offered']+=1
                    if allowed:
                        pending.add(z)
                        if match(z,goals):
                            yield child
                            return
                        pool.append((z,child))
                yield None
        if goals[0][0]=='I':
            def ready(pair):
                z=pair[0]
                return z[0][0] in ('SS','PP') and all(len(s[1])==g[1] for s,g in zip(z,goals))
            pool.sort(key=ready,reverse=True)
        queue=[];rest=[];counts=Counter()
        for z,p in pool:
            tag=z[0][0]
            if counts[tag]<width//len(vm.TYPES):
                counts[tag]+=1;queue.append((z,p))
            else:rest.append((z,p))
        queue+=rest[:width-len(queue)]
        for z,p in queue:
            if z in seen:
                stats['restored']+=1
                seen[z]=None
            else:seen[z]=p

def consume(it,n):
    used=0
    for _ in range(n):
        try:x=next(it)
        except StopIteration:return used,None,True
        used+=1
        if x:return used,x,True
    return used,None,False

def result(ds,attempts,path,stats,clock):
    assert attempts<=CAP
    return dict(attempts=attempts,code=[a[2] for a in path] if path else None,
                raw=vm.flattened(path) if path else None,stats=dict(stats),
                costs=dict(sum((d.cost for d in ds),Counter())),ms=(perf_counter()-clock)*1000)
def basic(ds,goals,mode):
    clock=perf_counter();x=start(ds);stats=Counter()
    lib={'last':LAST,'first':PAIR,'base':BASE,'restore':LAST,'first_restore':PAIR}[mode]
    it=stream(ds,goals,x,lib,stats,restore='restore' in mode)
    spent,path,_=consume(it,CAP)
    return result(ds,spent,path,stats,clock)
def grade(r,tests,truth):
    hits=0
    if r['code']:
        p=vm.compile_words(PAIR,r['code'])
        assert vm.flattened(p)==r['raw']
        hits=sum(vm.visible(vm.execute(d,p),False)==y for d,y in zip(tests,truth))
    r.update(matches=hits,ok=hits==len(truth),charge=r['attempts'] if hits==len(truth) else CAP)
def summarize(rows):
    out={}
    for tag in rows[0]['runs']:
        rr=[v['runs'][tag] for v in rows]
        out[tag]=dict(n=len(rr),correct=sum(v['ok'] for v in rr),by1000=sum(v['charge']<=1000 for v in rr),
              by3000=sum(v['charge']<=3000 for v in rr),by10000=sum(v['charge']<=10000 for v in rr),
              charge=sum(v['charge'] for v in rr),actual=sum(v['attempts'] for v in rr),
              inner=sum(v['costs']['inner'] for v in rr),requests=sum(v['costs']['requests'] for v in rr),
              ms=round(sum(v['ms'] for v in rr),2),stats=sum((Counter(v['stats']) for v in rr),Counter()))
    return out
