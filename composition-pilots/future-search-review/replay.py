"""Rebuild from local records. Only write in this review directory."""
from pathlib import Path
import sys, json, random, hashlib
import numpy as np
OUT=Path(__file__).resolve().parent
SRC=OUT.parent/'future-search'
sys.path.insert(0,str(SRC))
from solve import load,fit_task,pack,neural,review
from final import test_tasks, verify_inputs, SEEDS
from screen import metrics, HAND, RULES, policy
from lock import check
from audit import promotion
from history import sample
from suites import suite
from mine import mine
from learn import train,auc

def plain(x):return json.loads(json.dumps(x))
def check_row(r,b):
    for k in ('valid','proposals','scored','expanded','trace','program','raw_steps','macro_attempts'):
        assert plain(r[k])==b[k],k
def compare():
    result={}
    result['freeze']=check()['frozen']
    fp={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in SRC.iterdir() if p.is_file()}
    tasks=test_tasks()
    ref=verify_inputs(tasks)
    assert plain(ref['tasks'])==plain(load('manifest.json')['tasks'])
    result['unix_cases']=ref['oracle_checks']
    print('Unix checks',result['unix_cases'],flush=True)
    records=load('history.json')['records']
    rng=random.Random(5362)
    samples=[]; seen=0
    for t,rec in zip(suite('history'),records,strict=True):
        assert rec['tid']==t.tid
        for i,b in enumerate(rec['tries']):
            check_row(fit_task(t,pack(seed=(14,52,90)[i])),b)
            seen+=1
        samples+=list(sample(t,rec,rng))
    stored=[json.loads(s) for s in (SRC/'branches.jsonl').read_text().splitlines()]
    for a,b in zip(samples,stored,strict=True):
        for v in a,b:v.pop('ms')
        assert plain(a)==b
    result.update(history_attempts=seen,rollouts=len(samples),successes=sum(r['success'] for r in samples))
    x=np.array([r['inputs'] for r in samples],dtype='f')
    y=np.array([[r['success'],r['reward']] for r in samples],dtype='f')
    dev=np.array([int(r['task'].split('.')[-1])%4==0 for r in samples])
    p=train(x,y)
    assert all(np.allclose(a,b,atol=1e-6) for a,b in zip(policy(),p,strict=True))
    c=train(x[~dev],y[~dev])
    val=neural(x[dev],c)
    scores=[np.array([review(v) for v in x[dev].tolist()]),val[:,0],val[:,1]]
    ids=[(r['task'],r['stage']) for r,q in zip(samples,dev) if q]
    labels=y[dev,0]
    groups=[[i for i,s in enumerate(ids) if s==k] for k in sorted(set(ids))]
    mixed=[g for g in groups if 0<labels[g].sum()<len(g)]
    result.update(heldout_branches=len(ids),decisions=len(groups),mixed_decisions=len(mixed),diagnostics={})
    for name,s in zip(['review','success','discounted'],scores):
        result['diagnostics'][name]={'pooled_auc':auc(labels,s),'mean_within_choice_auc':float(np.mean([auc(labels[g],s[g]) for g in mixed])),
        'top_success_break_ties_evenly':sum(float(labels[g][s[g]==s[g].max()].mean()) for g in mixed)}
    cand=mine(records)
    for k in ('shortlist','eligible','distinct_templates'):assert plain(cand[k])==load('candidates.json')[k]
    calls=promotion()
    assert calls==load('selection.json')['selected']
    result['calls']=calls
    print('Recreated history and policy',result,flush=True)
    p=policy()
    cal=load('calibration.json')
    for k,rows in cal['runs'].items():
        assert metrics(rows)==cal['summary'][k]
        for j,(t,b) in enumerate(zip(suite('calibrate'),rows,strict=True)):
            check_row(fit_task(t,pack([],317+997*j),k,p),b)
    assert max(RULES,key=lambda k:cal['summary'][k]['utility'])==cal['chosen']=='blend'
    prom=list(suite('promote'))
    result['screened']=0
    for row in load('screening.json')['ledger']:
        assert row['proposal']==plain(cand['shortlist'][row['index']]['body'])
        saved=load('pair-%d.json'%row['index'])
        for arm,lib in [('current',row['prior']),('new',row['prior']+[row['proposal']])]:
            for j,(t,b) in enumerate(zip(prom,saved[arm],strict=True)):
                check_row(fit_task(t,pack(lib,625+997*j),'blend',p),b)
                result['screened']+=1
    result['replays']=result['fits']=result['passed']=0
    result['summary']={}
    for seed in SEEDS:
        saved=load(f'test-{seed}.json')
        assert len(saved)==13
        result['summary'][seed]={}
        for name,rows in saved.items():
            k,arm=name.split('_')
            lib={'base':[],'mined':calls,'table':calls,'hand':HAND[:3],'dedup':HAND[3:6]}[arm]
            backend='table' if arm=='table' else 'macro'
            assert metrics(rows)==load('scores.json')[str(seed)]['summary'][name]
            assert all(np.median(r['fit_times'])==r['elapsed'] for r in rows)
            for j,(t,b) in enumerate(zip(tasks,rows,strict=True)):
                assert t.tid==b['tid']
                r=fit_task(t,pack(lib,seed+997*j,backend),k,p)
                check_row(r,b)
                result['replays']+=1
                result['fits']+=int(bool(r['program']))
                result['passed']+=int(r['valid'])
            result['summary'][seed][name]=sum(r['valid'] for r in rows)
        print(seed,result['summary'][seed],flush=True)
    check()
    assert all(hashlib.sha256((SRC/f).read_bytes()).hexdigest()==v for f,v in fp.items())
    result['source_sha256']=fp
    (OUT/'replay.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__':compare()
