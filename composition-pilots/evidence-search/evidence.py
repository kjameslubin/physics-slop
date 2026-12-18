"""Generate small comparisons over a list of names and an example output."""
from roots import *
from itertools import product
from functools import lru_cache
def old(obs,y,mode):
    scores=[]
    for views in obs:
        e=(position.Positional if mode=='position' else Evidence)(y)
        for z in views:e.observe(z,())
        scores.append(max(e.best) if mode!='four' else max(e.best[j] for j in (0,3,4,5)))
    return scores,len(obs)*len(PROBES)

# Compare only scalar summaries. No candidate produces the target list.
OPS={'reverse':lambda v:v[::-1],'sort':lambda v:tuple(sorted(v)),
     'unique':lambda v:tuple(dict.fromkeys(v)),'first':lambda v:v[0] if v else None,
     'last':lambda v:v[-1] if v else None,'count':len}
def programs():
    # Drop redundant projections by behavior on a fixed, task-independent sample.
    checks=[(),('m','a','m','c'),('b','a','b'),('a','a','b','z','z'),('c','a','b','c','a')]
    seen=set();out=[]
    for depth in range(3):
        for body in product(('reverse','sort','unique'),repeat=depth):
            for op in ('first','last','count'):
                seq=body+(op,)
                fp=tuple(calc(a,seq) for a in checks)
                if fp not in seen:out.append(seq);seen.add(fp)
    return out
def calc(v,seq):
    for op in seq:v=OPS[op](v)
    return v
def returns_num(expr):return expr[-1]=='count'
def generate(kind):
    src=programs()
    goal=src if kind=='SS' else [()]
    return sorted([(s,g) for s in src for g in goal if returns_num(s)==(returns_num(g) if g else kind=='I')],
                  key=lambda z:(sum(len(t) for t in z),z))

def string(pair):
    return ' '.join(pair[0])+' = '+(' '.join(pair[1]) or 'answer')
def bank(obs,y,rules):
    # Normalize only case and path components. Shared prefixes are computed once.
    def norm(v):
        if isinstance(v,str):return v.lower()
        if isinstance(v,int):return v
        return tuple((p[-1] if isinstance(p,tuple) else p).lower() for p in v)
    kind=y[0][0]
    sources=[[tuple(norm(v[1]) for v in q) for q in group] for group in obs]
    outputs=tuple(norm(v[1]) for v in y)
    memo={}
    def run(idx,code):
        if not code:return outputs if idx is None else sources[idx[0]][idx[1]]
        k=idx,tuple(code)
        if k not in memo:
            seq=run(idx,code[:-1])
            memo[k]=tuple(OPS[code[-1]](v) for v in seq)
        return memo[k]
    scores={}
    for left,right in rules:
        goal=run(None,right)
        values=[]
        for i,views in enumerate(sources):
            quality=[]
            for j in range(len(views)):
                x=run((i,j),left)
                quality.append(sum(a is not None and a==b for a,b in zip(x,goal))/len(goal))
            values.append(max(quality))
        scores[string((left,right))]=values
    return scores,len(memo)+len(rules)*len(obs)*len(PROBES)
def combine(table,selected,mode='max'):
    if mode=='vary':
        selected=[key for key in selected if max(table[key])>min(table[key])]
    if not selected:return [0.]*K
    ev=zip(*(table[key] for key in selected))
    return [max(row) for row in ev]
def rank(obs,y,mode,model):
    if mode in ('four','six','position'):return old(obs,y,mode)
    if mode=='blind':return [0.]*K,0
    kind=y[0][0]
    if mode=='learn':rules=model[kind]
    elif mode=='hand':
        # Strong generic comparison. Preserve cardinality and both endpoints.
        rules=[r for r in generate(kind) if len(r[0])==1 and
               (not r[1] or r[1]==r[0])]
    else:rules=generate(kind)
    data,cost=bank(obs,y,rules)
    return combine(data,list(data),mode),cost
