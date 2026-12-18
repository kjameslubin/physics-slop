from fit_allocator import *
import hashlib
SEEDS=(11937221,58266091,39170311)
TEST=('first_name','sorted_distinct','directories','total_files','lower_last','fold_names','last_file','count_suffix')
METHODS=('first','even','neutral','favor_current','favor_call','rule','learn')
def make(root,seed,flip,i):
    row=paired.make_case(root,seed+i,flip,i>=8)
    d,both,ext=row
    rng=random.Random(seed*100+i)
    # Identical distribution at both roots. Decoys outside both should be ignored.
    vm.emit(root/'zzz'/('z'+ext))
    for path in both.values():
        for j in range(rng.randrange(4)):
            vm.emit(path/('folder '+str(j))/('pair'+ext))
        for j in range(rng.randrange(3)):
            vm.emit(path/('Mix'+str(j)+ext))
        if i>=8:
            vm.emit(path/('Top File'+ext))
            vm.emit(path/('_marker'+ext))
            vm.emit(path/('trap'+ext+'.bak'))
            vm.emit(path/('x'+ext)/('Mixed'+ext.upper()))
            vm.emit(path/('aa'+ext)/('z'+ext))
            vm.emit(path/'zzzz'/('_marker'+ext))
            if i%2:vm.emit(path/'0 head'/('Zz'+ext))
    return row
def reference(row,scope,task):
    d,paths,ext=row
    root=paths[scope]
    files=sorted(v.relative_to(d.root).parts for v in root.rglob('*') if v.is_file())
    hits=[v for v in files if v[-1].endswith(ext)]
    if task=='first_name':return 'S',hits[0][-1]
    if task=='sorted_distinct':return 'SS',tuple(sorted({v[-1] for v in hits}))
    if task=='directories':return 'I',sum(v.is_dir() for v in root.iterdir())
    if task=='total_files':return 'I',len(files)
    if task=='lower_last':return 'S',hits[-1][-1].lower()
    if task=='fold_names':return 'SS',tuple(v[-1].lower() for v in files)
    if task=='last_file':return 'P',files[-1]
    if task=='count_suffix':return 'I',len(hits)
    raise ValueError(task)
def trial(job):
    seed,flip,subset=job
    params=read('model.json')['weights']
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        rows=[make(Path(tmp)/str(i),seed,flip,i) for i in range(56)]
        ds=[v[0] for v in rows]
        for name in subset:
            ys={s:[reference(v,s,name) for v in rows] for s in ('current','config')}
            assert ys['current'][:6]!=ys['config'][:6]
            for scope,y in ys.items():
                runs={}
                methods=list(METHODS)
                random.Random(seed+TEST.index(name)+int(flip)).shuffle(methods)
                for m in methods:
                    if m=='first':r=basic(ds[:8],y[:6],'first')
                    else:r=allocate(ds[:8],y[:6],m,params)
                    if r['code']:
                        prog=vm.compile_words(PAIR,r['code'])
                        assert all(vm.visible(vm.execute(d,prog),False)==label for d,label in zip(ds,y[:6]))
                    runs[m]=r
                for r in runs.values():grade(r,ds[8:],y[8:])
                results.append(dict(seed=seed,flip=flip,task=name,scope=scope,goals=y[:6],
                                    runs={k:runs[k] for k in METHODS}))
    return results
def lock():
    t.freeze()
    inputs=['engine.py','allocate.py','fit_allocator.py','model.json','experiment.py','protocol.md',
            '../typed-search-review/paired.py','../typed-search-review/prefix.py','../typed-search/lock.json']
    digests={name:hashlib.sha256((HERE/name).read_bytes()).hexdigest() for name in inputs}
    if not (HERE/'freeze.json').exists():write('freeze.json',digests)
    assert read('freeze.json')==digests
if __name__=='__main__':
    lock()
    jobs=[(s,f,TEST[j:j+2]) for s in SEEDS for f in (False,True) for j in range(0,len(TEST),2)]
    clock=perf_counter()
    with ProcessPoolExecutor(max_workers=4) as pool:
        rows=[]
        for i,part in enumerate(pool.map(trial,jobs)):
            rows+=part
            if i%8==7:print('completed',len(rows),round(perf_counter()-clock,1),flush=True)
    lock()
    totals=summarize(rows)
    write('heldout.json',dict(rows=rows,totals=totals,wall_s=perf_counter()-clock))
    print(totals)
