"""Hold the action interface and budgets fixed. Disable mined loops, keep the old action table."""
import json, random, sys, hashlib
from pathlib import Path
from collections import Counter
import numpy as np
OUT=Path(__file__).resolve().parent
SRC=OUT.parent/'stream-transfer'
sys.path.insert(0,str(SRC))
import world
from compare import build,SEEDS,CAP
from guide import generate
from validate import load, experiments
from tasks import heldout, oracle, PIPELINES
from search import search
from complete import find
from directed import beam
from world import BASE, LEARNED, FUSED, run

def masked(r):
    if isinstance(r,dict):
        return {k:masked(v) for k,v in r.items() if k not in ('seconds','loop_steps','loop_calls')}
    if isinstance(r,(list,tuple)):return [masked(v) for v in r]
    return r

def no_calls(*a):raise AssertionError('loop called')
def check(a,b):
    assert masked(a)==masked(b)
    assert a['work'].get('loop_calls',0)==0
    assert a['work'].get('loop_steps',0)==0

def main():
    result={}
    j=load('validation.json')
    cases,targets=build()
    programs={k:v for k,v in targets.items()}
    old=load('blind.json')
    assert old['operators']['learned']==BASE+LEARNED
    assert old['library_hash']==hashlib.sha256((world.OLD/'results/library.json').read_bytes()).hexdigest()
    # Check if every compressed action matches the old policy and block dispatch.
    bodies={}
    for name in ['grep','first','wc','cat']:
        token=world.loops[name]
        assert all(world.tables[name][s]==a for s,a in token['body'].items())
        bodies[name]=len(token['body'])
        world.loops[name]={'trigger':None}
    result['body_entries_matching_policy']=bodies
    world.invoke=no_calls
    with np.load(SRC/'ranker.npz',allow_pickle=False) as f:
        params=[f[f'arr_{i}'] for i in range(4)]
    logs={'beam':load('directed.json')['runs'],'complete':load('complete.json'),'control':load('controls.json')}
    tested=Counter()
    charged=Counter()
    fits={}
    for i,seed in enumerate(SEEDS):
        rng=random.Random(seed)
        priority={op:rng.random() for op in BASE+LEARNED+FUSED}
        ops=sorted(BASE+LEARNED,key=priority.get)
        a=search(cases,targets,ops,CAP)
        check(a,old['search']['learned'][i])
        charged['blind']+=a['work']['attempts']
        for g,k in programs.items():
            fits['blind',i,k]=a['matched'].get(k,{}).get('program')
            for family,group in logs.items():
                for mode,arms in group.items():
                    key=family+'-'+mode
                    p=params if mode=='neural' else None
                    if family=='beam':r=beam(cases,g,ops,p)
                    else:r=find(cases,g,ops,p,cache=mode!='finish_only',finish=mode!='cache_only')
                    check(r,arms['learned'][i][k])
                    charged[key]+=r['work']['attempts']
                    fits[key,i,k]=r['program']
    cached={}
    verified=Counter()
    counters=Counter()
    for (method,i,k),prog in fits.items():
        tested[method]+=1
        if not prog:continue
        pair=(k,tuple(prog))
        if pair not in cached:
            stat=Counter()
            for kind,c in heldout():
                want=oracle(c,PIPELINES[k])
                out,cost=run(prog,c)
                stat.update(cost)
                stat['exact']+=int(want==out)
                stat['cases']+=1
                stat['loop_cases']+=int(cost['loop_calls']>0)
            saved=j['costs'][k][' '.join(prog)]
            assert stat['loop_calls']==stat['loop_steps']==stat['loop_cases']==0
            assert all(stat[f]==saved.get(f,0) for f in ['cases','exact','ops','tool_calls','old_steps','old_reads'])
            cached[pair]=stat
            counters.update(stat)
        if cached[pair]['exact']==48:verified[method]+=1
    result['same_program_or_miss']=tested
    result['attempts_identical']=charged
    result['verified_solves_without_loops']=verified
    result['unique_task_programs']=len(cached)
    result['cases_rerun']=counters['cases']
    result['loop_calls']=counters['loop_calls']
    result['policy_steps']=counters['old_steps']
    x,y=generate(781)
    rule=(np.where(x[:,0]>0,x[:,2],x[:,7])==1)
    result['ranker_train']={'match':int((rule==y[:,0]).sum()),'total':len(y)}
    assert (rule==y[:,0]).all()
    print(json.dumps(result,indent=2))
    (OUT/'ablation.json').write_text(json.dumps(result,indent=2)+'\n')
if __name__=='__main__': main()
