"""Verify all frozen discoveries with independent Unix tools on unseen records."""
import hashlib,json,statistics
from collections import Counter
from pathlib import Path
from world import ROOT,OLD,run,LEARNED,BASE
from tasks import heldout,PIPELINES,oracle,raw_witness

def load(s):return json.loads((ROOT/s).read_text())
def experiments():
    original=load('blind.json')
    assert original['library_hash']==hashlib.sha256((OLD/'results'/'library.json').read_bytes()).hexdigest()
    for name,rs in {**original['search'],'extended':load('extended.json')}.items():
        for j,r in enumerate(rs):
            for k in PIPELINES:
                yield 'blind',name,j,k,r['matched'].get(k,{}).get('program'),r
    for method,source in [('beam',load('directed.json')['runs']),('complete',load('complete.json')),('control',load('controls.json'))]:
        for scorer,byname in source.items():
            for name,trials in byname.items():
                for j,r in enumerate(trials):
                    for k,record in r.items():
                        yield method+'-'+scorer,name,j,k,record['program'],record

def main():
    rows=list(experiments())
    programs={k:{tuple(raw_witness(spec))} for k,spec in PIPELINES.items()}
    for method,name,i,k,p,r in rows:
        if p:programs[k].add(tuple(p))
    counts=Counter()
    checks={k:{p:Counter() for p in ps} for k,ps in programs.items()}
    examples={}
    ids=[]
    for i,(kind,case) in enumerate(heldout()):
        counts[kind]+=1
        ids.append(hashlib.sha256(repr(case).encode()).hexdigest())
        for k,steps in PIPELINES.items():
            want=oracle(case,steps)
            for prog,stats in checks[k].items():
                actual,work=run(prog,case)
                stats.update(work)
                stats['exact']+=int(actual==want)
                stats['cases']+=1
                stats['loop_cases']+=int(work['loop_calls']>0)
                if i==0 and k in ('A','B'):
                    examples[' '.join(prog)]=dict(wanted=want.decode(),answer=actual.decode(),work=work)
                if list(prog)==raw_witness(steps):
                    assert actual==want,(k,kind,i)
    assert len(ids)==len(set(ids))==48
    report={}
    for method,name,i,k,p,r in rows:
        entry=report.setdefault(method,{}).setdefault(name,[dict(proposals=0,seconds=0,solved=[],loop_solved=[],miss=[],false_fits=[]) for _ in range(3)])[i]
        if method!='blind' or k=='A':
            entry['proposals']+=r['work']['attempts']
            entry['seconds']+=r['seconds']
        if not p:
            entry['miss'].append(k)
            continue
        m=checks[k][tuple(p)]
        if m['exact']==48:
            entry['solved'].append(k)
            if m['loop_calls']>0:entry['loop_solved'].append(k)
        else:entry['false_fits'].append([k,m['exact']])
    for method,arms in report.items():
        for name,rs in arms.items():
            print(method,name,sum(len(r['solved']) for r in rs),sum(len(r['loop_solved']) for r in rs),
                  sum(len(r['false_fits']) for r in rs),round(statistics.median(r['seconds'] for r in rs),3))
    result=dict(groups=counts,case_hashes=ids,report=report,examples=examples,
                costs={k:{' '.join(p):v for p,v in sorted(c.items())} for k,c in checks.items()})
    (ROOT/'validation.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':main()
