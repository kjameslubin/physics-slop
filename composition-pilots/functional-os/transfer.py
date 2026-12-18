"""Secondary test on new goals after the primary run. Reuse both frozen guides."""
from trial import *
import os, subprocess

TASKS=('all','direct','dirs','labels','distinct','casefold','basename','lines')
def extra(path,seed,flip,group,i,text):
    d,info=build(path,seed,flip,group,i)
    base=path.joinpath(*d.start[:2])
    src=base/info['source']
    ext=info['suffix']
    if text:
        src=src/'notes with spaces'
        emit(base/info['marker'],str(src.relative_to(base))+'\n')
        emit(src,'\n'.join(['unrelated']*(2+i%5)+['first'+ext,'two'+ext+'x'+ext]+
                             ['case'+ext.upper()]+['x'+ext+'x']*(i%7))+'\n')
    else:
        for k in range(i%3+1):
            emit(src/('t'+str(k))/('same'+ext))
            emit(src/('up'+str(k)+ext.upper()))
        if i%2:emit(src/('same'+ext))
    return d,src,ext

def goal(item,task):
    d,src,ext=item
    if task=='lines':return ('I',sum(ext in x for x in src.read_text().splitlines()))
    nodes=list(src.rglob('*'))
    files=[p for p in nodes if p.is_file()]
    names=tuple(sorted(set(p.name for p in files if p.name.endswith(ext))))
    if task=='all':return 'I',len(files)
    if task=='direct':return 'I',sum(p.parent==src and p.name.endswith(ext) for p in files)
    if task=='dirs':return 'I',sum(p.is_dir() for p in nodes)
    if task=='labels':return 'SS',names
    if task=='distinct':return 'I',len(names)
    if task=='casefold':return 'I',sum(p.name.lower().endswith(ext) for p in files)
    if task=='basename':return 'S',src.name
    raise ValueError(task)

def fixture(temp,seed,flip,text):
    return {group:[extra(temp/(group+str(i)),seed,flip,group,i,text) for i in range(n)]
            for group,n in [('ordinary',6),('witness',2),('query',16),('test',24)]}

def trial(group,name,policies):
    ds={g:[v[0] for v in rows] for g,rows in group.items()}
    ys=[goal(x,name) for x in group['ordinary']]
    attempts={}
    for tag,pp in policies.items():
        r=solve(pp,ds['ordinary'],ys,ds['witness'],192,24000,16,12,tag!='defined_uniform')
        plans=planned(pp,r,ds['query'])
        attempts[tag]=(r,plans)
    questions=[goal(q,name)[1] for q in group['query']]
    checks=[goal(t,name)[1] for t in group['test']]
    result={}
    for tag,(r,plans) in attempts.items():
        grade(r,plans,questions,ds['test'],checks)
        r['oracle']=questions
        r['truth']=checks
        result[tag]=r
    return result

def main():
    seal()
    if not (OUT/'transfer-freeze.json').exists():write('transfer-freeze.json',{'hash':sha('transfer.py'),'tasks':TASKS})
    assert read('transfer-freeze.json')['hash']==sha('transfer.py')
    results=[]
    pp=load_policy(True)
    arms={'raw':load_policy(False),'defined':pp,'defined_uniform':pp}
    for flip in (False,True):
        seed=32113
        for text in (False,True):
            with tempfile.TemporaryDirectory() as tmp:
                data=fixture(Path(tmp),seed,flip,text)
                for task in TASKS:
                    if (task=='lines')!=text:continue
                    out=trial(data,task,arms)
                    results.append(dict(flip=flip,task=task,runs=out))
                    print(flip,task,[(tag,r['first'],r['success']) for tag,r in out.items()],flush=True)
    write('transfer.json',results)
if __name__=='__main__':main()
