"""Diagnostic only. Can changing two grammar expressions reach a missing solution?"""
from crosscheck import *
def groups(p):
    slots=[]
    for o in p:
        if o in ('has','prefix','suffix','equal','keep','reject'):slots[-1]+=(o,)
        else:slots.append((o,))
    assert all(x in engine.ROW or x in engine.INT for x in slots)
    return slots

def options(expr):
    if expr in engine.INT:return [x for x in engine.INT if x!=expr and (x==('decimal',))==(expr==('decimal',))]
    scalar=lambda e:e[0] in ('length','size','countLF','widest','shortest')
    return [x for x in engine.ROW if x!=expr and scalar(x)==scalar(expr)]

def variants(src):
    for i,j in itertools.combinations(range(len(src)),2):
        seq=list(src)
        for a,b in itertools.product(options(src[i]),options(src[j])):
            seq[i],seq[j]=a,b
            yield tuple(itertools.chain.from_iterable(seq))

def main():
    review=json.loads((OUT/'edits.json').read_text())['details']
    extra=tuple(stress_cases())
    log={}
    for t,item in example_set():
        if t.tid not in review or review[t.tid]['good']:continue
        old=review[t.tid]['original']
        src=groups(old)
        cost=attempts=matched=0; passing=[]
        for prog in variants(src):
            attempts+=1
            for x,y in zip(t.demos,t.goals):
                cost+=len(prog)
                if predict(x,prog)!=y:break
            else:
                matched+=1
                if engine.run(t.guards,prog)==t.truth and all(predict(x,prog)==oracle(*x,t.code) for x in extra):
                    passing.append(prog)
        log[t.tid]=dict(before=old,group=t.family,edits=attempts,work=cost,matched=matched,passing=passing)
    print('Extra coverage',sum(bool(r['passing']) for r in log.values()),'of',len(log))
    print(collections.Counter(r['group'] for r in log.values() if r['passing']))
    print('extra work',sum(r['work'] for r in log.values()))
    print('examples',[(k,r['passing'][0]) for k,r in log.items() if r['passing']][:3])
    save('two_changes',log)
if __name__=='__main__': main()
