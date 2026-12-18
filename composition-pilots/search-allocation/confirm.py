"""Fresh data with varying case at the lexicographic extremes."""
from experiment import *
import allocate,initial,cap_check
FRESH=(31247531,44061331)
normal=allocate.Lane.collect
def varied(root,seed,flip,i):
    d,paths,ext=make(root,seed,flip,i)
    rand=random.Random(seed*1000+i)
    for p in paths.values():
        if i%3!=2:
            stem=rand.choice(['Qz','Abc','aA','XZ','Bj'])+str(rand.randrange(900))
            vm.emit(p/'~~last'/(stem+ext))
        if i%2:
            vm.emit(p/('!'+str(rand.randrange(100))+'Head'+ext))
        for j in range(rand.randrange(1,5)):
            vm.emit(p/('part'+str(j))/('Shared'+ext))
        if i>=8:vm.emit(p/'A'/('_early'+ext))
    return d,paths,ext
def single(ds,y,width):
    clock=perf_counter();state=start(ds);stats=Counter()
    n,p,_=consume(stream(ds,y,state,PAIR,stats,width=width),CAP)
    return result(ds,n,p,stats,clock)
def run(job):
    seed,flip,subset=job
    weights=read('model.json')['weights']
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        rows=[varied(Path(tmp)/str(i),seed,flip,i) for i in range(56)]
        ds=[v[0] for v in rows]
        for name in subset:
            truths={s:[reference(x,s,name) for x in rows] for s in ('config','current')}
            assert truths['config'][:6]!=truths['current'][:6]
            for scope,y in truths.items():
                runs={}
                methods=['single192','single384','update','hold','hand','hold96','hand96']
                random.Random(seed+TEST.index(name)).shuffle(methods)
                for method in methods:
                    if method.startswith('single'):
                        r=single(ds[:8],y[:6],int(method[6:]))
                    else:
                        allocate.Lane.collect=normal if method=='update' else initial.collect
                        allocate.Lane.move=cap_check.capped
                        allocate.stream=cap_check.half if method.endswith('96') else stream
                        r=allocate.allocate(ds[:8],y[:6],'rule' if method.startswith('hand') else 'learn',weights)
                    runs[method]=r
                for r in runs.values():grade(r,ds[8:],y[8:])
                results.append(dict(seed=seed,flip=flip,task=name,scope=scope,runs=runs))
    return results
if __name__=='__main__':
    lock()
    inputs=['confirm.py','initial.py','cap_check.py','freeze.json','stress.py']
    files={f:hashlib.sha256((HERE/f).read_bytes()).hexdigest() for f in inputs}
    if not (HERE/'confirm-lock.json').exists():write('confirm-lock.json',files)
    assert read('confirm-lock.json')==files
    jobs=[(s,f,TEST[j:j+2]) for s in FRESH for f in (False,True) for j in range(0,len(TEST),2)]
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=sum(pool.map(run,jobs),[])
    write('confirm.json',dict(rows=rows,totals=summarize(rows)))
    import stress
    stress.replay([rows])
    write('confirm-stress.json',dict(rows=rows,totals=summarize(rows)))
    print(summarize(rows))
