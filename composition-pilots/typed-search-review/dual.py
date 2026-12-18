"""One beam started at both the ordinary state and the state reached by the mined pair."""
import prefix as p
from prefix import *
import paired
from collections import defaultdict
# Insert the valid extra root before the loop. Keep the original root first.
patch="""    seen={initial};fits=[];chosen=set()
    for words,states in policy.extra_roots:
        if states not in seen:
            queue.append((states,vm.compile_words(policy.lib,words),policy.start,0.))
            seen.add(states)"""
body=source.replace('    seen={initial};fits=[];chosen=set()',patch)
body=body.replace('            src=states[0][0]','            if len(program)>=depth:continue\n            src=states[0][0]')
assert 'extra_roots' in body and 'if len(program)>=depth' in body
space=vars(beam).copy()
exec(body,space)
both=space['solve']
def dual_search(ds,goals,witness,mode):
    if mode!='dual':return p.search(ds,goals,witness,mode)
    pp=beam.policy((),'recent')
    all_ds=ds+witness
    for d in all_ds:d.cache.clear();d.cost.clear()
    pp.extra_roots=[]
    spent=0
    for pair in PAIRS:
        states=[('P',d.start,d.start) for d in all_ds]
        for step in vm.compile_words(pp.lib,pair):
            spent+=1
            for j,d in enumerate(all_ds):
                states[j]=vm.step(d,states[j],step)
                if j<len(ds) and states[j] is None:break
            if None in states[:len(ds)]:break
        if None not in states[:len(ds)]:
            assert not all(vm.visible(x,False)==y for x,y in zip(states,goals))
            pp.extra_roots.append((pair,tuple(states)))
    costs=sum((d.cost for d in all_ds),Counter())
    hit=both(pp,ds,goals,witness,192,LIMIT-spent,16,1,False,False)
    spent+=hit['attempts'];costs+=hit['costs']
    code=hit['fits'][0]['code'] if hit['fits'] else None
    return dict(code=code,stage='joint' if pp.extra_roots else 'ordinary',attempts=spent,costs=dict(costs))
def compare(args):
    which,seed,flip,kind=args
    rows=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        if which=='original':
            demo,wit,_,tests=t.cases(root,seed,flip,kind,False,24)
            for k,fn in [('a',t.extra_cases),('b',t.more)]:
                (root/k).mkdir()
                tests+=fn(root/k,kind,flip,False)
            cases=demo+wit+tests
            pairs=[(task,None) for task,group in t.NEW.items() if group==kind]
        else:
            cases=[paired.make_case(root/str(i),seed+i,flip,i>=8) for i in range(56)]
            pairs=[(task,scope) for task in paired.KINDS for scope in ('config','current')]
        ds=[x[0] for x in cases]
        for name,scope in pairs:
            y=[t.reference(v,name) if scope is None else paired.answer(v,name,scope) for v in cases]
            runs={}
            for method in ['pair','dual']:
                r=dual_search(ds[:6],y[:6],ds[6:8],method)
                correct=False
                if r['code']:
                    prog=vm.compile_words(beam.policy(t.GROUPS[0],'recent').lib,r['code'])
                    r['raw']=vm.flattened(prog)
                    results=[vm.visible(vm.execute(d,prog),False) for d in ds]
                    assert results[:6]==y[:6]
                    correct=results[8:]==y[8:]
                assert r['attempts']<=LIMIT
                r.update(success=correct,charge=r['attempts'] if correct else LIMIT)
                runs[method]=r
            rows.append(dict(task=name,seed=seed,flip=flip,scope=scope,suite=which,runs=runs))
    return rows
if __name__=='__main__':
    jobs=[('original',s,f,k) for s in t.SEEDS for f in (False,True) for k in ('tree','notes','local','file')]
    jobs.extend((which,s,f,None) for which,seeds in [('matched',(2252381,7821601)),('fresh',(9391471,3127683))] for s in seeds for f in (False,True))
    with ProcessPoolExecutor(max_workers=3) as pool:rows=sum(pool.map(compare,jobs),[])
    report={}
    for group in ('original','matched','fresh'):
        sub=[v for v in rows if v['suite']==group]
        report[group]=summ(sub)
        print(group,[(k,v['ok'],v['by10'],v['charge'],v['actual'],v['costs']['inner']) for k,v in report[group].items()],flush=True)
    save('dual',dict(totals=report,rows=rows))
