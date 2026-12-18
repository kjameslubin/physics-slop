"""One demonstration set, five possible requests, identical first search and rivals."""
from balanced import *
import ask,fresh,fixed
TASKS=('names','distinct','sorted','lowercase','trim')
DRAWS=(9701421,5706701,1489391,7917121)
def demo(root,seed,i,flip):
    rng=random.Random(seed+i)
    base=root/'project'
    dirs=dict(current=base/'cwd',config=base/'dest')
    ext=rng.choice(['.txt','.py','.md'])
    vm.emit(base/'start.cfg','dest\n')
    for dest in dirs.values():
        for k in range(rng.randrange(4,9)):
            stem=chr(97+k)
            loc=dest/(stem+' group') if k%2 else dest
            vm.emit(loc/(stem+str(rng.randrange(1,10000))+(ext if k%3 else '.other')))
    args=('start.cfg',ext)
    return vm.Disk(root,args[::-1] if flip else args,('project','cwd')),dirs,ext
def label(row,scope,k):
    _,dirs,_=row
    names=tuple(x.name for x in sorted(dirs[scope].rglob('*')) if x.is_file())
    return 'SS',{'names':names,'sorted':tuple(sorted(names)),'distinct':tuple(dict.fromkeys(names)),
           'lowercase':tuple(v.lower() for v in names),'trim':tuple(v.strip() for v in names)}[k]
def add_case(root,flip,rich):
    base=root/'project'
    dirs=dict(current=base/'cwd',config=base/'dest')
    vm.emit(base/'start.cfg','dest\n')
    for scope,p in dirs.items():
        mark='MyFile' if scope=='current' else 'Report'
        if rich:
            for name in ('a/ '+mark+'.md','b/alpha.md','c/alpha.md','d/!Final.other'):vm.emit(p/name)
        else:
            vm.emit(p/(mark+'.md'))
            vm.emit(p/'z.other')
    args=('start.cfg','.md')
    return vm.Disk(root,args[::-1] if flip else args,('project','cwd')),dirs,'.md'
def tests(root,seed,i,flip):
    row=f.cases(root,seed,flip,i+8)
    for p in row[1].values():
        vm.emit(p/'a group'/(' Repeat'+row[2]))
        vm.emit(p/'z group'/(' Repeat'+row[2]))
        vm.emit(p/'z group'/'!End.other')
    return row
def run(job):
    seed,flip=job
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        rows=[demo(root/str(i),seed,i,flip) for i in range(8)]
        ds=[v[0] for v in rows];out=[]
        checks=[tests(root/('test'+str(i)),seed+19003,i,flip) for i in range(24)]
        for i,scope in enumerate(('current','config')):
            ys=[label(x,scope,'names') for x in rows[:6]]
            assert all([label(x,scope,k) for x in rows[:6]]==ys for k in TASKS)
            r=f.allocate.allocate(ds,ys,'learn',fresh.c.WEIGHTS)
            assert r['code']
            programs,cases,pred,q=ask.ask_one(seed*100+i,flip,rows,ys,r['code'],root/('q'+scope))
            assert len(cases)==12
            for rich in (False,True):
                v=add_case(root/(scope+str(rich)),flip,rich)
                cases.append(v);pred.append([vm.visible(vm.execute(v[0],prog),False) for prog in programs])
            def split(v):return len(v)**2-sum(n*n for n in Counter(v).values())
            assert list(map(split,pred[:12]))==q['split']
            # Retain eleven original trees and substitute one rich tree. No reference in the choice.
            ix=[13]+list(range(11))
            extra=max(ix,key=lambda j:split(pred[j]))
            methods={'initial':None,'active':q['choice'],'fixed':12,'replace_one':extra,'diagnostic':13}
            answers={k:[label(v,scope,k) for v in cases] for k in TASKS}
            gold={k:[label(v,scope,k) for v in checks] for k in TASKS}
            assert len(set(map(tuple,gold.values())))==len(TASKS)
            signatures=[[vm.visible(vm.execute(x[0],p),False) for x in checks] for p in programs]
            assert all(y in signatures for y in gold.values())
            def success(k,j):
                winner=0 if j is None else next((n for n,val in enumerate(pred[j]) if val==answers[k][j]),None)
                return winner is not None and signatures[winner]==gold[k]
            result={m:[k for k in TASKS if success(k,j)] for m,j in methods.items()}
            expected=sum(success(k,j) for k in TASKS for j in range(12))/12
            out.append(dict(seed=seed,flip=flip,scope=scope,initial=r['code'],proposals=r['attempts'],
                 candidates=len(programs),edit_trials=q['proposals'],winning_programs={k:q['candidates'][signatures.index(gold[k])] for k in TASKS},
                 choices=methods,splits=list(map(split,pred)),passed=result,uniform=expected,
                 answers_per_tree=[len({answers[k][j] for k in TASKS}) for j in range(14)],
                 max_possible=max(len({answers[k][j] for k in TASKS}) for j in range(12))))
    return out
if __name__=='__main__':
    with ProcessPoolExecutor(max_workers=3) as pool:
        records=sum(pool.map(run,[(s,b) for s in DRAWS for b in (False,True)]),[])
    totals={m:dict(total=sum(len(v['passed'][m]) for v in records),
                   tasks=Counter(k for v in records for k in v['passed'][m])) for m in records[0]['passed']}
    totals['uniform']=sum(v['uniform'] for v in records)
    totals['best_separation']=sum(v['max_possible'] for v in records)
    print(totals)
    save('questions',dict(totals=totals,records=records))
