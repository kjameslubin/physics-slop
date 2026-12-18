"""Match project, arguments, output type and task, changing only the labels for scope."""
from prefix import *
KINDS=('last_matching_path','names_in_path_order','children','upper_first','unique_file_count')
def make_case(root,seed,flip,test):
    rng=random.Random(seed)
    root.mkdir()
    ext=rng.choice(['.ts','.hpp','.log','.conf'] if test else ['.py','.txt','.rs'])
    name=rng.choice(['path.txt','go.cfg','.build'])
    base=root/'checkout'/('p'+str(rng.randrange(100)))
    local=base.joinpath(*['kid '+str(i) for i in range(rng.randrange(1,7 if test else 4))])
    target=base/rng.choice(['source folder','build/files','nested/out/next','code'])
    vm.emit(root/name,'backup\n')
    vm.emit(root/'backup'/('out'+ext))
    vm.emit(base/name,str(target.relative_to(base))+'\n')
    for home in (target,local):
        tags=['Aaa','aBc','Zed','MiX','_sub','dot','kk','yh']
        def word():return rng.choice(tags)+str(rng.randrange(1000))
        vm.emit(home/(word()+ext))
        vm.emit(home/('hold'+ext+'.backup'))
        vm.emit(home/(word()+ext.upper()))
        for _ in range(rng.randrange(1,6)):
            vm.emit(home/(word()+rng.choice([ext,'.other'])))
        for j in range(rng.randrange(1,5)):
            sub=home/(str(j)+word()+rng.choice(['',ext]))
            vm.emit(sub/('repeated'+ext))
            for _ in range(rng.randrange(4)):vm.emit(sub/(word()+rng.choice([ext,'.other'])))
            if test:vm.emit(sub/'space name'/(word()+ext))
        if test:
            vm.emit(home/('a.bucket')/('z'+ext))
            vm.emit(home/'zz'/('a'+ext))
            vm.emit(home/('.hidden'+ext))
            (home/'empty').mkdir()
    d=vm.Disk(root,(ext,name) if flip else (name,ext),local.relative_to(root).parts)
    return d,{'config':target,'current':local},ext
def answer(row,task,scope):
    d,paths,ext=row
    src=paths[scope]
    paths=sorted(p.relative_to(d.root).parts for p in src.rglob('*') if p.is_file())
    hits=[p for p in paths if p[-1].endswith(ext)]
    if task=='last_matching_path':return 'P',hits[-1]
    if task=='names_in_path_order':return 'SS',tuple(p[-1] for p in hits)
    if task=='upper_first':return 'S',hits[0][-1].upper()
    if task=='children':return 'I',len(list(src.iterdir()))
    if task=='unique_file_count':return 'I',len({p[-1] for p in paths})
    raise ValueError(task)
def job(args):
    seed,flip=args
    results=[]
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        rows=[make_case(root/str(i),seed+i,flip,i>=8) for i in range(56)]
        ds=[x[0] for x in rows]
        for task in KINDS:
            y={s:[answer(v,task,s) for v in rows] for s in ('config','current')}
            assert y['config'][:6]!=y['current'][:6]
            for scope in ('config','current'):
                runs={m:evaluate(m,ds[:6],y[scope][:6],ds[6:8],ds[8:],y[scope][8:]) for m in ('base','pair','prefix','hard')}
                results.append(dict(seed=seed,flip=flip,task=task,scope=scope,runs=runs))
    return results
if __name__=='__main__':
    jobs=[(s,f) for s in [2252381,7821601] for f in (False,True)]
    with ProcessPoolExecutor(max_workers=3) as pool:rows=sum(pool.map(job,jobs),[])
    totals={k:summ([r for r in rows if r['scope']==k]) for k in ('config','current')}
    totals['all']=summ(rows)
    save('paired',dict(totals=totals,rows=rows))
    for k,v in totals.items():print(k,[(m,x['ok'],x['charge'],x['actual']) for m,x in v.items()])
