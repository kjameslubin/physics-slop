"""Compare always-on path calls with trying the two existing calls as a prefix."""
from pathlib import Path
import sys,inspect,json,hashlib,tempfile,random
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
HERE=Path(__file__).resolve().parent
SRC=HERE.parent/'typed-search'
sys.path.insert(0,str(SRC))
import beam
import strict as t
vm=t.vm
assert hashlib.sha256((SRC/'beam.py').read_bytes()).hexdigest()==t.load('lock.json')['beam.py']
# Only change the initial vector of (type,value,working directory) triples.
source=inspect.getsource(beam.solve)
original='initial=tuple((\'P\',d.start,d.start) for d in disks)'
assert source.count(original)==1
ns=vars(beam).copy()
exec(source.replace(original,'initial=policy.prefix_states'),ns)
suffix_solve=ns['solve']
PAIRS=tuple(tuple(v[0]) for v in t.prior())
assert PAIRS==( ('f10','f12'), ('f11','f13') )
LIMIT=24000
HEAD=LIMIT//8
def save(k,data):
    (HERE/(k+'.json')).write_text(json.dumps(data,indent=1)+'\n')
def search(ds,goals,witness,mode):
    pp=beam.policy(t.GROUPS[0] if mode=='pair' else (),'recent')
    all_ds=ds+witness
    costs=Counter()
    spent=0
    def finish(words,stage):
        return dict(code=words,stage=stage,attempts=spent,costs=dict(costs))
    if mode in ('prefix','hard'):
        for d in all_ds:d.cache.clear();d.cost.clear()
        viable=[]
        for pair in PAIRS:
            states=[('P',d.start,d.start) for d in all_ds]
            for step in vm.compile_words(pp.lib,pair):
                spent+=1
                for j,d in enumerate(all_ds):
                    states[j]=vm.step(d,states[j],step)
                    if j<len(ds) and states[j] is None:break
                if None in states[:len(ds)]:break
            if None not in states[:len(ds)]:viable.append((pair,tuple(states)))
        costs+=sum((d.cost for d in all_ds),Counter())
        if len(viable)==1:
            pair,pp.prefix_states=viable[0]
            room=(HEAD if mode=='prefix' else LIMIT)-spent
            hit=suffix_solve(pp,ds,goals,witness,192,room,16-len(pair),1,False,False)
            spent+=hit['attempts'];costs+=hit['costs']
            if hit['fits']:return finish(list(pair)+hit['fits'][0]['code'],'prefix')
            if mode=='hard':return finish(None,'prefix exhausted')
    # The ordinary branch starts from scratch. No work on the prefix is refunded.
    hit=beam.solve(pp,ds,goals,witness,192,LIMIT-spent,16,1,False,False)
    spent+=hit['attempts'];costs+=hit['costs']
    return finish(hit['fits'][0]['code'] if hit['fits'] else None,'ordinary')
def evaluate(mode,ds,goals,witness,tests,truth):
    r=search(ds,goals,witness,mode)
    assert r['attempts']<=LIMIT
    success=False
    if r['code']:
        prog=vm.compile_words(beam.policy(t.GROUPS[0],'recent').lib,r['code'])
        r['raw']=vm.flattened(prog)
        assert all(vm.visible(vm.execute(d,prog),False)==y for d,y in zip(ds,goals))
        r['matches']=sum(vm.visible(vm.execute(d,prog),False)==y for d,y in zip(tests,truth))
        success=r['matches']==len(tests)
    r.update(success=success,charge=r['attempts'] if success else LIMIT)
    return r
def original_job(job):
    seed,kind,flip=job
    trials=[]
    stored=t.load('strict-early.json')
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        demo,wit,_,tests=t.cases(root,seed,flip,kind,False,24)
        for k,fn in [('a',t.extra_cases),('b',t.more)]:
            (root/k).mkdir()
            tests+=fn(root/k,kind,flip,False)
        disks=lambda rows:[row[0] for row in rows]
        assert len(tests)==72
        for name,role in t.NEW.items():
            if role!=kind:continue
            goals=[t.reference(v,name) for v in demo]
            truth=[t.reference(v,name) for v in tests]
            runs={m:evaluate(m,disks(demo),goals,disks(wit),disks(tests),truth) for m in ('base','pair','prefix')}
            old=next(v['runs'] for v in stored if v['seed']==seed and v['flip']==flip and v['name']==name)
            for m,tag in [('base','recent_base'),('pair','recent')]:
                assert runs[m]['charge']==old[tag]['strict_charge'] and runs[m]['attempts']==old[tag]['attempts']
                assert runs[m]['costs']==old[tag]['costs']
            trials.append(dict(seed=seed,flip=flip,kind=kind,task=name,runs=runs))
    return trials
def summ(rows):
    out={}
    for mode in rows[0]['runs']:
        rr=[x['runs'][mode] for x in rows]
        out[mode]=dict(n=len(rr),ok=sum(r['success'] for r in rr),by10=sum(r['charge']<=10000 for r in rr),
              charge=sum(r['charge'] for r in rr),actual=sum(r['attempts'] for r in rr),
              costs=sum((Counter(r['costs']) for r in rr),Counter()),stages=Counter(r['stage'] for r in rr))
    return out
if __name__=='__main__':
    jobs=[(s,k,f) for s in t.SEEDS for k in ('tree','notes','local','file') for f in (False,True)]
    with ProcessPoolExecutor(max_workers=2) as pool: rows=sum(pool.map(original_job,jobs),[])
    print(summ(rows))
    save('prefix',dict(totals=summ(rows),rows=rows))
