"""Reproduce the former losses. This entire cohort is development data."""
from beam import *

def audit():
    amendment()
    machine=Machine()
    fixed=Q.review_case()
    old=vocabularies()['screened']
    out=[]
    for seed in Q.SEEDS:
        for j,rec in enumerate(oldread(f'draw-{seed}.json')):
            t=Q.task(seed,j)
            examples=t.demos+(fixed,)
            labels=t.goals+(oracle(*fixed,t.code),)
            checks=t.guards+tuple(stress_cases())
            truth=t.truth+tuple(oracle(*x,t.code) for x in stress_cases())
            order=Q.ORDER+997*j
            def valid(p):return bool(p and E.run(checks,p)==truth)
            f=machine.walk(examples,labels,order)
            base=rec['arms']['primitive']['outcomes']['designed']
            assert list(first(f) or [])==(base['program'] or []) and f['work']==base['raw_steps']
            result=dict(tid=t.tid,shape=t.shape,original=valid(first(f)))
            for mode in ['primitive','actions','frequency']:
                y=f if first(f) else machine.walk(examples,labels,order,mode,limit=CAP-f['work'])
                result[mode]=dict(program=first(y),ok=valid(first(y)),work=y['work']+(f['work'] if y!=f else 0),
                                  called=bool(y['solutions'] and any(m for c,m in y['solutions'][0]['trace'])))
            six=rec['arms']['screened']['six']
            if six['program'] and not six['verified']:
                orig=machine.walk(t.demos,t.goals,order,calls=old)
                assert list(first(orig))==six['program'] and orig['work']==six['raw_steps']
                result['coverage']={}
                for method in ('edits','beam'):
                    a=candidates(machine,t.demos,t.goals,seed*1000+j+107,orig,method)
                    if method=='edits':assert [list(p) for p in a['paths']]==rec['arms']['screened']['paths']
                    for p in a['paths']:assert E.run(t.demos,p)==t.goals
                    a['valid']=[i for i,p in enumerate(a['paths']) if valid(p)]
                    result['coverage'][method]=a
            out.append(result)
        print('through',seed,flush=True)
    save('diagnostic.json',out)
    print('base',sum(r['original'] for r in out))
    for k in ['primitive','actions','frequency']:
        print(k,sum(r[k]['ok'] for r in out),sum(r[k]['work'] for r in out),sum(r[k]['called'] and r[k]['ok'] for r in out))
    for k in ('edits','beam'):
        subset=[r['coverage'][k] for r in out if 'coverage' in r]
        print(k,len(subset),sum(bool(r['valid']) for r in subset),sum(r['work'] for r in subset))
if __name__=='__main__':audit()
