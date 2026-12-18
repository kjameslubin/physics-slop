"""Fresh replication of the one-layer comparison with aligned total beam budgets."""
from experiment import *
import allocate,layer,initial,confirm,stress,cap_check
DRAW=(66043571,67910371)
def cases(root,seed,flip,i):
    d,paths,ext=confirm.varied(root,seed,flip,i)
    for j,p in enumerate(paths.values()):
        # Vary which last regular file also matches. All tasks see the same data.
        if i%2==0:vm.emit(p/'~~~'/('MiXeD'+str(j)+ext))
        else:vm.emit(p/'~~~'/('Other'+str(j)+'.bin'))
    return d,paths,ext
def run(job):
    seed,flip,tasks=job
    weights=read('model.json')['weights']
    allocate.Lane.__init__=layer.init
    out=[]
    with tempfile.TemporaryDirectory() as tmp:
        rows=[cases(Path(tmp)/str(i),seed,flip,i) for i in range(56)]
        ds=[x[0] for x in rows]
        for name in tasks:
            answers={s:[reference(v,s,name) for v in rows] for s in ('current','config')}
            assert answers['current'][:6]!=answers['config'][:6]
            for scope,y in answers.items():
                modes=['one192','one384','learn96','learn192','hand192','hold32','even']
                random.Random(seed+flip+TEST.index(name)).shuffle(modes)
                runs={}
                for m in modes:
                    if m.startswith('one'):r=confirm.single(ds[:8],y[:6],int(m[3:]))
                    else:
                        allocate.Lane.collect=initial.collect if m=='hold32' else layer.observe
                        allocate.stream=cap_check.half if m=='learn96' else stream
                        mode={'hand192':'rule','even':'even'}.get(m,'learn')
                        r=allocate.allocate(ds[:8],y[:6],mode,weights)
                    runs[m]=r
                for r in runs.values():grade(r,ds[8:],y[8:])
                out.append(dict(seed=seed,flip=flip,task=name,scope=scope,runs=runs))
    return out
def seal():
    lock()
    inputs=['confirm.py','initial.py','layer.py','cap_check.py','freeze.json','stress.py','final.py','replication.md']
    h={p:hashlib.sha256((HERE/p).read_bytes()).hexdigest() for p in inputs}
    if not (HERE/'replication-lock.json').exists():write('replication-lock.json',h)
    assert h==read('replication-lock.json')
if __name__=='__main__':
    seal()
    jobs=[(s,f,TEST[j:j+2]) for s in DRAW for f in (False,True) for j in range(0,len(TEST),2)]
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=sum(pool.map(run,jobs),[])
    stress.replay([rows])
    seal()
    write('replication.json',dict(rows=rows,totals=summarize(rows)))
    print(summarize(rows))
