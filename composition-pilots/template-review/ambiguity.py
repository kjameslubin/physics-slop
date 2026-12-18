"""Enumerate all programs licensed by each fitted rule and its planted counterpart."""
from recount import *
from lengths import variants
from itertools import product

def swap(p):return tuple(t^1 for t in p)
def canon(p):return min(p,swap(p))
def blocks(rows):
    support=defaultdict(set)
    for row in rows[:64]:
        p=canon(row[1])
        for s in (p[:6],p[1:]):support[canon(s)].add(p)
    return {u for p,e in support.items() if len(e)>=3 for u in (p,swap(p))}

def candidates(rule,bank):
    mask=rule[:7]
    i,j=map(int,rule[7:])
    a,b=mask.count('A'),mask.count('B')
    left={p[i:i+a] for p in bank}
    right={p[j:j+b] for p in bank}
    programs=set()
    for p,q,f in product(left,right,range(6)):
        data={'A':iter(p),'B':iter(q),'X':iter((f,))}
        programs.add(tuple(next(data[m]) for m in mask))
    return programs,len(left),len(right)
if __name__=='__main__':
    result=[]
    for r in read(D/'length-choices.csv'):
        if r['arm']!='free':continue
        n=int(r['split'][0])
        cases,key=variants(int(r['seed']),n)
        bank=blocks(cases)
        assert key==r['target']
        true,a,b=candidates(key,bank)
        fit,c,d=candidates(r['final'],bank)
        seen={p for kind,p,*rest in cases if kind=='weave'}
        assert seen<=true
        result.append(dict(seed=r['seed'],split=r['split'],target=key,learned=r['final'],
            exact=int(r['final']==key),equivalent=int(fit==true),left=a,learned_left=c,right=b,learned_right=d,
            correct_programs=len(true),extra=len(fit-true),missed=len(true-fit),observed=len(seen&fit)))
    write(D/'ambiguity.csv',result)
