"""Candidate eligibility predicates and state-transition programs."""
from world import State,Result,LIB,apply,select,wire,PREVIOUS
from itertools import product
from functools import lru_cache
import json,os,random

ARMS=('scratch','ls','parts','low_cardinality','old_parts')

def inherited(model):
    # Harvest every filter and conditional affix predicate, independent of meaning.
    out=[]
    for op in model['base']+[e[2] for e in model['edits'].values() if e[0]=='insert']:
        if op[0] in ('omit','keep'):out.append(tuple(op[1:]))
        if op[0] in ('append','prepend'):out.append((op[2],'eq',op[3]))
    return out

def variants(atoms):
    for col,op,lit in atoms:
        for invert in (False,True):
            for follow in (False,True):
                yield ('test',follow,invert,col,op,lit)

def libraries(graph):
    # All training records can be inspected before any command is labeled.
    source=list(graph.info.values())
    fields=[{wire(r[j]) for r in source} for j in range(len(source[0]))]
    atoms=[(j,'eq',v.hex()) for j,values in enumerate(fields) for v in sorted(values)]
    atoms.extend((j,'start',bytes([v]).hex()) for j,values in enumerate(fields) for v in sorted({v[0] for v in values if v}))
    sizes=list(map(len,fields))
    generic=list(variants(atoms))
    inherited_edits=list(variants(inherited(LIB)))
    stale=list(variants(inherited(json.loads((PREVIOUS/'independent.json').read_text()))))
    assert set(inherited_edits)<=set(generic) and set(stale)<=set(generic)
    # The listing interface can match an exact record, optionally with the path separator.
    # Reversing or sorting a listing cannot change line membership.
    text=[('call',follow,flags,suffix) for flags in ('','0','3','03')
          for suffix in ('','/') for follow in (False,True)]
    return generic,sizes,{'ls':text,'parts':inherited_edits,'old_parts':stale}

def ordered(arm,lib,seed):
    generic,sizes,extras=lib
    rng=random.Random(7000+seed)
    base=generic.copy();rng.shuffle(base)
    if arm=='low_cardinality':base.sort(key=lambda p:sizes[p[3]])
    hot=extras.get(arm,[]).copy()
    if hot:rng.shuffle(hot)
    guesses=[('exists',False),('exists',True)]+hot+base
    return list(dict.fromkeys(guesses))

class Observer:
    def __init__(self,graph,cache=True):
        self.g=graph
        self.calls=0
        self.lines=lru_cache(None)(self._lines) if cache else self._lines
    def _lines(self,parent,flags):
        self.calls+=1
        out=apply(LIB,flags,self.g.entries[parent])
        return frozenset(out.split(b'\n')[:-1])
    def test(self,guard,child):
        # Lookup by name is available as a primitive in every arm. A directory test is not.
        if guard[1]:child=self.g.target(child)
        if child is None:return False
        if guard[0]=='call':
            parent=child[:-1]
            if parent not in self.g.entries or not child:return False
            return os.fsencode(child[-1]+guard[3]) in self.lines(parent,guard[2])
        row=self.g.info.get(child)
        if row is None:return False
        if guard[0]=='exists':return True
        return select(row,guard[3:])!=guard[2]

def learn_guard(pool,order,obs):
    # Return the earliest consistent predicate at each prefix. Never use held-out answers.
    selected=[];tested=0;checks=0;cursor=0;matched=0
    for n in range(1,len(pool)+1):
        while cursor<len(order):
            candidate=order[cursor]
            ok=True
            for j in range(matched,n):
                checks+=1
                node,out=pool[j]
                if obs.test(candidate,node)!=out:
                    ok=False;break
            if ok:
                matched=n;break
            matched=0;cursor+=1
        if cursor==len(order):raise ValueError('no matching predicate')
        tested=cursor+1
        selected.append((candidate,tested))
    return selected,dict(candidates=tested,checks=checks,listings=obs.calls)

# The path machine can copy four registers, push or pop a component, and
# choose whether to retain a symlink name. It has no transition labels built in.
REG=('home','last','root','here')
def bindings(g,state):
    return dict(here=state.here,last=state.last,root=(),home=g.home)

def walk(g,obs,guard,state,cmd,rules):
    b=bindings(g,state)
    if cmd is None:return True,b[rules['absent']]
    if cmd==rules['special']:return True,b[rules['special_value']]
    at=b[rules['absolute'] if cmd.startswith('/') else rules['relative']]
    parts=[x for x in cmd.split('/') if x and x!='.']
    mode=rules['parents']
    if mode=='simplify':
        stack=[]
        for x in parts:
            if x=='..' and stack and stack[-1]!='..':stack.pop()
            else:stack.append(x)
        parts=stack
    for x in parts:
        if x=='..':
            if mode=='ignore':continue
            if mode=='physical':at=g.locate(at)
            if at is None:return False,None
            at=at[:-1]
            continue
        parent=g.locate(at)
        if parent is None:return False,None
        child=parent+(x,)
        if not obs.test(guard,child):return False,None
        at=at+(x,) if rules['spelling']=='logical' else g.target(child)
        if at is None:return False,None
    return True,at

def run(g,obs,guard,policy,state,cmd):
    ok,to=walk(g,obs,guard,state,cmd,policy)
    values=bindings(g,state)
    values['result']=to
    a,b=policy['success' if ok else 'failure']
    s=State(values[a],values[b])
    return Result(ok,s,g.locate(s.here))

def learn_policy(g,guard,lessons):
    # First infer register updates from ordinary names. A successful one-edge
    # move supplies the endpoint of that edge as the 'result' candidate.
    obs=Observer(g)
    policy={};work={}
    for status,key in ((True,'success'),(False,'failure')):
        rows=[]
        for s,c,out in lessons:
            if not c or '/' in c or c.startswith('.') or len(c)<2 or out.ok!=status:continue
            child=g.locate(s.here)+(c,)
            if status and child in g.links:continue
            options=bindings(g,s)
            options['result']=s.here+(c,) if status else None
            rows.append((options,out.state))
        assert rows
        for i,(a,b) in enumerate(product((*REG,'result'),repeat=2),1):
            if all(State(m[a],m[b])==truth for m,truth in rows):
                policy[key]=(a,b);work[key]=i;break
        assert key in policy

    def ok(cases,plan):
        return all(run(g,obs,guard,plan,s,c)==out for s,c,out in cases)
    absent=[ex for ex in lessons if ex[1] is None]
    for i,name in enumerate(REG,1):
        policy['absent']=name
        if ok(absent,policy):work['absent']=i;break
    # Possible special tokens come from observed single-character operands.
    literals=sorted({c for _,c,_ in lessons if c and len(c)==1})
    normal=[ex for ex in lessons if ex[1] is not None and ex[1] not in literals]
    policy.update(special=None,special_value='root')
    grid=product(REG,REG,('ignore','physical','simplify','logical'),('physical','logical'))
    for i,(a,b,c,d) in enumerate(grid,1):
        policy.update(absolute=a,relative=b,parents=c,spelling=d)
        if ok(normal,policy):work['walk']=i;break
    if 'walk' not in work:raise ValueError('no matching path rule')
    for i,(literal,reg) in enumerate(product([None,*literals],REG),1):
        policy.update(special=literal,special_value=reg)
        if ok(lessons,policy):work['special']=i;break
    if 'special' not in work:raise ValueError('no matching complete program')
    return policy,work
