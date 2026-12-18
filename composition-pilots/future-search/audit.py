"""Read the frozen run, replay the labels, and localize changes in search."""
import json
import itertools
import statistics
import sys
import numpy as np
from final import SEEDS, test_tasks, same
from screen import metrics, policy, RULES, BUDGET
from solve import (ROOT, load, save, ms, run, initial, bindings, output, atom,
                   measure, prepare, search, pack, trusted, digest)
from suites import suite
from lock import check

def labels():
    tasks={t.tid:t for t in suite('history')}
    rows=[json.loads(x) for x in (ROOT/'branches.jsonl').read_text().splitlines()]
    for r in rows:
        t=tasks[r['task']]
        head=r['prefix']+r['choice']
        x=tuple(atom(v,a,head) for v,a in t.demos)
        assert output(x)!=t.goals
        assert measure(x,prepare(t.goals))==r['inputs']
        assert r['limit']==144 and 0<r['proposals']<=144
        if r['fit']:
            assert run(t.demos,head+r['fit'])==t.goals
        ok=bool(r['fit'] and trusted(t,head+r['fit']))
        assert ok==r['success']
        assert r['reward']==ok*(1.-.8*r['proposals']/144)
    return dict(n=len(rows),success=sum(r['success'] for r in rows),
                false_fit=sum(bool(r['fit'] and not r['success']) for r in rows))

def promotion():
    chosen=[]
    for r in load('screening.json')['ledger']:
        assert r['prior']==chosen
        a=load('pair-%d.json'%r['index'])
        before,after=metrics(a['current']),metrics(a['new'])
        assert before==r['before'] and after==r['after']
        passed=after['throughput']>before['throughput']*1.02 and after['solves']>=before['solves']
        assert r['accepted']==passed
        if passed:chosen.append(r['proposal'])
    assert chosen==load('selection.json')['selected']
    return chosen

def inspect(t,j,lib,expected,reference):
    # Read the local variables of this run only at the beam cut. No score,
    # limit or choice is changed. Look for states along the successful path,
    # including intermediate states inside a call, regardless of path spelling.
    x=initial(t.demos)
    args=bindings(t.demos)
    targets={}
    path=[]
    for group,_ in reference['trace']:
        for op in group:
            x=tuple(atom(v,a,[op]) for v,a in zip(x,args))
            path.append(op)
            if not op.startswith('arg') and op not in ('has','prefix','suffix','equal'):
                targets[x]=' '.join(path)
    cuts=[]
    def witness(frame,event,arg):
        if event=='line' and frame.f_code is search.__code__:
            values=frame.f_locals
            if 'idx' in values and len(cuts)==values['_']:
                import linecache
                if 'queue=[pool[j]' in linecache.getline(frame.f_code.co_filename,frame.f_lineno):
                    pool,vs=values['pool'],values['val']
                    order=sorted(range(len(pool)),key=vs.__getitem__,reverse=True)
                    assert order[:8]==values['idx']
                    cuts.append(dict(size=len(order),kept=[
                        dict(path=' '.join(pool[k][1]),score=vs[k]) for k in order[:8]],matches=[
                        dict(rank=n,score=vs[k],ahead=sum(s>vs[k] for s in vs),ties=vs.count(vs[k]),
                             prefix=targets[pool[k][0]],via=' '.join(pool[k][1]))
                        for n,k in enumerate(order,1) if pool[k][0] in targets]))
        return witness if frame.f_code is search.__code__ else None
    p=policy()
    options=pack(lib,SEEDS[0]+997*j)
    prev=sys.gettrace()
    try:
        sys.settrace(witness)
        r=search(initial(t.demos),args,t.goals,options,'blend',p)
    finally:
        sys.settrace(prev)
    r=json.loads(json.dumps(r))
    for k in ('program','trace','proposals','scored','expanded','raw_steps'):
        assert r[k]==expected[k]
    return cuts

def audit():
    frozen=check()
    chosen=promotion()
    out=dict(frozen=frozen['frozen'],lock=digest(ROOT/'lock.json'),labels=labels(),
             python=sys.version.split()[0],numpy=np.__version__,orders={})
    tasks=test_tasks()
    manifest=load('manifest.json')
    import hashlib
    for t,ref in zip(tasks,manifest['tasks'],strict=True):
        for k in ('guards','demos'):
            assert hashlib.sha256(repr(getattr(t,k)).encode()).hexdigest()==ref[k]
        assert list(t.code)==ref['code'] and t.tid==ref['tid']
    summaries=load('scores.json')
    old=load('legacy.json')
    same(old['runs']['old_loop'],old['runs']['old_table'])
    for k,rs in old['runs'].items():assert metrics(rs)==old['metrics'][k]
    replayed=solutions=0
    for seed in SEEDS:
        arms=load(f'test-{seed}.json')
        if seed==SEEDS[0]:same(arms['blend_hand'],old['runs']['old_table'])
        for rule in RULES:
            same(arms[rule+'_mined'],arms[rule+'_table'])
        report={}
        def hit(r):return r['valid'] and r['elapsed']<=BUDGET
        for a,rows in arms.items():
            assert summaries[str(seed)]['summary'][a]==metrics(rows)
            valid=[];wrong={}
            for r,t in zip(rows,tasks,strict=True):
                assert r['tid']==t.tid and r['family']==t.family
                assert statistics.median(r['fit_times'])==r['elapsed']
                assert r['proposals']<=1600
                if r['program'] is None:
                    assert not r['valid'] and r['trace'] is None
                    continue
                assert r['program']==[op for part,_ in r['trace'] for op in part]
                assert run(t.demos,r['program'])==t.goals
                results=run(t.guards,r['program'])
                replayed+=1
                assert (results==t.truth)==r['valid']
                if r['valid']:
                    valid.append((t,r['program']))
                    solutions+=1
                else:
                    wrong[t.tid]=[i for i,(x,y) in enumerate(zip(results,t.truth)) if x!=y]
            used=sum(hit(r) and any(m for p,m in r['trace']) for r in rows)
            times=[]
            for _ in range(3):
                start=ms()
                for t,path in valid:run(t.guards,path)
                times.append(ms()-start)
            report[a]=dict(families={k:sum(hit(r) for r in group) for k,group in
                        itertools.groupby(rows,key=lambda r:r['family'])},used=used,
                        missed_cases=wrong,replay_median_ms=statistics.median(times),
                        false_fits_on_first_generated=sum(0 in v for v in wrong.values()),
                        false_fits_on_generated=sum(min(v)<12 for v in wrong.values()),
                        false_fits_on_source=sum(max(v)>=14 for v in wrong.values()))
        pa=arms['blend_base'];pb=arms['blend_mined']
        changes={k:[j for j,(x,y) in enumerate(zip(pa,pb)) if hit(y)-hit(x)==z]
                 for k,z in [('wins',1),('losses',-1)]}
        if seed==SEEDS[0]:
            out['beam_cuts']={}
            for j in changes['wins']+changes['losses']:
                ref=pa[j] if hit(pa[j]) else pb[j]
                out['beam_cuts'][j]={arm:inspect(tasks[j],j,lib,rows[j],ref)
                      for arm,lib,rows in [('base',[],pa),('mined',chosen,pb)]}
        out['orders'][seed]=dict(changes=changes,arms=report)
    out.update(fits=replayed,passed=solutions)
    return out

if __name__=='__main__':
    out=audit()
    save('audit.json',out)
    print('Replayed',out['fits'],'fits across two orders.',out['passed'],'verified.')
    for seed,report in out['orders'].items():print(seed,report['changes'])
