"""Check how much the four-node limit and a missing counterexample matter."""
from pathlib import Path
from tempfile import TemporaryDirectory
import random,json
from learn import World, ROOT, search, render, bodies, cost
from collect import command
def larger():
    rng=random.Random(449)
    graph=dict(n=13,edges=[(i,j) for i in range(13) for j in range(i+1,13) if rng.random()<.23])
    rows=[dict(x=[i],y=[],out=[]) for i in range(13)]
    w=World(graph,rows)
    all_bodies=bodies(7)
    out={}
    for limit in [4,5,6,7]:
        seen={};count=0;good=0
        for b in all_bodies:
            if cost(b)>limit:continue
            count+=1
            z=w.repeat(b,w.x)
            if z is not None and z!=w.x and (z&w.x)==w.x:
                good+=1
                seen.setdefault(z,render(b))
        out[limit]=dict(bodies=count,kept=good,distinct=len(seen),examples=list(seen.values())[:5])
    return out

def correction():
    fs=json.loads((ROOT/'observations.json').read_text())['find']
    rows=fs['tasks']['dirs']
    old=search(fs,rows)['text']
    # Give one more demonstration on a disjoint component with an empty directory.
    with TemporaryDirectory() as td:
        root=Path(td)
        (root/'top'/'empty').mkdir(parents=True)
        (root/'top'/'file.py').touch()
        ids={name:i+fs['n'] for i,name in enumerate(['top','top/empty','top/file.py'])}
        expected=[ids[p] for p in command(root,'find','top','-type','d')]
        extra=dict(x=[ids['top']],y=[i for s,i in ids.items() if (root/s).is_dir()],out=expected)
        graph=dict(n=fs['n']+3,edges=fs['edges']+[(ids['top'],ids[k]) for k in ('top/empty','top/file.py')])
        r=search(graph,rows+[extra])
        # Test a separate tree which also has an empty nested directory.
        (root/'nested'/'a'/'b'/'c').mkdir(parents=True)
        (root/'nested'/'abc').touch()
        (root/'nested'/'a'/'b'/'extra').touch()
        (root/'nested'/'another').mkdir()
        names=sorted(str(p.relative_to(root)) for p in [root/'nested',*(root/'nested').rglob('*')])
        truth=sorted(command(root,'find','nested','-type','d'))
        graph=dict(n=len(names),edges=[(names.index(str(Path(name).parent)),i) for i,name in enumerate(names) if name!='nested'])
        row=dict(x=[names.index('nested')],y=[i for i,z in enumerate(names) if (root/z).is_dir()],out=[])
        bits=World(graph,[row]).eval(r['program'])
        guess=[z for i,z in enumerate(names) if bits&(1<<i)]
        assert guess==truth
    return dict(before=old,after=r['text'],expected=truth,predicted=guess)
if __name__=='__main__':
    diagnostics=dict(probe=larger(),extra_example=correction())
    print(diagnostics)
    (ROOT/'stress.json').write_text(json.dumps(diagnostics,indent=2)+'\n')
