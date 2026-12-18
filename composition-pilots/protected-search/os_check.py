"""Stateful command induction. All real directory changes are in this worker."""
from compare import *
import os, tempfile, sysconfig, subprocess, itertools
from contextlib import contextmanager
from datetime import datetime, timezone

MODULES=('stat abc keyword types tokenize warnings tracemalloc profile runpy cmd '
         'code inspect random shutil ast dataclasses fractions argparse base64 linecache').split()
TASKS=['+a sort','-a count','first uniq','last sort','+a first','-a last',
       'words uniq','low sort','+a -b','-a uniq count','+a sort head','-a sort tail',
       '+a first uniq','-a last uniq','first +a sort','last -a count','words +a uniq',
       '+a -b first uniq','-a -b last uniq','+a first sort head','-a last sort tail',
       '+a low uniq sort','last uniq sort skip','-a words sort uniq']
MOVES=('slot0','slot1','back')
READS=('file0','file1','list')
PREFIXES=[(ops,read) for n in range(3) for ops in itertools.product(MOVES,repeat=n) for read in READS]
TARGET_MOVES=[(),('slot0',),('slot1',),('slot0','slot1'),('slot1','slot0'),
              ('slot0','back'),('slot1','back'),('slot0','slot0')]
def sources():
    return [(Path(sysconfig.get_path('stdlib'))/(name+'.py')).read_bytes() for name in MODULES]
def seal():
    check()
    vals={k:E.digest(HOME/k) for k in ('os_plan.md','os_check.py','freeze.json')}
    vals['sources']=digest(sources())
    if not (HOME/'os_freeze.json').exists():
        save('os_freeze.json',dict(files=vals,frozen=datetime.now(timezone.utc).isoformat()))
    assert load('os_freeze.json')['files']==vals

def plans():
    rng=random.Random(173129)
    choices=list(itertools.product(TARGET_MOVES,READS));rng.shuffle(choices)
    for i,shape in enumerate(TASKS):
        yield choices[i],tuple(w[0]+str(('ab'.index(w[1])+i)%3) if w[0] in '+-' else w for w in shape.split())

@contextmanager
def tree(k):
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp).resolve()
        nodes=[root/('box'+str(i)) for i in range(4)]
        for node in nodes:node.mkdir()
        rng=random.Random(72300+k)
        for i,node in enumerate(nodes):
            for name,step in [('next',1),('previous',-1),('skip',2)]:
                (node/name).symlink_to('../'+nodes[(i+step)%4].name)
            (node/'dangling').symlink_to('gone')
            (node/'.private-test').touch()
            src=sources()[4*k+i]
            rows=[r+b'\n' for r in src.split(b'\n') if all(32<=c<=126 or c==9 for c in r)]
            for name in ['report v1','copy']:
                size=min(len(rows),18+k*7+i)
                at=rng.randrange(len(rows)-size+1)
                (node/name).write_bytes(b''.join(rows[at:at+size]))
            vocab='def return defn read write if import self value type file _id list items hidden'.split()
            for j in range(9+3*k):
                (node/(' '.join(rng.sample(vocab,2))+' '+str(j))).touch()
        yield root,nodes[k%4]

def session(k):
    rng=random.Random(8103+k)
    paths=('next','previous','skip','.')
    for j in range(12):
        dirs=rng.sample(paths,2)
        if j in (3,8):dirs[0]='dangling' if j==3 else 'copy'
        if j in (4,10):dirs[1]='missing' if j==4 else 'report v1'
        files=rng.sample(['report v1','copy'],2)
        if j==5:files[0]='missing'
        if j==6:files[1]='dangling'
        args=rng.sample([(b'def',b'if',b'self'),(b'e',b'i',b't'),(b'_',b'a',b'r'),
                         (b'list',b'return',b'import')][(k+j)%4],3)
        yield tuple(dirs),tuple(files),tuple(args)

