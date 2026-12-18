"""Experiment design over sandbox-relative directory edits. No answer functions."""
from search import *
import shutil
OPS=('copy','nest','write','mkdir','case','pad','prefix','append','suffix','replace','arg','rename')
DEPTH=4
def focus(d,programs):
    # Only names observed through the programs. No reference path is supplied.
    votes=[]
    for p in programs:
        d.cache.clear()
        predict(d,p)
        key=next((key for (op,key),v in d.cache.items() if op=='ls' and v is not None),None)
        if key is not None:votes.append(key)
    return Counter(votes).most_common(1)[0][0] if votes else d.start

def mutate(dst,d,where,script):
    root=shutil.copytree(d.root,dst)
    home=root.joinpath(*where)
    assert home.is_dir() and home.resolve().is_relative_to(root.resolve())
    for j,(op,idx,side,slot) in enumerate(script):
        files=sorted(p for p in home.rglob('*') if p.is_file())
        if not files:continue
        p=files[idx%len(files)]
        token=d.args[slot]
        # Only generated words and fixture arguments are available.
        assert '/' not in token and token not in ('.','..','')
        group=home/(('0' if side==0 else 'z')+'extra'+str(j))
        char='!' if side==0 else 'z'
        if op=='copy':vm.emit(group/p.name,p.read_text())
        elif op=='nest':
            group.mkdir();p.rename(group/p.name)
        elif op=='write':vm.emit(home/(char+'new'+str(j)))
        elif op=='mkdir':group.mkdir()
        else:
            name={'case':p.name.swapcase(),'pad':(' '+p.name if side==0 else p.name+' '),
                  'prefix':char+p.name,'append':p.name+char,'suffix':p.stem+token,
                  'replace':token,'arg':token+p.name,'rename':char+str(j)+p.suffix}[op]
            dest=p.with_name(name)
            if not dest.exists():p.rename(dest)
            elif dest.name!=p.name and dest.samefile(p):
                stage=p.with_name('.case-stage-'+str(j))
                assert not stage.exists()
                p.rename(stage)
                stage.rename(dest)
    return vm.Disk(root,d.args,d.start)
def split(pred):
    return (len(pred)**2-sum(n*n for n in Counter(pred).values()))//2

def score(predictions,dedup):
    reps=list(range(len(predictions[0])))
    if dedup:
        # Uniform weight per distinct prediction vector, computed only on
        # unlabeled candidates already constructed in this search.
        sigs=list(zip(*predictions))
        reps=list(dict((v,sigs.index(v)) for v in sigs).values())
    scores=[split([vals[i] for i in reps]) for vals in predictions]
    return scores,len(reps)

def plan(root,d,progs,seed,mode,memory=None):
    t=perf_counter();rng=random.Random(seed)
    d.cost.clear();where=focus(d,progs)
    inputs=[];scripts=[];preds=[];parent=()
    trace=[]
    def add(script):
        nd=mutate(root/str(len(inputs)),d,where,script)
        inputs.append(nd);scripts.append(script)
        preds.append(tuple(predict(nd,p) for p in progs))
    if mode=='memory':add(memory)
    else:
        for dep in range(DEPTH):
            order=list(OPS);rng.shuffle(order)
            for op in order:
                action=(op,rng.choice([0,1,-1,-2]),rng.randrange(2),rng.randrange(2))
                if mode=='random':
                    # Same count and depths. The preceding edits come from
                    # uniformly chosen paths at the last depth.
                    base=scripts[(dep-1)*len(OPS)+rng.randrange(len(OPS))] if dep else ()
                else:base=parent
                add(base+(action,))
            vals,k=score(preds,mode!='syntax')
            j=max(range(len(vals)-len(OPS),len(vals)),key=vals.__getitem__)
            parent=scripts[j]
            trace.append(dict(candidate=j,groups=k,score=vals[j]))
    vals,k=score(preds,mode!='syntax')
    j=max(range(len(vals)),key=vals.__getitem__)
    return inputs[j],preds[j],dict(actions=scripts[j],index=j,distinct=k,split=vals[j],
                raw_split=split(preds[j]),steps=trace,choices=len(inputs),edits=sum(map(len,scripts)),
                files=sorted(str(x.relative_to(inputs[j].root)) for x in inputs[j].root.rglob('*') if x.is_file()),
                cost=cost([d]+inputs),ms=1000*(perf_counter()-t))

def project_row(d):
    return d,{'current':d.root/'project'/'cwd','config':d.root/'project'/'dest'},next(x for x in d.args if x!='start.cfg')
def old_bank(root,progs,seed,flip):
    rng=random.Random(seed+3145)
    rows=[ask.tree(root/str(i),rng,flip) for i in range(12)]
    predictions=[tuple(predict(x[0],p) for p in progs) for x in rows]
    scores,k=score(predictions,True)
    idx=max(range(len(scores)),key=scores.__getitem__)
    return rows[idx],predictions[idx],dict(index=idx,distinct=k,split=scores[idx],cost=cost([x[0] for x in rows]))
def fixed(root,progs,flip):
    v=q.add_case(root,flip,True)
    pred=tuple(predict(v[0],p) for p in progs)
    return v,pred,dict(distinct=len(set(pred)),cost=cost([v[0]]))
def select(pred,y):
    return next((i for i,z in enumerate(pred) if z==y),None)
