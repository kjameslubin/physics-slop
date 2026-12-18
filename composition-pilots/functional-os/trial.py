from solve import *
from worlds import project,shell_count,emit
from datetime import datetime,timezone
SEEDS=(82507,88241,91721)
ARMS={'raw':(False,True,192),'raw_deep':(False,True,36),'raw_uniform':(False,False,192),
      'defined':(True,True,192),'defined_uniform':(True,False,192)}
def seal():
    files=['language.py','guide.py','worlds.py','solve.py','lessons.json','raw.npz','defined.npz',
           'protocol.md','trial.py']
    hashes={k:sha(k) for k in files}
    if not (OUT/'freeze.json').exists():
        write('freeze.json',dict(utc=datetime.now(timezone.utc).isoformat(),hashes=hashes))
    assert read('freeze.json')['hashes']==hashes

def load_policy(use):
    defs=read('lessons.json')['definitions'] if use else ()
    with np.load(OUT/('defined.npz' if use else 'raw.npz'),allow_pickle=False) as archive:
        p=[archive[k] for k in archive.files]
    return Policy(library(defs),p)

def build(root,seed,flip,kind,i):
    rng=random.Random(seed*10000+i+9800)
    n=seed*10000+100*('ordinary','ambiguous','witness','query','test').index(kind)+i
    if kind=='ordinary':
        depth=[0,1,3,2,4,2][i];levels=[1,2,0,1,2,3][i];edge=i!=2
    elif kind=='ambiguous':
        depth=1;levels=0;edge=False
    elif kind=='witness':
        depth=[3,0][i];levels=[1,2][i];edge=not i
    elif kind=='query':
        depth=rng.choice([0,1,1,1,2,4,6])
        levels=rng.choice([0,0,0,1,2,3]);edge=rng.random()<.45
    else:
        depth=[0,1,2,5,8,11][i%6];levels=[0,1,3,5][i//6];edge=True
    d=project(root,n,depth,levels,edge,True,flip)
    marker,ext=d.args[::-1] if flip else d.args
    base=root.joinpath(*d.start[:2])
    src=base/(base/marker).read_text().strip()
    if kind=='test':
        new='source label '+str(i)+'.ini'
        for x in (root,base):(x/marker).rename(x/new)
        new_ext=['.rs','.go','.cc','.lua'][i%4]
        for v in sorted(base.rglob('*'),key=lambda p:-len(p.parts)):
            if v.name.endswith(ext):
                v.rename(v.with_name(v.name[:-len(ext)]+new_ext))
        if i%7==0:
            for v in src.rglob('*'+new_ext):
                if v.is_file():v.unlink()
        emit(base/'spare'/'deep'/'more'/'files'/('false'+new_ext))
        marker,ext=new,new_ext
        d.args=(ext,marker) if flip else (marker,ext)
    return d,dict(depth=depth,levels=levels,edge=edge,marker=marker,suffix=ext,
                  start=list(d.start),source=str(src.relative_to(base)))

def truthful(d,flip):
    y=answer(d,'project',flip,True)
    assert y==shell_count(d,flip)
    return y
def make_bank(temp,seed,flip,group,n):
    pairs=[build(temp/(group+str(j)),seed,flip,group,j) for j in range(n)]
    return [v[0] for v in pairs],[v[1] for v in pairs]
def output(d,p):
    t=execute(d,p)
    return None if t is None else t[1]
def planned(policy,r,qs):
    t0=ms()
    for d in qs:d.cache.clear();d.cost.clear()
    plans=[compile_words(policy.lib,f['code']) for f in r['fits']]
    predictions=[[output(d,p) for p in plans] for d in qs]
    counts=[len(y)**2-sum(m*m for m in Counter(y).values()) for y in predictions]
    index=max(range(len(counts)),key=counts.__getitem__) if plans else None
    r.update(active=index,split=counts,predictions=predictions,probe_ms=ms()-t0,
             probe_cost=dict(sum((x.cost for x in qs),Counter())))
    return plans
def grade(r,plans,query,tests,answers):
    # Predictions and index were fixed before any of these labels were read.
    keep=[next((i for i,v in enumerate(row) if v==obs),None) for row,obs in zip(r['predictions'],query)]
    idx=r['active']
    chosen=keep[idx] if idx is not None else None
    t0=ms()
    valid=[]
    for j,p in enumerate(plans):
        observed=[output(d,p) for d in tests]
        r['fits'][j]['outputs']=observed
        r['fits'][j]['matches']=sum(a==b for a,b in zip(observed,answers))
        if observed==answers:valid.append(j)
    r.update(keep=keep,winner=chosen,valid=valid,first=0 in valid,
             random=sum(j in valid for j in keep)/len(keep),success=chosen in valid,
             grading_ms=ms()-t0)
def evaluate(seed,flip,policies):
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        witness,_=make_bank(tmp,seed,flip,'witness',2)
        qs,meta=make_bank(tmp,seed,flip,'query',16)
        doc=dict(seed=seed,flip=flip,queries=meta,experiments={})
        pending=[]
        for kind in ('ordinary','ambiguous'):
            demos,examples=make_bank(tmp,seed,flip,kind,6)
            goals=[truthful(d,flip) for d in demos]
            result={}
            for name,(use,learn,width) in ARMS.items():
                policy=policies[use]
                run=solve(policy,demos,goals,witness,width,24000,16,12,learn)
                plans=planned(policy,run,qs)
                for p in plans:assert all(visible(execute(d,p),False)==y for d,y in zip(demos,goals))
                pending.append((run,plans))
                result[name]=run
            doc['experiments'][kind]=dict(examples=examples,goals=goals,runs=result)
        answers=[truthful(d,flip)[1] for d in qs]
        tests,info=make_bank(tmp,seed,flip,'test',24)
        truth=[truthful(d,flip)[1] for d in tests]
        doc.update(oracle=answers,verification=truth,checks=info)
        for r,p in pending:grade(r,p,answers,tests,truth)
        return doc

def main():
    seal()
    print('sealed',read('freeze.json')['utc'],flush=True)
    policies={v:load_policy(v) for v in [False,True]}
    for seed in SEEDS:
        for flipped in (False,True):
            r=evaluate(seed,flipped,policies)
            write('trial-%s-%s.json'%(seed,int(flipped)),r)
            for k,v in r['experiments'].items():
                print(seed,int(flipped),k,[(a,len(t['fits']),t['first'],t['success']) for a,t in v['runs'].items()],flush=True)
    seal()
if __name__=='__main__':main()
