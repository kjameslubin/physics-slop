"""Lock the solver output before assessing any new example."""
from cases import *
from collections import defaultdict
import csv,sys,json

def load(f):
    with (ROOT/f).open() as h:
        return list(csv.DictReader(h))

def write(f,rows):
    with (ROOT/f).open('w',newline='') as h:
        w=csv.DictWriter(h,fieldnames=rows[0])
        w.writeheader()
        w.writerows(rows)

def name(p):
    return ' '.join('ABC'[int(t)//2]+str(int(t)%2) for t in p)

def pack(p):
    return ''.join(map(str,p))

def selected(source,n=N):
    groups=defaultdict(lambda:defaultdict(list))
    for r in load(source):
        groups[int(r['seed']),r['arm']][int(r['rep'])].append(r)
    for (s,arm),runs in groups.items():
        assert len(runs)==3
        key=lambda r:tuple(v for k,v in r.items() if k not in ['ns','rep','build_ns'])
        assert all(len(v)==n and list(map(key,v))==list(map(key,runs[0])) for v in runs.values())
        index=sorted(runs,key=lambda k:sum(int(r['ns']) for r in runs[k]))[1]
        yield s,arm,runs[index]

def score(source='runs.csv',out='',seedadd=0):
    rows=[]
    cases={}
    for s,arm,items in selected(source):
        if s not in cases:
            cases[s]=generate(s+seedadd)
        used=set()
        for raw,(kind,p,base,slot,arg,rate) in zip(items,cases[s]):
            i=int(raw['i'])-1
            q=tuple(map(int,raw['result']))
            x=inputs(s+seedadd,i)
            assert np.array_equal(answer(q,x),answer(p,x))
            probe=inputs(s+seedadd,i,True)
            y=answer(p,probe)
            actual=answer(q,probe)
            hits=int(np.all(actual==y,axis=1).sum())
            first=kind=='insert' and base not in used
            if kind=='insert':
                used.add(base)
            rows.append(dict(**raw,kind=kind,base=base,slot=slot,arg=arg,rate=rate,
                             first=int(first),truth=pack(p),same=int(p==q),correct=hits,
                             passed=int(hits>=TEST*.95),library=int(int(raw['family'])<3)))
    write(out+'scores.csv',rows)
    return rows

def summary(rows,out=''):
    arms=list(dict.fromkeys(r['arm'] for r in rows))
    totals=[]
    for arm in arms:
        part=[r for r in rows if r['arm']==arm]
        for group in ['all','support','mixed','intact','insert','first','hole','weave','random','dry','full']:
            data=[r for r in part if group=='all' or r['kind']==group or
                (group=='mixed' and r['kind']!='support') or (group=='first' and int(r['first'])) or
                (group=='dry' and int(r['rate'])==0) or (group=='full' and int(r['rate'])==100)]
            if not data:
                continue
            def tot(k):
                return sum(int(r[k]) for r in data)
            totals.append(dict(arm=arm,group=group,n=len(data),passed=tot('passed'),
                 exact_program=tot('same'),hits=tot('correct'),accuracy=tot('correct')/(TEST*len(data)),
                 via_library=tot('library'),skip=sum(not int(r['attempt']) for r in data),
                 steps=tot('steps'),checks=tot('checks'),screens=tot('screen'),
                 milliseconds=tot('ns')/1e6,build_ms=tot('build_ns')/1e6))
    write(out+'summary.csv',totals)
    for k in ['all','mixed','intact','insert','first','hole','weave','random','dry']:
        print(k)
        for r in totals:
            if r['group']==k:
                print('{arm:10} {passed:4}/{n:<4} {exact_program:4} {via_library:4} {skip:4} {steps:10} {milliseconds:8.3f} {build_ms:7.3f}'.format(**r))
if __name__=='__main__':
    summary(score())
