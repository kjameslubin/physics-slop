from trial import *
import sysconfig, shutil, subprocess, sys
import statistics as st

def scrub(d):
    if type(d)==list:return [scrub(v) for v in d]
    if type(d)==dict:return {k:scrub(v) for k,v in d.items() if not k.endswith('_ms')}
    return d

def snapshots():
    """Vary just the contents of the marker in a fixed tree. No source text copied."""
    models=load_policy(True)
    programs=[]
    for s in SEEDS:
        for flip in (0,1):
            for tag,part in read(f'trial-{s}-{flip}.json')['experiments'].items():
                run=part['runs']['defined']
                if run['winner'] is None:raise RuntimeError(tag)
                programs.append((flip,compile_words(models.lib,run['fits'][run['winner']]['code'])))
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        base=root/'checkout';start=base/'work'/'a'/'b'/'c'/'d'
        start.mkdir(parents=True)
        emit(root/'where.cfg','other\n')
        emit(root/'other'/'unrelated.py')
        data=[]
        packages=('email','unittest','json','logging','asyncio')
        for package in packages:
            src=Path(sysconfig.get_path('stdlib'))/package
            dest=base/'lib'/package
            for path in src.rglob('*.py'):
                if path.is_file():emit(dest/path.relative_to(src),'')
            emit(dest/'false.py.bak')
            (dest/'other.py').mkdir()
        for i in range(260):emit(base/'big'/f'file{i}.py','')
        for package in list(packages)+['big']:
            target='lib/'+package if package!='big' else 'big'
            emit(base/'where.cfg',target+'\n')
            row=[]
            for flip,p in programs:
                args=('where.cfg','.py')
                z=Disk(root,args[::-1] if flip else args,start.relative_to(root).parts)
                correct=shell_count(z,flip)
                result=output(z,p)
                row.append(result)
            data.append(dict(target=target,reference=correct[1],outputs=row))
        return data

def summary():
    rows=[read(f'trial-{s}-{flip}.json') for s in SEEDS for flip in [0,1]]
    totals={}
    for condition in ('ordinary','ambiguous'):
        reports={}
        for arm in ARMS:
            runs=[r['experiments'][condition]['runs'][arm] for r in rows]
            reports[arm]=dict(first=sum(v['first'] for v in runs),active=sum(v['success'] for v in runs),
                random=sum(v['random'] for v in runs),pool=sum(bool(v['valid']) for v in runs),
                any_fit=sum(bool(v['fits']) for v in runs),steps=sum(v['attempts'] for v in runs),
                cost={k:sum(v['costs'].get(k,0) for v in runs) for k in ('steps','inner','requests','uncached')},
                ms=sum(v['elapsed_ms'] for v in runs),probe_ms=sum(v['probe_ms'] for v in runs),
                selected=[v['fits'][v['winner']]['at'] if v['winner'] is not None else None for v in runs],
                depths=[len(v['layers']) for v in runs])
            x=reports[arm]
            print(condition,arm,x['first'],x['random'],x['active'],x['steps'],round(x['ms']),flush=True)
        totals[condition]=reports
    totals['snapshots']=snapshots()
    print([(x['target'],x['reference'],set(x['outputs'])) for x in totals['snapshots']],flush=True)
    write('scores.json',totals)

def replay():
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        for k in read('freeze.json')['hashes']:
            if k.endswith(('.py','.md')):shutil.copyfile(OUT/k,root/k)
        for file in ('solve.py','trial.py'):
            subprocess.run([sys.executable,'-B',file],cwd=root,check=True,stdout=subprocess.DEVNULL)
        compared=[]
        for name in ['lessons.json']+[f'trial-{s}-{f}.json' for s in SEEDS for f in (0,1)]:
            assert scrub(json.loads((root/name).read_text()))==scrub(read(name)),name
            compared.append(name)
        for name in ['raw.npz','defined.npz']:
            with np.load(root/name) as a,np.load(OUT/name) as b:
                assert all(np.array_equal(a[k],b[k]) for k in a.files)
        write('replay.json',dict(exact_weights=True,files={n:sha(n) for n in compared},ignored='elapsed times',
                                 primary_runs=60,lessons=8))
        print('Replay matched both policies, lessons, probes, answers and search results.')
if __name__=='__main__':
    seal()
    summary()
    replay()
