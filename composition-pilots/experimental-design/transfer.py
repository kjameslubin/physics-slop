"""Frozen evaluation on new list draws and two held-out answer families."""
from grading import *
import edits
DRAWS=(21749621,77308423,62482021,83222461)
TASKS={'lists':q.TASKS,'counts':('entries','direct','total','hits'),
       'scalar':('last','last_hit','lower_last','trim_last')}
def fixture(root,seed,i,flip,family):
    if family=='lists':return q.demo(root,seed,i,flip)
    rng=random.Random(seed+i)
    base=root/'project'
    dirs={'current':base/'cwd','config':base/'dest'}
    ext=rng.choice(['.txt','.py','.md'])
    vm.emit(base/'start.cfg','dest\n')
    for d in dirs.values():
        for j in range(rng.randrange(5,10)):
            name=chr(97+j)+str(rng.randrange(10000))+ext
            vm.emit(d/name)
    args=('start.cfg',ext)
    return vm.Disk(root,args[::-1] if flip else args,('project','cwd')),dirs,ext
def target(row,scope,kind):
    if kind in q.TASKS:return q.label(row,scope,kind)
    d,dirs,ext=row
    home=dirs[scope]
    files=sorted(v for v in home.rglob('*') if v.is_file())
    hits=[v for v in files if v.name.endswith(ext)]
    if kind=='entries':return 'I',len(list(home.iterdir()))
    if kind=='direct':return 'I',sum(v.parent==home for v in files)
    if kind=='total':return 'I',len(files)
    if kind=='hits':return 'I',len(hits)
    if kind=='last_hit':return ('S',hits[-1].name) if hits else None
    if not files:return None
    name=files[-1].name
    return 'S',{'last':name,'lower_last':name.lower(),'trim_last':name.strip()}[kind]
def test(root,seed,i,flip):
    row=q.tests(root,seed,i,flip)
    for path in row[1].values():
        vm.emit(path/'~~~Z'/(' LAST '+(row[2] if i%2 else '.bin')+' '))
        vm.emit(path/'zz top'/('MiXeD'+row[2]))
    return row
def run(job):
    family,seed,flip=job
    scripts=read('deep-memory.json')['script']
    edits.DEPTH=8
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        demos=[fixture(root/str(i),seed,i,flip,family) for i in range(6)]
        # Two independent, unlabeled witnesses can distinguish states in search.
        wit=[f.paired.make_case(root/('w'+str(i)),seed+7100+i,flip,False) for i in range(2)]
        pending=[]
        for j,scope in enumerate(('current','config')):
            tasks=TASKS[family]
            ys=[target(row,scope,tasks[0]) for row in demos]
            assert all([target(row,scope,k) for row in demos]==ys for k in tasks)
            ps,r=beam([v[0] for v in demos+wit],ys)
            assert ps
            plans=prediction_bank(root/scope,demos[0][0],ps,seed*100+j,flip,scripts)
            pending.append((scope,plans,ps,r))
        checks=[test(root/('test'+str(i)),seed+54000,i,flip) for i in range(24)]
        out=[]
        for scope,plans,ps,r in pending:
            valid,arms=evaluation(plans,ps,checks,scope,target,tasks)
            out.append(dict(family=family,seed=seed,scope=scope,flip=flip,search=r,valid=valid,arms=arms))
    return out
def seal():
    e.lock()
    files=['search.py','edits.py','grading.py','discover.py','deep.py','transfer.py','deep-memory.json','protocol.md',
           '../evidence-search-review/questions.py','../evidence-search/ask.py','../evidence-search/lock.json']
    hashes={k:sha(k) for k in files}
    if not (HERE/'lock.json').exists():dump('lock.json',hashes)
    assert hashes==read('lock.json')
if __name__=='__main__':
    seal()
    with ProcessPoolExecutor(max_workers=4) as pool:
        for family in TASKS:
            jobs=[(family,s,b) for s in DRAWS for b in (False,True)]
            rows=sum(pool.map(run,jobs),[])
            report(family+'.json',rows)
    seal()