def interact(root,start,requests,prefix,teacher=False,observed=None):
    # Commands are fixed. The learner only chooses a slot and an action.
    moves,read=prefix
    prev=cwd=start
    env={'LC_ALL':'C','PATH':'/bin:/usr/bin'}
    log=[];ops=Counter()
    saved=Path.cwd()
    try:
        if not teacher:os.chdir(start)
        for j,(dirs,files,args) in enumerate(requests):
            rc=0;raw=b''
            for move in moves:
                target=prev if move=='back' else cwd/dirs[int(move[-1])]
                assert target.resolve().is_relative_to(root)
                ops['move']+=1
                if teacher:
                    r=subprocess.run(['/bin/sh','-c','cd -P "$1" && pwd -P','reference',str(target)],
                         cwd=cwd,env=env,capture_output=True)
                    if r.returncode:rc=1;break
                    dest=Path(os.fsdecode(r.stdout.rstrip(b'\n')))
                else:
                    try:os.chdir(target)
                    except OSError:rc=1;break
                    dest=Path.cwd()
                assert dest.is_relative_to(root)
                prev,cwd=cwd,dest
            if not rc:
                listing=read=='list'
                name='.' if listing else files[int(read[-1])]
                assert (cwd/name).resolve().is_relative_to(root)
                ops['list' if listing else 'read']+=1
                if teacher:
                    cmd=['ls','-1','.'] if listing else ['cat',name]
                    proc=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True)
                    raw=proc.stdout;rc=int(proc.returncode!=0)
                else:
                    try:
                        if listing:
                            raw=b''.join(x.encode()+b'\n' for x in sorted(os.listdir('.')) if not x.startswith('.'))
                        else:raw=Path(name).read_bytes()
                    except OSError:rc=1
                ops['bytes']+=len(raw)
            state=(rc,cwd.name,prev.name)
            if observed is not None and observed[j]!=state[:2]:return None,ops
            log.append((state,(tuple(raw.splitlines(keepends=True)),args)))
        return log,ops
    finally:
        if not teacher:os.chdir(saved)

def find_prefix(root,start,requests,observed):
    start_ms=ms();cost=Counter();ok=[]
    for prefix in PREFIXES:
        result,ops=interact(root,start,requests,prefix,observed=observed)
        cost.update(ops)
        if result is not None:ok.append((prefix,result))
    return ok[0],dict(ops=cost,ms=ms()-start_ms,compatible=len(ok))

def main():
    seal();machine=Machine();_=machine.freq
    names=['old']+MODES+['wide_'+m for m in MODES]
    rows=[]
    for k in range(5):
        requests=list(session(k))
        with tree(k) as (root,start):
            for j,(prefix,code) in enumerate(plans()):
                ref,_=interact(root,start,requests,prefix,teacher=True)
                labels=[b'' if state[0] else reference(data,code) for state,data in ref]
                if k==0:
                    observed=[s[:2] for s,x in ref]
                    (guess,local),cost=find_prefix(root,start,requests,observed)
                    demo=tuple(x for s,x in local if not s[0])
                    goals=tuple(y for (s,x),y in zip(local,labels) if not s[0])
                    stages=solve(machine,demo,goals,ORDER+997*j)
                    results={n:assemble(stages,n) for n in names}
                    for r in results.values():
                        p=r['program']
                        if p:assert E.run(demo,p)==goals
                        r['sessions']=[]
                    rows.append(dict(id=j,prefix=prefix,inferred=guess,adapter=cost,shape=TASKS[j],
                                     demos=len(demo),results=results,stages=stages))
                else:
                    row=rows[j]
                    actual,ops=interact(root,start,requests,row['inferred'])
                    row.setdefault('os_cost',[]).append(ops)
                    row.setdefault('failures',[]).append(sum(s[0] for s,_ in ref))
                    row.setdefault('mismatched_state',[]).append(sum(a[0]!=b[0] for a,b in zip(actual,ref)))
                    for r in row['results'].values():
                        p=r['program']
                        failed=[i for i,((s,x),(target,_),y) in enumerate(zip(actual,ref,labels,strict=True))
                                if s!=target or not p or (b'' if s[0] else predict(x,p))!=y]
                        r['sessions'].append(failed)
        print('completed tree',k,flush=True)
    summary={}
    for n in names:
        selected=[t['results'][n] for t in rows]
        hits=[r for r in selected if not any(r['sessions'])]
        summary[n]=dict(solved=len(hits),called=sum(bool(r['calls']) for r in hits),work=sum(r['work'] for r in selected),
                        ms=sum(r['ms'] for r in selected),no_fit=sum(not r['program'] for r in selected))
    seal()
    save('os_results.json',dict(rows=rows,stats=summary))
    print('OS',[(n,v['solved']) for n,v in summary.items()])
if __name__=='__main__':main()
