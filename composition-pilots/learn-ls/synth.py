"""Enumerate and verify programs against raw input/output pairs. No command names."""
import itertools,collections
from language import interpret,compose,wire

def atoms(examples):
    n=len(examples[0][0][0])
    tokens=[sorted({wire(r[j]) for rows,_ in examples for r in rows}) for j in range(n)]
    letters=[sorted(set(b''.join(values))) for values in tokens]
    return n,tokens,letters

def orders(n):
    return [['reverse']]+[['sort',i,d] for i in range(n) for d in (False,True)]

def predicates(tokens,letters):
    for keep in ('omit','keep'):
        for i,vals in enumerate(tokens):
            for b in vals:yield [keep,i,'eq',b.hex()]
            for relation in ('has','end','start'):
                for b in letters[i]:yield [keep,i,relation,bytes([b]).hex()]

def pipelines(examples):
    n,tokens,letters=atoms(examples)
    # A nonempty byte terminator is constrained by the last output byte.
    endings={out[-1] for _,out in examples if out}
    sep=list(endings)+[None] if len(endings)==1 else [None]
    ops=[[]]+[[op] for op in orders(n)]
    tests=[[]]+[[op] for op in predicates(tokens,letters)]
    for length in range(3):
        for ns in range(2):
            nt=length-ns
            if nt not in (0,1):continue
            for j in range(n):
                for e in sep:
                    # Discard output fields missing a required byte.
                    available=set(letters[j])
                    if e is not None:available.add(e)
                    if any(not set(goal)<=available for _,goal in examples):continue
                    for f in tests[1:] if nt else tests[:1]:
                        for s in ops[1:] if ns else ops[:1]:
                            for cap in (1,2,4,8,16,0):
                                yield [['read',cap],*f,*s,['write',j,e]]

def changes(program,examples):
    n,tokens,letters=atoms(examples)
    for i in range(1,len(program)-1):
        yield ['delete',i,None]
    gaps=list(range(len(program)-1,0,-1))
    for op in orders(n):
        for i in gaps:yield ['insert',i,op]
    for op in predicates(tokens,letters):
        for i in gaps:yield ['insert',i,op]
    field=program[-1][1]
    outchars=sorted(set(b''.join(g for _,g in examples)))
    for tag in ('append','prepend'):
        for j,vv in enumerate(tokens):
            for v,b in itertools.product(vv,outchars):
                for i in gaps:yield ['insert',i,[tag,field,j,v.hex(),b]]

def fit(examples,base=None):
    active=[0];trace=[]
    while True:
        used=[examples[i] for i in active]
        pool=pipelines(used) if base is None else changes(base,used)
        for count,candidate in enumerate(pool,1):
            prog=candidate if base is None else compose(base,{'x':candidate},['x'])
            if all(interpret(prog,rows)==goal for rows,goal in used):break
        else:raise RuntimeError('search space exhausted')
        failure=next((i for i,(rows,g) in enumerate(examples) if interpret(prog,rows)!=g),None)
        trace.append(dict(examples=active.copy(),proposals=count,candidate=candidate,failed=failure))
        if failure is None:return candidate,trace
        active.append(failure)

def possible_orders(model,keys):
    # Collapse priorities whose executable code is identical on every subset.
    reps={}
    for perm in itertools.permutations(keys):
        programs=[]
        for n in range(2,len(keys)+1):
            for subset in itertools.combinations(keys,n):
                programs.append(compose(model['base'],{k:model['edits'][k] for k in subset},perm))
        reps.setdefault(repr(programs),list(perm))
    return list(reps.values())
