"""Additional controls proposed after the initial comparison. Keep results separate."""
import json, random, time, statistics
from tempfile import TemporaryDirectory
from pathlib import Path
from collect import command
from learn import ROOT, World, BODIES, render, accuracy, search, source, mirror

def probe(seed):
    rng=random.Random(seed)
    graph=dict(n=13,edges=[(i,j) for i in range(13) for j in range(i+1,13) if rng.random()<.23])
    rows=[dict(x=[i],y=[],out=[]) for i in range(13)]
    w=World(graph,rows)
    grow=[]; ranked=[]
    for b in BODIES:
        z=w.repeat(b,w.x)
        if z is None:continue
        extra=(z&~w.x).bit_count()
        if extra and (z & w.x)==w.x:grow.append(b)
        ranked.append((b,extra))
    ranked.sort(key=lambda r:-r[1])
    return grow,[b for b,n in ranked[:2]]

def empty_case(prog):
    # The source data had no empty directories. Intervene on one feature.
    with TemporaryDirectory() as td:
        tmp=Path(td)
        (tmp/'root'/'full').mkdir(parents=True)
        (tmp/'root'/'full'/'a.py').touch()
        names=['root','root/full','root/full/a.py','root/empty']
        graph=dict(n=4,edges=[(0,1),(1,2)])
        checks=[]
        for change in [False,True]:
            if change:
                (tmp/'root'/'empty').mkdir()
                graph['edges'].append((0,3))
            expected=sorted(command(tmp,'find','root','-type','d'))
            mask=[i for i,p in enumerate(names) if (tmp/p).is_dir()]
            row=dict(x=[0],y=mask,out=[])
            bits=World(graph,[row]).eval(prog)
            predicted=sorted(s for i,s in enumerate(names) if bits & (1<<i))
            checks.append(dict(predicted=predicted,expected=expected))
    return checks

def as_tuple(x):
    return tuple(map(as_tuple,x)) if type(x)==list else x

def run():
    pre=time.perf_counter()
    grow,big=probe(449)
    ms=(time.perf_counter()-pre)*1000
    data=json.loads((ROOT/'observations.json').read_text())
    base=json.loads((ROOT/'results.json').read_text())
    demos,lib=source(data['find'])
    ref=set(lib)|set(map(mirror,lib))
    controls={'seeds':'0..99','probe_seed':449,'probe_ms':ms,'grow':list(map(render,grow)),
              'biggest':list(map(render,big)),'empty':empty_case(demos['dirs']['program'])}
    samples=[probe(i) for i in range(100)]
    controls['match_grow']=sum(set(a)==ref for a,b in samples)
    controls['match_biggest']=sum(set(b)==ref for a,b in samples)
    print(controls,flush=True)
    t=data['build'];g=data['deep']
    for graph in (t,g):
        assert all(not any(r==x for r in graph['tests']) for group in graph['demos'] for x in group)
    trials=[]
    for i,rows in enumerate(t['demos']):
        for label,short in [('grow',grow),('biggest',big)]:
            r=search(t,rows,short)
            e=r['program']
            scores=[accuracy(table,e) if e else None for table in (t,g)]
            if label=='grow':
                other=next(rr for rr in base['trials'] if rr['method']=='learned_reverse' and rr['split']==i)
                assert e==as_tuple(other['program']) and other['attempts']==r['attempts']
            trials.append(dict(split=i,method=label,build=scores[0],deep=scores[1],**r))
            print(i,label,r['attempts'],round(r['ms'],1),scores,flush=True)
    controls['trials']=trials
    best=next(r for r in trials if r['method']=='grow')['program']
    for tag in ('build','deep'):
        graph=data[tag]
        for q in graph['tests']:
            w=World(graph,[q])
            assert w.eval(best)==w.goal
    case=next(q for q in t['tests'] if t['names'][q['x'][0]]=='os' and t['names'][q['y'][0]]=='glob')
    w=World(t,[case])
    def names(bits):
        return [s for i,s in enumerate(t['names']) if bits&(1<<i)]
    controls['example']=dict(change=names(w.x),goal=names(w.y),affected=names(w.eval(best[1])),
                             needed=names(w.eval(best[2])),output=names(w.eval(best)),actual=names(w.goal))
    print(controls['example'])
    (ROOT/'controls.json').write_text(json.dumps(controls,indent=2)+'\n')
if __name__=='__main__':run()
