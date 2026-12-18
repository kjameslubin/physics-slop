"""Propose parameterized fragments from verified search traces alone."""
from collections import defaultdict,Counter
from solve import *

def normalize(code):
    slots=[]
    body=[]
    for op in code:
        if op.startswith('arg'):
            if op not in slots:slots.append(op)
            op='$'+str(slots.index(op))
        body.append(op)
    return tuple(body),tuple(slots)

def bind(body,binding):return tuple(binding[int(w[1:])] if w.startswith('$') else w for w in body)

def mine(records):
    start=ms()
    sources=defaultdict(lambda:defaultdict(set))
    for rec in records:
        if not rec['success']:continue
        trace=rec['tries'][-1]['trace']
        assert all(not macro for code,macro in trace)
        for start_i,(part,_) in enumerate(trace):
            # Only fragments taking a stream argument and returning complete values.
            if tuple(part) not in ROW:continue
            raw=()
            for group,_ in trace[start_i:]:
                raw+=tuple(group)
                if len(raw)<2:continue
                body,binding=normalize(raw)
                sources[body][binding].add(rec['tid'])
    ranked=[]
    for body,bindings_used in sources.items():
        support=len(set().union(*bindings_used.values()))
        if support<2:continue
        n=len(body)
        slots=len(next(iter(bindings_used)))
        # One copy of the template and one binding list per live slot.
        gain=(n-1)*support-n-(1+slots)*len(bindings_used)
        if gain<=0:continue
        for args,solved in bindings_used.items():
            if len(solved)<2:continue
            code=bind(body,args)
            ranked.append(dict(template=body,binding=args,body=code,support=support,
                             binding_support=len(solved),training_tasks=sorted(solved),gain=gain,
                             priority=gain*len(solved)/support))
    ranked.sort(key=lambda e:(-e['priority'],-e['binding_support'],e['body']))
    return dict(mining_ms=ms()-start,distinct_templates=len(sources),eligible=ranked,shortlist=ranked[:10])

if __name__=='__main__':
    report=mine(load('history.json')['records'])
    save('candidates.json',report)
    print(report['distinct_templates'],len(report['eligible']))
    for i,r in enumerate(report['shortlist']):print(i,r['body'],r['support'],r['binding_support'],round(r['priority'],2))
