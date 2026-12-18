"""One experimental query on the original, unpatched six examples."""
from imports import *
import string
from itertools import chain
def rivals(code,ds,ys):
    p=vm.compile_words(PAIR,code)
    seen={tuple(vm.flattened(p))}
    trials=[p];proposals=0
    def gen():
        for j in range(len(p)+1):
            t='P' if not j else p[j-1][1]
            if j<len(p):
                yield p[:j]+p[j+1:]
                for op in PAIR[t]:
                    if op[1]==p[j][1]:yield p[:j]+[op]+p[j+1:]
            for op in PAIR[t]:
                if op[1]==t:yield p[:j]+[op]+p[j:]
    for q in gen():
        raw=tuple(vm.flattened(q))
        if raw in seen:continue
        seen.add(raw)
        if not q or q[0][0]!='P' or q[-1][1]!=ys[0][0] or any(a[1]!=b[0] for a,b in zip(q,q[1:])):continue
        proposals+=1
        if all(vm.visible(vm.execute(d,q),False)==y for d,y in zip(ds,ys)):trials.append(q)
    return trials,proposals
def tree(root,rng,flip):
    # Build a fresh intervention. No edits to any demonstration or test.
    suffix=rng.choice(['.txt','.py','.md'])
    marker='start.cfg'
    base=root/'project'
    local=base/'cwd'
    target=base/'dest'
    vm.emit(base/marker,'dest\n')
    def word():return ''.join(rng.choice(string.ascii_letters) for _ in range(rng.randint(1,4)))
    for folder in (local,target):
        vm.emit(folder/(word()+suffix))
        for k in range(rng.randint(0,5)):
            branch=folder/word() if rng.random()<.4 else folder
            if branch.is_file():branch=branch.with_name(branch.name+'-dir')
            leaf=branch/(word()+rng.choice([suffix,'.other','']))
            if leaf.is_dir():leaf=leaf.with_name(leaf.name+'-file')
            vm.emit(leaf)
    d=vm.Disk(root,(suffix,marker) if flip else (marker,suffix),local.relative_to(root).parts)
    return d,dict(config=target,current=local),suffix
def ask_one(seed,flip,src,ys,code,path):
    clock=perf_counter()
    ds=[x[0] for x in src[:6]]
    for d in ds:d.cache.clear();d.cost.clear()
    programs,proposals=rivals(code,ds,ys)
    rng=random.Random(seed+3145)
    cases=[];pred=[];score=[]
    if len(programs)>1:
        for j in range(12):
            row=tree(path/str(j),rng,flip)
            cases.append(row)
            outputs=[vm.visible(vm.execute(row[0],p),False) for p in programs]
            pred.append(outputs)
            score.append(len(programs)**2-sum(n*n for n in Counter(outputs).values()))
    choice=max(range(len(cases)),key=score.__getitem__) if score and max(score)>0 else None
    work=sum((d.cost for d in ds+[x[0] for x in cases]),Counter())
    record=dict(choice=choice,split=score,proposals=proposals,vm=dict(work),ms=(perf_counter()-clock)*1000,
                candidates=[[a[2] for a in p] for p in programs])
    return programs,cases,pred,record

def job(spec):
    suite,seed,flip=spec
    first=suite=='heldout'
    tag='learn' if first else 'hold'
    make=f.make if first else f.confirm.varied
    saved=read(SRC/(suite+'-stress.json'))['rows']
    out=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        src=[make(root/str(i),seed,flip,i) for i in range(8)]
        pending=[]
        for j,v in enumerate(saved):
            if v['seed']!=seed or v['flip']!=flip:continue
            name=v['task'];scope=v['scope'];r=v['runs'][tag]
            assert r['code']
            y=[f.reference(x,scope,name) for x in src[:6]]
            progs,cases,preds,log=ask_one(seed,flip,src,y,r['code'],root/('trial'+str(j)))
            # Choose the query before requesting a label. Index 0 is a separate
            # passive control. Every policy gets at most one answer.
            chosen={'original':0}
            for mode,k in [('active',log['choice']),('random',0 if cases else None)]:
                if k is None:chosen[mode]=0;continue
                goal=f.reference(cases[k],scope,name)
                winner=next((n for n,z in enumerate(preds[k]) if z==goal),None)
                chosen[mode]=winner
                if mode=='active':
                    d=cases[k][0]
                    log['question']=dict(files=sorted(str(x.relative_to(d.root)) for x in d.root.rglob('*') if x.is_file()),
                            args=d.args,answer=goal,first=preds[k][0])
            log.update(seed=seed,flip=flip,name=name,scope=scope,selected=chosen)
            pending.append((log,progs,r['ok']))
        tests=[make(root/str(i),seed,flip,i) for i in range(8,56)]
        tests.extend(f.stress.extra(root/('x'+str(i)),i,flip) for i in range(24))
        for v,progs,prior in pending:
            answers=[f.reference(x,v['scope'],v['name']) for x in tests]
            hits={j:sum(vm.visible(vm.execute(x[0],progs[j]),False)==y for x,y in zip(tests,answers))
                  for j in set(v['selected'].values()) if j is not None}
            v['matches']={k:hits.get(j,0) for k,j in v['selected'].items()}
            assert (hits[0]==72)==prior
            out.append(v)
    return out
if __name__=='__main__':
    f.seal()
    with ProcessPoolExecutor(max_workers=4) as pool:
        for name,seeds in [('heldout',f.SEEDS),('confirm',f.confirm.FRESH)]:
            rows=sum(pool.map(job,[(name,s,flip) for s in seeds for flip in (False,True)]),[])
            counts={k:sum(x['matches'][k]==72 for x in rows) for k in ['original','random','active']}
            print(name,counts,Counter(v['name'] for v in rows if v['matches']['active']!=72),
                    sum(v['choice']!=None for v in rows),flush=True)
            save(name+'-probe.json',dict(counts=counts,rows=rows))
