"""Record only normalized graphs and the answers of find and make. No project code runs."""
import ast, json, os, random, shutil, subprocess, sysconfig
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent
STDLIB = Path(sysconfig.get_path('stdlib'))
ENV = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
SEEDS = (81, 82, 83, 84, 85)

def command(cwd, *args):
    exe = shutil.which(args[0], path=ENV['PATH'])
    p = subprocess.run([exe,*args[1:]], cwd=cwd, env=ENV, capture_output=True,
                       text=True, check=True, timeout=10)
    return p.stdout.splitlines()

def directories(tmp):
    starts = ['test_import', 'test_importlib', 'test_unittest', 'test_concurrent_futures',
              'test_importlib/namespace_pkgs', 'test_import/data']
    for directory in starts[:4]:
        src=STDLIB/'test'/directory
        for here, sub, files in os.walk(src):
            sub[:] = sorted(d for d in sub if not d.startswith('.') and d != '__pycache__'
                            and not (Path(here)/d).is_symlink())
            for name in sorted(files):
                if name.endswith('.py') and not (Path(here)/name).is_symlink():
                    out = tmp/(Path(here)/name).relative_to(STDLIB/'test')
                    out.parent.mkdir(exist_ok=True, parents=True)
                    out.touch()
    paths=sorted(tmp.rglob('*'))
    ids={p.relative_to(tmp).as_posix():i for i,p in enumerate(paths)}
    edges=[[ids[p.parent.relative_to(tmp).as_posix()],i] for i,p in enumerate(paths) if p.parent!=tmp]
    tasks={}
    for tag,args,keep in [('all',[],lambda p:True),('files',['-type','f'],Path.is_file),
                          ('dirs',['-type','d'],Path.is_dir),
                          ('names',['-name','test*'],lambda p:p.name.startswith('test'))]:
        mask=[i for i,p in enumerate(paths) if keep(p)]
        tasks[tag]=[dict(x=[ids[q]],y=mask,out=sorted(ids[s] for s in command(tmp,'find',q,*args)))
                    for q in starts]
    return dict(n=len(ids),edges=edges,tasks=tasks)

def imports():
    modules={p.stem:p for p in sorted(STDLIB.glob('*.py')) if p.stem.isidentifier() and not p.is_symlink()}
    index={name:i for i,name in enumerate(modules)}
    edges=set()
    for name,p in modules.items():
        for n in ast.parse(p.read_bytes()).body:
            if isinstance(n,ast.ImportFrom): deps=[n.module]
            elif isinstance(n,ast.Import): deps=[a.name for a in n.names]
            else:continue
            edges.update((index[d],index[name]) for d in deps if d in index and d!=name)
    return list(index),sorted(edges)

def strata(n,edges):
    adj=[[] for _ in range(n)]
    for a,b in edges:adj[a].append(b)
    groups={k:[] for k in ('none','same','1','2','3','4','5+')}
    for i in range(n):
        dist={i:0}
        order=[i]
        for u in order:
            for v in adj[u]:
                assert i!=v, 'cycle in the import graph'
                if v not in dist:dist[v]=dist[u]+1;order.append(v)
        for v in range(n):
            tag='same' if v==i else 'none' if v not in dist else '5+' if dist[v]>=5 else str(dist[v])
            groups[tag].append((i,v))
    return groups

def make_data(names,edges,train,seed):
    n=len(names); rng=random.Random(seed); groups=strata(n,edges)
    for group in groups.values():rng.shuffle(group)
    print(n,len(edges),{k:len(v) for k,v in groups.items()},flush=True)
    demos=[]
    if train:
        for _ in SEEDS:
            demos.append([groups[tag].pop() for tag in ('1','2','3','4','5+','none','none','same')])
    elif len(groups['5+'])<10:
        raise ValueError('Need some deep examples')
    tests=[q for k,g in groups.items() for q in g[:(30 if k=='none' else 15)]]
    with TemporaryDirectory() as d:
        tmp=Path(d)
        rules=[]
        for i in range(n):
            prereqs=' '.join(f'v{a}' for a,b in edges if b==i)
            rules.append(f'v{i}: s{i} {prereqs}\n\t@echo v{i}\n')
            for prefix in ('s','v'):
                f=tmp/(prefix+str(i));f.touch();os.utime(f,(1_200_000_000,)*2)
        (tmp/'case.mk').write_text(''.join(rules))
        def oracle(q):
            i,j=q
            lines=command(tmp,'make','-rRsn','-f','case.mk','-W',f's{i}',f'v{j}')
            assert all(line.startswith('echo v') and line[6:].isdigit() for line in lines),lines
            out=sorted(int(line[6:]) for line in lines)
            assert len(out)==len(set(out))
            return dict(x=[i],y=[j],out=out)
        return dict(n=n,names=names,edges=edges,demos=[[oracle(q) for q in batch] for batch in demos],
                    tests=[oracle(q) for q in tests])
def deeper():
    # Sparse layered DAG. Include reconverging paths, unrelated targets, and long chains.
    r=random.Random(123);w=7;layers=14
    names=[f't{i}' for i in range(w*layers)]
    edges=[(w*(k-1)+a,w*k+b) for k in range(1,layers) for b in range(w)
           for a in sorted(r.sample(range(w),r.choice([1,2,3])))]
    return names,edges
if __name__=='__main__':
    with TemporaryDirectory() as td:
        fs=directories(Path(td))
    print(fs['n'],len(fs['edges']),flush=True)
    data=dict(find=fs,build=make_data(*imports(),True,47),deep=make_data(*deeper(),False,48))
    (ROOT/'observations.json').write_text(json.dumps(data, separators=(',',':'))+'\n')
