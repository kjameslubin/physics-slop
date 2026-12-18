"""Independent counts, complete local edit neighborhood, and extra checks."""
from pathlib import Path
import sys, json, random, itertools, collections
OUT=Path(__file__).resolve().parent
SRC=OUT.parent/'learned-questions'
sys.path.insert(0,str(SRC))
from core import read,decode,engine,edits,predict,policy,vocabularies
from qsets import task, SEEDS, ORDER, oracle,patterns,review_case
from verify_unix import reference
from seal import confirmed
from stress import stress_cases
from qplan import banks
CAP=48000
def save(name,report):
    (OUT/(name+'.json')).write_text(json.dumps(report,indent=2)+'\n')
def example_set():
    for seed in SEEDS:
        for j,item in enumerate(read(f'draw-{seed}.json')):
            t=task(seed,j)
            assert t.tid==item['tid']
            yield t,item
def misses():
    stress=tuple(stress_cases())
    log={}
    for t,item in example_set():
        a=item['arms']['screened']
        if not a['paths'] or a['six']['verified']: continue
        n,j=map(int,t.tid.split('.'))
        candidates=list(edits(a['six']['trace'],random.Random(n*1000+j+107)))
        exact=[]
        checked=0
        for idx,p in enumerate(candidates):
            if not all(predict(x,p)==y for x,y in zip(t.demos,t.goals,strict=True)):continue
            checked+=1
            if engine.run(t.guards,p)==t.truth:
                also=all(predict(x,p)==oracle(*x,t.code) for x in stress)
                exact.append(dict(edit=idx+1,consistent=checked+1,p=p,extra=also,retained=list(p) in a['paths']))
        assert len(a['paths'])<=12
        log[t.tid]=dict(original=a['six']['program'],target=t.code,all_edits=len(candidates),consistent=checked,
                retained=len(a['paths']),tested=a['edits']['edits'],good=exact)
    summary=dict(wrong=len(log),examined=sum(r['all_edits'] for r in log.values()),
        retained=sum(any(p['retained'] for p in r['good']) for r in log.values()),
        unlimited=sum(bool(r['good']) for r in log.values()),
        retained_strict=sum(any(p['retained'] and p['extra'] for p in r['good']) for r in log.values()),
        unlimited_strict=sum(any(p['extra'] for p in r['good']) for r in log.values()),
        newly_available=[k for k,r in log.items() if r['good'] and not any(p['retained'] for p in r['good'])],
        no_true_single_edit=[k for k,r in log.items() if not r['good']])
    print('neighborhood',summary,flush=True)
    save('edits',dict(summary=summary,details=log))
def verify():
    confirmed()
    # Recompute labels by executing the Unix reference. Also independently
    # sum the steps for each mode and compare to the reported scores.
    totals=collections.defaultdict(collections.Counter); charge=collections.Counter()
    n=0
    for t,row in example_set():
        labels=dict(zip(t.demos+t.guards,t.goals+t.truth,strict=True))
        for lib,a in row['arms'].items():
            for name,result in dict(six=a['six'],**a['outcomes']).items():
                used=result['raw_steps']
                if name!='six':
                    q=decode(result['query'])
                    assert labels.setdefault(q,result['answer'].encode())==result['answer'].encode()
                    if name.endswith('_active'):
                        used+=a['six']['raw_steps']+a['edits']['primitive_steps']
                        if len(a['paths'])>1:used+=16*sum(map(len,a['paths']))
                assert used==result['total_steps']
                charge[lib+'/'+name]+=used
                p=result['program']
                if p:
                    assert all(predict(x,p)==y for x,y in zip(t.demos,t.goals))
                    if name!='six':assert predict(q,p)==labels[q]
                ok=bool(p and all(predict(x,p)==y for x,y in zip(t.guards,t.truth)))
                assert ok==result['verified']
                totals[lib][name]+=int(ok and used<=CAP)
        assert len(labels)==row['unix']['count']
        for case,out in labels.items():assert reference(case,t.code)==out,t.tid
        n+=len(labels)
    ref=read('results.json')
    for lib,items in totals.items():
        for name,v in items.items():
            assert ref['vocabularies'][lib]['metrics'][name]['within_budget']==v
            assert ref['vocabularies'][lib]['metrics'][name]['steps']==charge[lib+'/'+name]
    print(n,dict(totals),flush=True)
    save('audit',dict(checked=n,verified=totals,steps=charge))
if __name__=='__main__':misses();verify()
