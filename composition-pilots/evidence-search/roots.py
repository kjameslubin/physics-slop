"""Eight bindings of the same saved config reader. All positions initially valid."""
from imports import *
K=8
TRAIN=('first_all','last_hit','path_order','reverse_hits','sorted_hits','unique_all','all_count','direct_count')
PROBES=('entries','f7','f8','f9')
def project(root,seed,i,flip,kind):
    rng=random.Random(170321*seed+i)
    suffix=rng.choice(('.txt','.py','.go') if kind!='stress' else ('.hpp','.rs','.lua'))
    names=['Ab','MiX','Foxtrot','_New','bravo','CAP','zed','delta','flat','Nine','xyz']
    rng.shuffle(names)
    bank=[s+str(rng.randrange(90))+(suffix if j<6 else '.dat') for j,s in enumerate(names)]
    paths=[];disks=[]
    for k in range(K):
        # Each binding has its own root so ordinary navigation cannot jump
        # to another binding or enumerate sibling workspaces.
        w=root/str(k)
        base=w/'repo';dest=base/('files '+str(rng.randrange(20)))
        start=base.joinpath(*['kid'+str(j) for j in range(rng.randrange(1,4))])
        start.mkdir(parents=True)
        marker='link'+str(k)+'.cfg'
        vm.emit(base/marker,dest.name+'\n')
        vm.emit(start/'noise'/('outside'+suffix))
        vm.emit(w/marker,'other\n')
        vm.emit(w/'other'/('not here'+suffix))
        args=(suffix,marker) if flip else (marker,suffix)
        paths.append(dest)
        disks.append(vm.Disk(w,args,start.relative_to(w).parts))
        files=bank.copy()
        rng.shuffle(files)
        n=rng.randrange(1,6)
        folders=[dest/('g '+str(j)) for j in range(rng.randrange(3,9))]
        for folder in folders:folder.mkdir(parents=True,exist_ok=True)
        for j,name in enumerate(files):vm.emit((dest if j<n else rng.choice(folders))/name)
        for j in range(rng.randrange(1,13)):
            vm.emit(rng.choice(folders)/rng.choice(bank))
        if kind=='stress':
            vm.emit(dest/'empty space'/('Space Name'+suffix))
            vm.emit(dest/('folder'+suffix)/('Case'+suffix.upper()))
            vm.emit(dest/('miss'+suffix+'.bak'))
            (dest/'empty').mkdir()
        if kind=='partial':
            # Fewer shared names. Change names independently without changing types.
            for path in list(dest.rglob('*')):
                if path.is_file() and rng.random()<.55:
                    path.rename(path.with_name('copy'+str(k)+'-'+path.name))
    return disks,paths,suffix

def fixtures(root,seed,flip,phase):
    # Six demos, two witnesses, then independent checks.
    count=20 if phase=='train' else 32
    rows=[project(root/str(i),seed,i,flip,'stress' if i>=count-8 else phase) for i in range(count)]
    ds=[[v[0][j] for v in rows] for j in range(K)]
    return rows,ds

def contents(row,index):
    _,dirs,suffix=row
    p=dirs[index]
    files=[x for x in sorted(p.rglob('*')) if x.is_file()]
    return p,[x.name for x in files],[x.name for x in files if x.name.endswith(suffix)]
def teacher(row,i,name):
    p,f,h=contents(row,i)
    if name=='first_all':return 'S',f[0]
    if name=='last_hit':return 'S',h[-1]
    if name=='path_order':return 'SS',tuple(f)
    if name=='reverse_hits':return 'SS',tuple(reversed(h))
    if name=='sorted_hits':return 'SS',tuple(sorted(h))
    if name=='unique_all':return 'SS',tuple(dict.fromkeys(f))
    if name=='all_count':return 'I',len(f)
    if name=='direct_count':return 'I',len(list(p.iterdir()))
    raise ValueError(name)
def targets(seed):
    ids=list(range(K));random.Random(seed+831).shuffle(ids)
    return ids

def observe(ds,flip):
    obs=[];spec=[];ops=0
    marker='f15' if flip else 'f14'
    root=vm.compile_words(PAIR,[marker])[0]
    for group in ds:
        disks=group[:8]
        state=start(disks)
        x=advance(disks,state,root,6);ops+=1
        assert x is not None
        spec.append((disks,x,(root,)))
        views=[]
        for key in PROBES:
            a=vm.compile_words(BASE,[key])[0]
            z=advance(disks,x,a,6);ops+=1
            assert z is not None
            views.append(z[:6])
        obs.append(views)
    return obs,spec,ops

def costs(ds):
    return sum((d.cost for row in ds for d in row[:8]),Counter())
def race(ds,y,flip,ranker,cap=CAP):
    """Same schedule and observations for all scoring methods."""
    t0=perf_counter()
    obs,spec,spent=observe(ds,flip)
    probe=costs(ds)
    t1=perf_counter();scores,work=ranker(obs,y)
    evidence_ms=(perf_counter()-t1)*1000
    order=sorted(range(K),key=lambda i:-scores[i])
    # Preserve each queue and fall back to the next if no answer is found.
    lanes=[stream(d,y,x,BASE,Counter(),prefix=p,width=192) for d,x,p in spec]
    used=[0]*K;history=[];answer=None
    clear=scores[order[0]]>scores[order[1]]+1.e-9
    schedule=([(order[0],8192)] if clear else [])+[(i,b) for b in (512,2048,8192,cap) for i in order]
    for j,end in schedule:
        if end<=used[j]:continue
        n,path,done=consume(lanes[j],min(cap-spent,end-used[j]))
        used[j]+=n;spent+=n
        history.append((j,n))
        if path:
            answer=j;break
        if spent>=cap:break
    code=[a[2] for a in path] if answer is not None else None
    total=costs(ds)
    return dict(ms=(perf_counter()-t0)*1000,score_ms=evidence_ms,features=work,
         costs=dict(total),probe=dict(probe),attempts=spent,order=order,scores=scores,
         code=code,winner=answer,stages=history)
def grade(run,ds,truth):
    n=0
    if run['code']:
        path=vm.compile_words(PAIR,run['code'])
        d=ds[run['winner']]
        predicted=[vm.visible(vm.execute(x,path),False) for x in d]
        assert predicted[:6]==truth[:6]
        n=sum(x==y for x,y in zip(predicted[8:],truth[8:]))
    run.update(matches=n,ok=n==len(truth)-8,charge=run['attempts'] if n==len(truth)-8 else CAP)
    return run
